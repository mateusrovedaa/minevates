//! Ligação do Spawners com o Pumpkin: comandos, eventos, relógio e o bloco no mundo.
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use mcsv_common as c;
use pumpkin_plugin_api::command::{ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::common::BlockPos;
use pumpkin_plugin_api::events::{BlockBreakEvent, BlockPistonExtendEvent, BlockPistonRetractEvent, BlockPlaceEvent, EventHandler, EventPriority, FromIntoEvent, InventoryClickEvent, InventoryCloseEvent, PlayerLeaveEvent};
use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
use pumpkin_plugin_api::permissions::{FS_READ_DATA, FS_WRITE_DATA};
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::scheduler::SchedulerExt;
use pumpkin_plugin_api::uuid::Uuid;
use pumpkin_plugin_api::wit::pumpkin::plugin::common::NbtTag;
use pumpkin_plugin_api::wit::pumpkin::plugin::server::CommandSender as ServerSender;
use pumpkin_plugin_api::world::{Entity, World};
use pumpkin_plugin_api::{BillboardMode, Context, EntityDisplayExt, EntityType, ItemStack, Plugin, PluginMetadata, Server, StatisticCategory, register_plugin};

use crate::book::{Active, Book, Break, Event, Issued, Notice, PUSH, Pending, Pos, Refusal, Setup, clock, piston_moves, setup};
use crate::defs::{Config, clan_id, configured, merge_command};
use crate::{disk, ids};
use crate::menu::{self, Win};

type Data<E> = <E as FromIntoEvent>::Data;

pub(crate) const NS: &str = "spawners";
pub(crate) const PREFIX: &str = "&8[&6Spawners&8]&r ";
const BOOK: &str = "spawners.json";
const NOT_SAVED: &str = "&cNão consegui gravar, e nada mudou. Veja o disco do servidor e tente de novo.";
const BLOCK: &str = "minecraft:spawner";
/// Segundos entre gravações do tempo restante.
const SAVE_EVERY: u64 = 30;
/// O texto só existe com um jogador a até tantos blocos: o servidor manda para o disco as entidades
/// que ninguém vê, e um texto novo a cada passada deixaria cópias lá.
const TEXT_RANGE: f64 = 64.0;

/// Um item já usado e gravado, à espera de o jogo pôr o bloco.
struct Placing {
    code: String,
    item: Issued,
    active: Active,
    ticks: u8,
}

pub(crate) struct State {
    pub cfg: Config,
    pub book: Book,
    pub wins: HashMap<String, Win>,
    pub last_buy: HashMap<String, Instant>,
    placing: Vec<Placing>,
    /// Última tentativa de quebra de cada jogador.
    asked: HashMap<String, (String, Pos, u64)>,
    /// Texto acima de cada spawner, nesta execução do servidor.
    texts: HashMap<(String, Pos), Entity>,
    /// Em que pé está cada bloco nesta execução.
    setups: HashMap<(String, Pos), Setup>,
    /// Spawners sem lugar para voltar, de que o dono já foi avisado.
    blocked: HashSet<(String, Pos)>,
    /// Comandos do console para rodar com o estado solto: rodam na hora e disparam eventos.
    commands: Vec<String>,
    /// A última gravação falhou: tenta de novo a cada segundo.
    unsaved: Cell<bool>,
    second: Instant,
    saved: Instant,
    cleaned: Instant,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// O Pumpkin dispara eventos de dentro das nossas próprias chamadas; um segundo `lock` travaria.
fn try_lock() -> Option<std::sync::MutexGuard<'static, Option<State>>> {
    match STATE.try_lock() {
        Ok(g) => Some(g),
        Err(std::sync::TryLockError::Poisoned(e)) => Some(e.into_inner()),
        Err(std::sync::TryLockError::WouldBlock) => None,
    }
}

impl State {
    pub fn save(&self) -> bool {
        self.write(&self.book)
    }

    /// Uma mudança que só vale se ficar gravada.
    fn change<T>(&mut self, change: impl FnOnce(&mut Book) -> T) -> Option<T> {
        let mut book = std::mem::take(&mut self.book);
        let out = book.try_change(|b| self.write(b), change);
        self.book = book;
        out
    }

    fn write(&self, book: &Book) -> bool {
        let ok = disk::save(&c::data_path(BOOK), book);
        if !ok && !self.unsaved.get() {
            c::log_info("não consegui gravar o spawners.json: tentando de novo a cada segundo");
        }
        self.unsaved.set(!ok);
        ok
    }
}

pub(crate) fn key(id: &Uuid) -> String {
    format!("{:016x}{:016x}", id.high, id.low)
}

pub(crate) fn say(p: &Player, text: &str) {
    c::tell(p, &format!("{PREFIX}{text}"));
}

fn is_spawner(id: &str) -> bool {
    id.strip_prefix("minecraft:").unwrap_or(id) == "spawner"
}

/// Abates do mob, pela estatística do jogo (conta os de antes do plugin).
pub(crate) fn kills(p: &Player, mob: &str) -> u32 {
    ids::of(mob).map_or(0, |id| p.get_statistic(StatisticCategory::Killed, id).max(0) as u32)
}

pub(crate) fn code_of(stack: &ItemStack) -> Option<String> {
    if !is_spawner(&stack.get_registry_key()) {
        return None;
    }
    let tree = stack.get_custom_data(NS, "code")?;
    match tree.tags.get(tree.root as usize) {
        Some(NbtTag::StringTag(s)) => Some(s.clone()),
        _ => None,
    }
}

/// Tag do clan; `None` quando o `clans` não respondeu.
fn clan_of(k: &str) -> Option<Option<String>> {
    let answer = c::ipc("clans", &serde_json::json!({ "kind": "clan", "player": k }))?;
    Some(answer.get("tag")?.as_str().map(|tag| clan_id(tag).to_owned()))
}

fn world_of(server: &Server, dim: &str) -> Option<World> {
    server.get_all_worlds().into_iter().find(|w| w.get_dimension() == dim)
}

fn player_of(server: &Server, k: &str) -> Option<Player> {
    server.get_all_players().into_iter().find(|p| key(&p.get_id()) == k)
}

/// A config e quantas entradas ficaram de fora. `Err` quando o arquivo não dá para ler.
fn load_config() -> Result<(Config, usize), String> {
    let path = c::data_path("config.toml");
    let (cfg, mut notes) = if path.exists() {
        Config::read(&std::fs::read_to_string(&path).map_err(|e| e.to_string())?)?
    } else {
        (c::load_config::<Config>("config.toml"), vec![]) // cria o arquivo padrão
    };
    let (cfg, more) = cfg.checked(&|id| ids::of(id).is_some());
    notes.extend(more);
    for note in &notes {
        c::log_info(&format!("config.toml: {note}"));
    }
    Ok((cfg, notes.len()))
}

// ---- o bloco e o texto ---------------------------------------------------------------------

fn block_name(w: &World, (x, y, z): Pos) -> String {
    w.get_block(BlockPos { x, y, z }).name
}

fn loaded(w: &World, pos: Pos) -> bool {
    w.get_chunk(pos.0 >> 4, pos.2 >> 4).is_some()
}

fn setblock(dim: &str, (x, y, z): Pos, block: &str) -> String {
    format!("execute in {dim} run setblock {x} {y} {z} {block}")
}

/// Tira os textos do plugin junto de `pos`, menos o `keep`. Diz se o `keep` ainda está no mundo.
fn clean_texts(w: &World, pos: Pos, keep: Option<u32>) -> bool {
    let mut kept = false;
    let (x, y, z) = (f64::from(pos.0) + 0.5, f64::from(pos.1), f64::from(pos.2) + 0.5);
    for e in w.get_entities() {
        if !matches!(e.get_type(), EntityType::TextDisplay) {
            continue;
        }
        if Some(e.get_id()) == keep {
            kept = true;
            continue;
        }
        let at = e.get_position();
        if (at.0 - x).abs() < 0.4 && (at.2 - z).abs() < 0.4 && (1.0..1.9).contains(&(at.1 - y)) && e.has_custom_data(NS, "part") {
            e.remove();
        }
    }
    kept
}

fn label(cfg: &Config, a: &Active) -> String {
    let (name, color) = cfg.mob(&a.mob).map_or((a.mob.as_str(), "&f"), |(m, class)| (m.name.as_str(), class.color.as_str()));
    format!("{color}{name} &7de &f{}\n&a{}", a.owner_name, clock(a.left))
}

/// Uma vez por segundo, para cada spawner ativo com o chunk carregado.
fn keep_up(st: &mut State, server: &Server, w: &World, a: &Active, seen: bool) {
    let place = (a.dim.clone(), a.pos);
    let block = block_name(w, a.pos);
    if !is_spawner(&block) {
        // Uma explosão levou o bloco (o próprio spawner de creeper faz isso), ou o chunk voltou do
        // disco sem ele. Só cobre o que o jogo também cobriria ao colocar: ar, água, grama baixa, neve.
        let there = w.get_block_state(BlockPos { x: a.pos.0, y: a.pos.1, z: a.pos.2 });
        if !there.is_air && !there.replaceable {
            if st.book.stopped(&a.dim, a.pos) {
                st.save();
            }
            if !st.blocked.contains(&place)
                && let Some(p) = ready_player(server, &a.owner)
            {
                say(&p, &format!("&cSeu spawner não pode voltar: há um bloco no lugar dele ({} {} {}). Tire o bloco; o tempo continua correndo.", a.pos.0, a.pos.1, a.pos.2));
                st.blocked.insert(place);
            }
            return;
        }
    }
    st.blocked.remove(&place);
    let pace = st.cfg.active_pace(&a.mob);
    let before = st.setups.get(&place).copied();
    let right = || w.get_block_entity_nbt(BlockPos { x: a.pos.0, y: a.pos.1, z: a.pos.2 }).is_some_and(|nbt| configured(&nbt, &a.mob, pace));
    let step = setup(before, is_spawner(&block), &right);
    st.setups.insert(place.clone(), step);
    if matches!(step, Setup::Send(_)) {
        if !is_spawner(&block) {
            st.commands.push(setblock(&a.dim, a.pos, BLOCK));
        }
        st.commands.push(merge_command(&a.dim, a.pos, &a.mob, pace));
    }
    let news = st.book.step(&a.dim, a.pos, step);
    if news.changed {
        st.save();
    }
    if news.failed {
        c::log_info(&format!("não consegui ligar o spawner de {} em {:?} ({}, {}): tentando uma vez por minuto", a.owner_name, a.pos, a.dim, a.mob));
    }
    if !seen {
        st.texts.remove(&place);
        return;
    }
    if !st.texts.contains_key(&place) {
        clean_texts(w, a.pos, None);
        let e = w.spawn_entity(EntityType::TextDisplay, (f64::from(a.pos.0) + 0.5, f64::from(a.pos.1) + 1.3, f64::from(a.pos.2) + 0.5));
        c::game::mark(&e, NS);
        if let Some(td) = e.as_text_display() {
            td.get_display().set_billboard(BillboardMode::Center);
        }
        st.texts.insert(place.clone(), e);
    }
    if let Some(td) = st.texts.get(&place).and_then(Entity::as_text_display) {
        td.set_text(c::color(&label(&st.cfg, a)));
    }
}

/// Quem está no jogo e já fez login: antes disso, um aviso se perderia.
fn ready_player(server: &Server, k: &str) -> Option<Player> {
    player_of(server, k).filter(|p| !c::awaiting_login(p))
}

/// Avisa das falhas os donos que estão no jogo. Devolve se o estado mudou.
fn tell_failures(st: &mut State, server: &Server) -> bool {
    let failures = if st.book.failures.is_empty() { vec![] } else { st.book.tell_failures(&|k| ready_player(server, k).is_some()) };
    for f in &failures {
        let name = st.cfg.mob(&f.mob).map_or(f.mob.as_str(), |(m, _)| m.name.as_str());
        if let Some(p) = ready_player(server, &f.owner) {
            let time = if f.ended { "já acabou" } else { "continua correndo" };
            say(&p, &format!("&cSeu spawner de &f{name}&c não ligou direito, e o tempo dele {time}. Fale com a administração."));
        }
    }
    !failures.is_empty()
}

/// Diz que o spawner ligou a quem está no jogo, mesmo longe dele. Devolve se o estado mudou.
fn tell_works(st: &mut State, server: &Server) -> bool {
    let works = st.book.tell_works(&|k| ready_player(server, k).is_some());
    for a in &works {
        if let Some(p) = ready_player(server, &a.owner) {
            say(&p, &format!("&aSpawner ligado! &7Tempo: &f{}&7. Ele não para nem com você fora do jogo.", clock(a.left)));
        }
    }
    !works.is_empty()
}

fn each_second(st: &mut State, server: &Server, seconds: u32) {
    let mut changed = st.unsaved.get();
    for event in st.book.tick(seconds) {
        changed = true;
        let (a, text) = match &event {
            Event::Minute(i) => (&st.book.active[*i], "&eFalta 1 minuto para o seu spawner de &f{mob}&e acabar."),
            Event::Ended(a) => (a, "&eO tempo do seu spawner de &f{mob}&e acabou."),
        };
        let name = st.cfg.mob(&a.mob).map_or(a.mob.clone(), |(m, _)| m.name.clone());
        if let Some(p) = player_of(server, &a.owner) {
            say(&p, &text.replace("{mob}", &name));
        }
    }
    changed |= tell_failures(st, server);
    if st.book.active.is_empty() && st.book.removing.is_empty() {
        if changed {
            st.save();
        }
        return;
    }
    let worlds: HashMap<String, World> = server.get_all_worlds().into_iter().map(|w| (w.get_dimension(), w)).collect();
    // O texto de um chunk antigo pode chegar depois do bloco: passa de novo de tempos em tempos
    let clean = st.cleaned.elapsed().as_secs() >= 15;
    if clean {
        st.cleaned = Instant::now();
    }
    let people: Vec<(String, f64, f64)> = server.get_all_players().iter().map(|p| (p.get_world().get_dimension(), p.get_position().0, p.get_position().2)).collect();
    for a in st.book.active.clone() {
        let place = (a.dim.clone(), a.pos);
        if st.placing.iter().any(|p| p.active.dim == a.dim && p.active.pos == a.pos) {
            continue; // quem põe este bloco é o jogo
        }
        let Some(w) = worlds.get(&a.dim).filter(|w| loaded(w, a.pos)) else {
            st.texts.remove(&place);
            continue;
        };
        // Alguém pode ter tirado o texto (`kill @e`): sem ele no mundo, faz outro
        if clean && st.texts.get(&place).map(Entity::get_id).is_some_and(|id| !clean_texts(w, a.pos, Some(id))) {
            st.texts.remove(&place);
        }
        let seen = people.iter().any(|(dim, x, z)| *dim == a.dim && (x - f64::from(a.pos.0)).hypot(z - f64::from(a.pos.2)) <= TEXT_RANGE);
        keep_up(st, server, w, &a, seen);
    }
    changed |= tell_works(st, server);
    for i in 0..st.book.removing.len() {
        let l = st.book.removing[i].clone();
        let Some(w) = worlds.get(&l.dim).filter(|w| loaded(w, l.pos)) else { continue };
        let place = (l.dim.clone(), l.pos);
        st.setups.remove(&place);
        st.texts.remove(&place);
        let here = is_spawner(&block_name(w, l.pos));
        if here {
            st.commands.push(setblock(&l.dim, l.pos, "minecraft:air"));
        } else if l.gone == 0 {
            st.book.removing[i].gone = 1;
            changed = true;
        }
        if here || clean || l.gone == 0 {
            clean_texts(w, l.pos, None);
        }
    }
    if changed || st.saved.elapsed().as_secs() >= SAVE_EVERY {
        st.save();
        st.saved = Instant::now();
    }
}

/// O jogo já pôs o bloco? Se não pôs, o item volta a valer.
fn finish_placing(st: &mut State, server: &Server) {
    for mut p in std::mem::take(&mut st.placing) {
        let world = world_of(server, &p.active.dim).filter(|w| is_spawner(&block_name(w, p.active.pos)));
        let Some(w) = world else {
            p.ticks += 1;
            if p.ticks < 5 {
                st.placing.push(p);
            } else {
                st.book.undo(&p.code, p.item, &p.active.dim, p.active.pos);
                st.save();
            }
            continue;
        };
        let a = p.active;
        let place = (a.dim.clone(), a.pos);
        st.setups.remove(&place);
        keep_up(st, server, &w, &a, true);
    }
}

fn on_tick(server: Server) {
    let commands = {
        let Some(mut guard) = try_lock() else { return };
        let Some(st) = guard.as_mut() else { return };
        if !st.placing.is_empty() {
            finish_placing(st, &server);
        }
        let seconds = st.second.elapsed().as_secs();
        if seconds > 0 {
            st.second += Duration::from_secs(seconds);
            each_second(st, &server, u32::try_from(seconds).unwrap_or(u32::MAX));
        }
        std::mem::take(&mut st.commands)
    };
    for command in commands {
        server.execute_command(&command, ServerSender::Console);
    }
}

// ---- eventos -------------------------------------------------------------------------------

struct OnPlace;
impl EventHandler<BlockPlaceEvent> for OnPlace {
    fn handle(&self, _server: Server, mut e: Data<BlockPlaceEvent>) -> Data<BlockPlaceEvent> {
        if e.cancelled || !is_spawner(&e.block_placed) {
            return e;
        }
        let p = &e.player;
        let held = p.get_inventory_item(p.get_selected_slot()).filter(|s| is_spawner(&s.get_registry_key())).or_else(|| p.get_inventory().get_off_hand());
        // Um spawner sem código (da administração) segue como no jogo
        let Some(code) = held.as_ref().and_then(code_of) else { return e };
        let answer = match try_lock().as_mut().and_then(|g| g.as_mut()) {
            Some(st) => accept(st, p, code, (e.block_pos.x, e.block_pos.y, e.block_pos.z)),
            None => Err("&cTente de novo.".into()),
        };
        if let Err(why) = answer {
            say(p, &why);
            e.cancelled = true;
        }
        e
    }
}

fn accept(st: &mut State, p: &Player, code: String, pos: Pos) -> Result<(), String> {
    if !st.cfg.enabled {
        return Err("&cOs spawners estão desligados no momento. Guarde o item.".into());
    }
    let owner = key(&p.get_id());
    let dim = p.get_world().get_dimension();
    // O clan de cada dono ativo pode ter mudado: o limite vale para quem está no clan agora
    let ask = |k: &str| clan_of(k).ok_or_else(|| "&cNão consegui consultar os clans. Guarde o item e tente de novo.".to_owned());
    let clan = ask(&owner)?;
    let mut clans = HashMap::new();
    for a in &st.book.active {
        clans.insert(a.owner.clone(), ask(&a.owner)?);
    }
    st.book.reclan(&|k| clans.get(k).cloned().flatten());
    // Dois do mesmo clan no mesmo instante também esperam, para o limite valer
    if st.placing.iter().any(|x| x.code == code || x.active.owner == owner || (clan.is_some() && x.active.clan == clan)) {
        return Err("&cEspere o outro spawner ligar.".into());
    }
    let item = st.book.can_place(&code, &owner, clan.as_deref(), &dim, pos, &st.cfg).cloned().map_err(|why| match why {
        Refusal::UnknownCode => "&cEste spawner já foi usado.".to_owned(),
        Refusal::NotOwner => "&cSó quem comprou este spawner pode colocar.".to_owned(),
        Refusal::Occupied => "&cEste lugar ainda está ocupado por outro spawner.".to_owned(),
        Refusal::PlayerLimit => format!("&cSeu limite de spawners ativos ({}) já foi atingido.", st.cfg.max_per_player),
        Refusal::ClanLimit => format!("&cO limite de spawners ativos do seu clan ({}) já foi atingido.", st.cfg.max_per_clan),
    })?;
    let left = item.minutes.saturating_mul(st.cfg.seconds_per_minute);
    let active = Active { owner, owner_name: p.get_name(), clan, mob: item.mob.clone(), dim, pos, left, warned: left <= 60, notice: Notice::fresh() };
    // Grava o uso antes de o bloco existir: numa queda, o item nunca vale junto com o bloco
    if st.change(|b| b.activate(&code, active.clone())).is_none() {
        return Err("&cNão consegui gravar o spawner. Guarde o item e tente de novo.".into());
    }
    st.placing.push(Placing { code, item, active, ticks: 0 });
    Ok(())
}

struct OnBreak;
impl EventHandler<BlockBreakEvent> for OnBreak {
    fn handle(&self, _server: Server, mut e: Data<BlockBreakEvent>) -> Data<BlockBreakEvent> {
        if e.cancelled || !is_spawner(&e.block) {
            return e;
        }
        let Some(p) = e.player.as_ref() else { return e };
        let mut guard = try_lock();
        let Some(st) = guard.as_mut().and_then(|g| g.as_mut()) else {
            e.cancelled = true; // ocupado: quebrar do jeito do jogo daria XP
            return e;
        };
        let (who, dim, now) = (key(&p.get_id()), p.get_world().get_dimension(), c::now_secs());
        let pos = (e.block_pos.x, e.block_pos.y, e.block_pos.z);
        let asked = st.asked.get(&who).filter(|(d, at, _)| *d == dim && *at == pos).map(|(_, _, t)| *t);
        match st.book.try_break(&dim, pos, &who, asked, now) {
            Break::NotOurs => return e,
            Break::Leaving => {}
            Break::NotOwner => say(p, "&cEste spawner é de outro jogador."),
            Break::Confirm => {
                st.asked.insert(who, (dim, pos, now));
                say(p, "&eQuebrar encerra o spawner, &csem devolver as pilas nem o item&e. Para confirmar, solte o botão, espere 4 segundos e quebre de novo.");
            }
            Break::Yes => {
                st.asked.remove(&who);
                say(p, if st.change(|b| b.end_at(&dim, pos)).is_some() { "&7Spawner encerrado." } else { "&cNão consegui gravar. O spawner continua; tente de novo." });
            }
        }
        // O bloco nunca quebra do jeito do jogo, que daria XP. No `Yes`, o relógio põe ar.
        e.cancelled = true;
        e
    }
}

/// O servidor deixa pistões empurrarem spawners, o que o jogo oficial não faz. O bloco levado viraria uma
/// cópia fora do nosso controle, e o plugin ainda poria outro no lugar.
fn piston_hits(server: &Server, at: &BlockPos, direction: &str, push: bool) -> bool {
    let guard = try_lock();
    let Some(st) = guard.as_ref().and_then(|g| g.as_ref()) else { return false };
    let dir = match direction.to_ascii_lowercase().as_str() {
        "up" => (0, 1, 0),
        "down" => (0, -1, 0),
        "north" => (0, 0, -1),
        "south" => (0, 0, 1),
        "west" => (-1, 0, 0),
        _ => (1, 0, 0),
    };
    let from = (at.x, at.y, at.z);
    let placing = st.placing.iter().map(|p| (&p.active.dim, p.active.pos));
    let spots = st.book.active.iter().map(|a| (&a.dim, a.pos)).chain(st.book.removing.iter().map(|l| (&l.dim, l.pos))).chain(placing);
    // O evento não diz o mundo: vale onde houver mesmo um pistão
    let near = |p: Pos| [p.0 - from.0, p.1 - from.1, p.2 - from.2].into_iter().all(|d| d.abs() <= PUSH + 1);
    spots.filter(|(_, pos)| near(*pos)).any(|(dim, pos)| {
        let Some(w) = world_of(server, dim).filter(|w| loaded(w, pos)) else { return false };
        let name = |p: Pos| block_name(&w, p);
        // Ao recolher, só o pistão grudento puxa
        is_piston(&name(from), push)
            && is_spawner(&name(pos))
            && piston_moves(from, dir, push, pos, &|p| w.get_block_state(BlockPos { x: p.0, y: p.1, z: p.2 }).is_air, &|p| matches!(name(p).trim_start_matches("minecraft:"), "slime_block" | "honey_block"))
    })
}

fn is_piston(id: &str, push: bool) -> bool {
    let id = id.trim_start_matches("minecraft:");
    id == "sticky_piston" || (push && id == "piston")
}

struct OnPistonOut;
impl EventHandler<BlockPistonExtendEvent> for OnPistonOut {
    fn handle(&self, server: Server, mut e: Data<BlockPistonExtendEvent>) -> Data<BlockPistonExtendEvent> {
        e.cancelled = e.cancelled || piston_hits(&server, &e.block_pos, &e.direction, true);
        e
    }
}

struct OnPistonIn;
impl EventHandler<BlockPistonRetractEvent> for OnPistonIn {
    fn handle(&self, server: Server, mut e: Data<BlockPistonRetractEvent>) -> Data<BlockPistonRetractEvent> {
        e.cancelled = e.cancelled || piston_hits(&server, &e.block_pos, &e.direction, false);
        e
    }
}

struct OnClick;
impl EventHandler<InventoryClickEvent> for OnClick {
    fn handle(&self, _server: Server, mut e: Data<InventoryClickEvent>) -> Data<InventoryClickEvent> {
        if e.cancelled || c::awaiting_login(&e.player) {
            return e;
        }
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            if menu::on_click(st, &e.player, e.window_type, e.raw_slot, &e.click_type) {
                e.cancelled = true;
            }
        }
        e
    }
}

struct OnClose;
impl EventHandler<InventoryCloseEvent> for OnClose {
    fn handle(&self, _server: Server, e: Data<InventoryCloseEvent>) -> Data<InventoryCloseEvent> {
        // Ocupado = nós mesmos estamos abrindo uma janela
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            menu::finish(st, &key(&e.player.get_id()));
        }
        e
    }
}

struct OnLeave;
impl EventHandler<PlayerLeaveEvent> for OnLeave {
    fn handle(&self, _server: Server, e: Data<PlayerLeaveEvent>) -> Data<PlayerLeaveEvent> {
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            let k = key(&e.player.get_id());
            menu::finish(st, &k);
            st.asked.remove(&k);
        }
        e
    }
}

// ---- comandos ------------------------------------------------------------------------------

struct Cmd;
impl CommandHandler for Cmd {
    fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        for line in run(&sender, &server, &c::words(&args, "args")) {
            c::reply(&sender, &format!("{PREFIX}{line}"));
        }
        Ok(1)
    }
}

/// O que a administração precisa para decidir uma compra interrompida.
fn interrupted(p: &Pending) -> String {
    format!("&eCompra interrompida de &f{}&e: {} por {} min, {} pilas (saldo antes: {}). Confira o saldo e use &f/spawners compra {} <vale|cancela>", p.player, p.item.mob, p.item.minutes, p.price, p.before, p.code)
}

/// Passa a valer a config nova. Janelas abertas fecham, para ninguém comprar pelo preço velho.
fn use_config(st: &mut State, cfg: Config) {
    st.cfg = cfg;
    st.setups.clear();
    for (_, win) in st.wins.drain() {
        win.inv.clear();
    }
}

fn run(sender: &CommandSender, server: &Server, w: &[String]) -> Vec<String> {
    let me = c::sender_player(sender);
    if me.as_ref().is_some_and(c::awaiting_login) {
        return vec![];
    }
    let mut guard = try_lock();
    let Some(st) = guard.as_mut().and_then(|g| g.as_mut()) else { return vec!["&cTente de novo.".into()] };
    let Some(word) = w.first().map(|s| s.to_lowercase()) else {
        return match me {
            Some(p) => menu::open(st, &p),
            None => vec!["&7Use: spawners <abrir|listar|remover> [jogador], spawners recarregar ou spawners admin".into()],
        };
    };
    if !c::has_perm(sender, "spawners:admin") {
        return vec!["&cUse só &f/spawners&c.".into()];
    }
    match word.as_str() {
        "abrir" => {
            let named = w.get(1).and_then(|n| server.get_all_players().into_iter().find(|p| p.get_name().eq_ignore_ascii_case(n)));
            let Some(p) = named else { return vec!["&cJogador não encontrado.".into()] };
            for line in menu::open(st, &p) {
                say(&p, &line);
            }
            vec![]
        }
        "recarregar" => {
            let (cfg, ignored) = match load_config() {
                Ok(read) => read,
                Err(e) => {
                    c::log_info(&format!("config.toml ilegível: {e}"));
                    return vec!["&cO config.toml tem um erro e não foi lido. Continua valendo a config anterior; veja o log.".into()];
                }
            };
            use_config(st, cfg);
            let mut out = vec![format!("&aConfig recarregada: {} mobs à venda.", st.cfg.mobs.len())];
            if ignored > 0 {
                out.push(format!("&e{ignored} entrada(s) com erro ficaram de fora; veja o log."));
            }
            out
        }
        "admin" => {
            let rest: Vec<&str> = w[1..].iter().map(String::as_str).collect();
            if rest.first().is_none_or(|s| s.eq_ignore_ascii_case("listar")) {
                return st.cfg.describe();
            }
            // Parte do arquivo, não da memória: o que foi editado à mão e não recarregado não se perde
            let mut cfg = match load_config() {
                Ok((cfg, 0)) => cfg,
                Ok(_) => return vec!["&cO config.toml tem entradas com erro (veja o log). Corrija o arquivo antes: gravar por cima apagaria essas entradas.".into()],
                Err(e) => {
                    c::log_info(&format!("config.toml ilegível: {e}"));
                    return vec!["&cO config.toml tem um erro e não foi lido; nada mudou. Veja o log.".into()];
                }
            };
            let msg = match cfg.admin(&rest, &|id| ids::of(id).is_some()) {
                Ok(msg) => msg,
                Err(why) => return vec![format!("&c{why}")],
            };
            let Ok(text) = cfg.to_file() else { return vec![NOT_SAVED.into()] };
            if !disk::write_text(&c::data_path("config.toml"), &text) {
                return vec![NOT_SAVED.into()];
            }
            c::log_info(&format!("{} mudou a config: {}", me.as_ref().map_or_else(|| "console".to_owned(), Player::get_name), rest.join(" ")));
            use_config(st, cfg);
            vec![format!("&a{msg}")]
        }
        "listar" => {
            let mut out = vec![format!("&f{} spawner(s) ativo(s), {} item(ns) vendido(s) sem usar.", st.book.active.len(), st.book.issued.len())];
            out.extend(st.book.active.iter().map(|a| format!("&7{} &f{} &7em {} {} {} ({}), faltam &a{}", a.owner_name, a.mob, a.pos.0, a.pos.1, a.pos.2, a.dim.trim_start_matches("minecraft:"), clock(a.left))));
            out.extend(st.book.pending.iter().map(interrupted));
            out
        }
        "compra" => {
            let paid = match w.get(2).map(|s| s.to_lowercase()).as_deref() {
                Some("vale") => true,
                Some("cancela") => false,
                _ => return vec!["&7Use: /spawners compra <código> <vale|cancela>".into()],
            };
            match st.change(|b| b.judge(&w[1], paid)) {
                None => return vec![NOT_SAVED.into()],
                Some(false) => return vec!["&cNão há compra interrompida com esse código.".into()],
                Some(true) => {}
            }
            vec![if paid { "&aO item vale: o jogador pega em \"Spawners já pagos\", no menu.".into() } else { "&aCompra cancelada, sem mexer nas pilas.".into() }]
        }
        "remover" => {
            let owner = w.get(1).and_then(|n| st.book.active.iter().find(|a| a.owner_name.eq_ignore_ascii_case(n)).map(|a| a.owner.clone()));
            let Some(n) = st.change(|b| owner.map_or(0, |o| b.end(&o))) else { return vec![NOT_SAVED.into()] };
            vec![format!("&f{n} spawner(s) removido(s).")]
        }
        _ => vec!["&7Use: /spawners [abrir|listar|remover] [jogador], /spawners recarregar ou /spawners admin".into()],
    }
}

// ---- plugin --------------------------------------------------------------------------------

struct Spawners;

impl Plugin for Spawners {
    fn new() -> Self {
        Spawners
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "spawners".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Minevates".into()],
            description: "Spawners temporários comprados com pilas".into(),
            dependencies: vec![],
            permissions: vec![FS_READ_DATA.into(), FS_WRITE_DATA.into()],
        }
    }

    fn on_load(&self, context: Context) -> Result<(), String> {
        c::init_data_dir(context.get_data_folder());
        // Sem config legível, nada à venda; os spawners já ligados seguem até o fim
        let cfg = load_config().map_or_else(
            |e| {
                c::log_info(&format!("config.toml ilegível, spawners desligados: {e}"));
                Config { enabled: false, ..Config::default() }
            },
            |(cfg, _)| cfg,
        );
        // Começar do zero apagaria itens pagos e deixaria os spawners ativos para sempre
        let mut book = disk::load(&c::data_path(BOOK)).map_err(|e| format!("spawners.json e a cópia ilegíveis, plugin desligado: {e}"))?;
        book.restarted();
        for p in &book.pending {
            c::log_info(&format!("compra interrompida de {} ({} pilas): veja /spawners listar", p.player, p.price));
        }
        let now = Instant::now();
        *try_lock().ok_or("estado ocupado")? = Some(State {
            cfg,
            book,
            wins: HashMap::new(),
            last_buy: HashMap::new(),
            placing: Vec::new(),
            asked: HashMap::new(),
            texts: HashMap::new(),
            setups: HashMap::new(),
            blocked: HashSet::new(),
            commands: Vec::new(),
            unsaved: Cell::new(false),
            second: now,
            saved: now,
            cleaned: now,
        });
        for (node, description, default) in [
            ("spawners:use", "Abre o menu de spawners", PermissionDefault::Allow),
            ("spawners:admin", "Administra os spawners temporários", PermissionDefault::Op(PermissionLevel::Two)),
        ] {
            let _ = context.register_permission(&Permission { node: node.into(), description: description.into(), default, children: vec![] });
        }
        // Sem `.suggest()`: no Pumpkin 0.2.2, o console TTY cai ao pedir sugestões a um plugin
        let cmd = Command::new(&["spawners".to_owned(), "spawner".to_owned()], "Spawners temporários")
            .execute(Cmd)
            .then(CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(Cmd));
        context.register_command(cmd, "spawners:use");
        // `Lowest` roda por último: terrenos e regiões já decidiram
        context.register_event_handler(OnPlace, EventPriority::Lowest, true)?;
        context.register_event_handler(OnBreak, EventPriority::Lowest, true)?;
        context.register_event_handler(OnPistonOut, EventPriority::Normal, true)?;
        context.register_event_handler(OnPistonIn, EventPriority::Normal, true)?;
        context.register_event_handler(OnClick, EventPriority::Normal, true)?;
        context.register_event_handler(OnClose, EventPriority::Normal, true)?;
        context.register_event_handler(OnLeave, EventPriority::Normal, false)?;
        context.schedule_repeating_task(1, 1, on_tick);
        Ok(())
    }

    fn on_unload(&self, _context: Context) -> Result<(), String> {
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            for (_, win) in st.wins.drain() {
                win.inv.clear();
            }
            st.save();
        }
        Ok(())
    }
}

register_plugin!(Spawners);
