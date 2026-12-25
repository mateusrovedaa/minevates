//! Pumpkin WASM glue for Clans: commands, invites, clan chat, the home, friendly fire.
//!
//! `clans.json` keeps the clans and is written after every change. Members' tags reach other
//! plugins as `%clans_tag%` through the Placeholders plugin (Basics chat format, TabList).
use std::collections::HashMap;
use std::sync::Mutex;

use mcsv_common as c;
use pumpkin_plugin_api::common::GameMode;
use pumpkin_plugin_api::command::{ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::events::{EntityDamageByEntityEvent, EventHandler, EventPriority, EventRef, PlayerCommandPreprocessEvent, PlayerDeathEvent, PlayerJoinEvent, ProjectileLaunchEvent};
use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
use pumpkin_plugin_api::permissions::{FS_READ_DATA, FS_WRITE_DATA};
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::scheduler::{schedule_delayed_task, schedule_repeating_task};
use pumpkin_plugin_api::wit::pumpkin::plugin::server::CommandSender as ServerSender;
use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Server, register_plugin};

use crate::arena::{Fase, Luta};
use crate::defs::{self, Book, Config, Erro, Home, NS, Problem, PvpModo, Rank};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const P: &str = "&8[&bClans&8]&r ";
const FILE: &str = "clans.json";
const INVITE_TICKS: u64 = 20 * 300;

struct Trip {
    player: String,
    at: u64,
    from: (f64, f64, f64),
}

struct State {
    /// Messages for other plugins, queued by code that holds the state.
    recados: Vec<(&'static str, serde_json::Value)>,
    cfg: Config,
    book: Book,
    /// Invited player → clan tag, when.
    invites: HashMap<String, (String, u64)>,
    trips: Vec<Trip>,
    tick: u64,
    /// MINEVATES PATCH: tick of the last PvP hit per player (combat tag, no /clan home).
    combat: HashMap<String, u64>,
    /// MINEVATES PATCH: teams made in this run (name → prefix) and each player's team, so the
    /// `team` commands run only on a change. Pumpkin forgets teams at a restart.
    teams: HashMap<String, String>,
    team_of: HashMap<String, String>,
    /// MINEVATES PATCH: the war fight running now, and the last Friday it ran.
    luta: Option<Luta>,
    luta_feita: u64,
    /// MINEVATES PATCH: who shot each arrow or trident (Pumpkin names the projectile as the
    /// damager), with the tick, so /pvp and friendly fire hold for bows too.
    tiros: HashMap<i32, (i32, u64)>,
    /// Last time each visitor was sent out of the arena (one warning per `EXPULSA_SEG`).
    expulsos: HashMap<String, u64>,
}

/// MINEVATES PATCH: an arrow still flying after this long is forgotten (its hit counts as the arrow's).
const TIRO_TICKS: u64 = 20 * 30;

/// MINEVATES PATCH: 15 s, the same as `combat-tag-seconds` in Basics.
const COMBAT_TICKS: u64 = 15 * 20;

fn combat_left(st: &State, who: &str) -> u64 {
    st.combat.get(who).map_or(0, |at| (at + COMBAT_TICKS).saturating_sub(st.tick).div_ceil(20))
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn try_lock() -> Option<std::sync::MutexGuard<'static, Option<State>>> {
    match STATE.try_lock() {
        Ok(g) => Some(g),
        Err(std::sync::TryLockError::Poisoned(e)) => Some(e.into_inner()),
        Err(std::sync::TryLockError::WouldBlock) => None,
    }
}

fn msg(th: bool, thai: &str, english: &str) -> String {
    format!("{P}{}", if th { thai } else { english })
}

fn save(st: &State) {
    if !c::save_json(FILE, &st.book) {
        c::log_info("could not write clans.json");
    }
}

fn problem(th: bool, p: &Problem) -> String {
    let (t, e) = match p {
        Problem::BadTag => ("&cแท็กต้องเป็นตัวอักษรอังกฤษหรือตัวเลข 2 ถึง 6 ตัว", "&cA tag deve ter de 2 a 6 letras ou numeros"),
        Problem::BadName => ("&cต้องมีชื่อแคลน", "&cO clan precisa de um nome"),
        Problem::TagTaken => ("&cมีแคลนที่ใช้แท็กนี้แล้ว", "&cEssa tag ja esta em uso"),
        Problem::InAClan => ("&cอยู่ในแคลนอยู่แล้ว ออกก่อน", "&cVoce ja esta em um clan: saia dele primeiro"),
        Problem::NotInAClan => ("&cคุณไม่ได้อยู่ในแคลน", "&cVoce nao esta em nenhum clan"),
        Problem::NotAllowed => ("&cยศของคุณทำแบบนี้ไม่ได้", "&cSeu cargo nao pode fazer isso"),
        Problem::Full => ("&cแคลนเต็มแล้ว", "&cO clan esta cheio"),
        Problem::NotMember => ("&cผู้เล่นนี้ไม่ได้อยู่ในแคลนของคุณ", "&cEsse jogador nao esta no seu clan"),
        Problem::Leader => ("&cหัวหน้าต้องมอบแคลนให้คนอื่นก่อน (/clan leader <ผู้เล่น>) หรือยุบแคลน", "&cO lider precisa passar o clan antes (/clan leader <jogador>) ou desfaze-lo"),
    };
    msg(th, t, e)
}

/// MINEVATES PATCH (issue #76): `key` left a clan; they wait `espera-entrar-min` to enter another
/// (`so_do`: kicked out, the wait only holds for that clan). Off (0): nothing is kept.
fn marcar_saida(st: &mut State, key: &str, nome: &str, so_do: Option<&str>) {
    let now = c::now_secs();
    st.book.limpar_saidas(st.cfg.espera_entrar_min, now);
    if st.cfg.espera_entrar_min > 0 {
        st.book.marcar_saida(key, nome, so_do, now);
    }
}

/// MINEVATES PATCH (issue #76): the refusal while `key` waits to enter `tag` (`None`: create one).
fn espera_recusa(st: &State, key: &str, tag: Option<&str>) -> Option<String> {
    let falta = st.book.espera_falta(key, tag, st.cfg.espera_entrar_min, c::now_secs());
    if falta == 0 {
        return None;
    }
    let expulso = st.book.saidas.get(key).is_some_and(|s| s.so_do.is_some());
    let (o_que, para) = if expulso { ("foi expulso desse clan", "voltar") } else { ("saiu de um clan", "entrar em outro") };
    Some(msg(false, "", &format!("&cVoce {o_que} ha pouco. Espere mais {} para {para}.", tempo(falta))))
}

/// MINEVATES PATCH (issue #76): "42 min", "1 h 5 min"; rounds up, so it never says 0.
fn tempo(seg: u64) -> String {
    let min = seg.div_ceil(60).max(1);
    match (min / 60, min % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// MINEVATES PATCH (issue #76): `/clan liberar <player>` (admin or console).
fn liberar(st: &mut State, quem: Option<&String>) -> String {
    let Some(quem) = quem else { return "&f/clan liberar <jogador>".into() };
    match st.book.liberar(quem) {
        Some(nome) => {
            save(st);
            format!("&a{nome} ja pode entrar em um clan")
        }
        None => format!("&7{quem} nao esta esperando para entrar em um clan"),
    }
}

/// Tell every online member of a clan.
fn tell_clan(server: &Server, book: &Book, tag: &str, line: &str) {
    let Some(clan) = book.by_tag(tag) else { return };
    for m in &clan.members {
        if let Some(p) = c::game::online(server, &m.key) {
            c::tell(&p, line);
        }
    }
}

/// The key of a player by name: online first, then members of clans.
fn key_by_name(st: &State, server: &Server, name: &str) -> Option<(String, String)> {
    if let Some(p) = server.get_all_players().into_iter().find(|p| p.get_name().eq_ignore_ascii_case(name)) {
        return Some((c::game::key(&p), p.get_name()));
    }
    st.book.clans.iter().flat_map(|c| &c.members).find(|m| m.name.eq_ignore_ascii_case(name)).map(|m| (m.key.clone(), m.name.clone()))
}

/// `admin`: the sender has `clans:admin`, asked before the state is locked.
fn run(st: &mut State, sender: &CommandSender, server: &Server, admin: bool, w: &[String]) -> Vec<String> {
    let th = st.cfg.thai();
    let Some(p) = c::sender_player(sender) else {
        // The console: admin words only
        return match w.first().map(|s| s.to_ascii_lowercase()).as_deref() {
            Some("version") => vec![format!("Clans {VERSION}")],
            Some("list") if st.book.clans.is_empty() => vec!["no clans yet".into()],
            Some("list") => st.book.clans.iter().map(|cl| format!("{} {} ({})", cl.tag, cl.name, cl.members.len())).collect(),
            Some("delete") => match w.get(1).and_then(|t| st.book.clans.iter().position(|cl| cl.tag.eq_ignore_ascii_case(t))) {
                Some(at) => {
                    st.book.clans.remove(at);
                    save(st);
                    vec!["deleted".into()]
                }
                None => vec!["no such clan".into()],
            },
            Some("reload") => {
                st.cfg = c::load_config::<Config>("config.toml").cleaned();
                vec!["settings read again".into()]
            }
            Some("liberar") => vec![liberar(st, w.get(1))],
            _ => vec!["clans version | list | delete <tag> | liberar <jogador> | reload".into()],
        };
    };
    let me = c::game::key(&p);
    let name = p.get_name();
    let mine = st.book.of(&me).map(|cl| cl.tag.clone());
    match w.first().map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("invite") => {
            let Some(tag) = mine else { return vec![problem(th, &Problem::NotInAClan)] };
            if st.book.of(&me).and_then(|cl| cl.rank_of(&me)) < Some(Rank::Officer) {
                return vec![problem(th, &Problem::NotAllowed)];
            }
            let Some(target) = w.get(1).and_then(|n| server.get_all_players().into_iter().find(|p| p.get_name().eq_ignore_ascii_case(n))) else { return vec![msg(th, "&cผู้เล่นไม่ได้ออนไลน์", "&cEsse jogador nao esta online")] };
            st.invites.insert(c::game::key(&target), (tag.clone(), st.tick));
            let button = c::color(if th { "&a[เข้าร่วม]" } else { "&a[Entrar]" }).click_run_command(&format!("/clan join {tag}"));
            target.send_system_message(pumpkin_plugin_api::text::TextComponent::text("").add_child(c::color(&msg(th, &format!("&f{name} เชิญคุณเข้าแคลน [{tag}] "), &format!("&f{name} te convidou para o clan [{tag}] ")))).add_child(button), false);
            vec![msg(th, &format!("&aเชิญ {} แล้ว", target.get_name()), &format!("&aConvite enviado para {}", target.get_name()))]
        }
        Some("join") => {
            let Some(tag) = w.get(1) else { return vec![msg(th, "&f/clan join <แท็ก>", "&f/clan join <tag>")] };
            let invited = st.invites.get(&me).is_some_and(|(t, at)| t.eq_ignore_ascii_case(tag) && st.tick < at + INVITE_TICKS);
            if !invited {
                return vec![msg(th, "&cยังไม่มีคำเชิญจากแคลนนี้", "&cVoce nao tem convite desse clan")];
            }
            // MINEVATES PATCH (issue #76): the wait after leaving a clan
            if st.book.of(&me).is_none()
                && let Some(recusa) = espera_recusa(st, &me, Some(tag.as_str()))
            {
                return vec![recusa];
            }
            match st.book.join(tag, &me, &name, st.cfg.max_members, c::now_secs()) {
                Ok(()) => {
                    st.invites.remove(&me);
                    save(st);
                    let tag = st.book.of(&me).map(|cl| cl.tag.clone()).unwrap_or_default();
                    tell_clan(server, &st.book, &tag, &msg(th, &format!("&a{name} เข้าแคลนแล้ว"), &format!("&a{name} entrou no clan")));
                    Vec::new()
                }
                Err(e) => vec![problem(th, &e)],
            }
        }
        Some("leave") => {
            // MINEVATES PATCH (issue #76): with a wait to enter another clan, warn and ask to confirm
            let espera = st.cfg.espera_entrar_min;
            if espera > 0 && !matches!(w.get(1).map(|s| s.to_ascii_lowercase()).as_deref(), Some("confirmar" | "confirm")) {
                return match st.book.of(&me).map(|cl| cl.rank_of(&me) == Some(Rank::Leader)) {
                    None => vec![problem(th, &Problem::NotInAClan)],
                    Some(true) => vec![problem(th, &Problem::Leader)],
                    Some(false) => vec![
                        msg(false, "", &format!("&eSe sair, voce espera {} para entrar em outro clan (ou criar um), inclusive para voltar a este.", tempo(u64::from(espera) * 60))),
                        "&7Para sair mesmo assim: &f/clan leave confirmar".into(),
                    ],
                };
            }
            match st.book.leave(&me) {
                Ok(()) => {
                    marcar_saida(st, &me, &name, None);
                    save(st);
                    if let Some(tag) = &mine {
                        tell_clan(server, &st.book, tag, &msg(th, &format!("&7{name} ออกจากแคลน"), &format!("&7{name} saiu do clan")));
                    }
                    vec![msg(th, "&7ออกจากแคลนแล้ว", "&7Voce saiu do clan")]
                }
                Err(e) => vec![problem(th, &e)],
            }
        }
        Some(verb @ ("kick" | "promote" | "demote" | "leader")) => {
            let Some((who, who_name)) = w.get(1).and_then(|n| key_by_name(st, server, n)) else { return vec![msg(th, "&cไม่รู้จักผู้เล่นนี้", "&cJogador desconhecido")] };
            let done = match verb {
                "kick" => st.book.kick(&me, &who),
                "promote" => st.book.set_rank(&me, &who, Rank::Officer),
                "demote" => st.book.set_rank(&me, &who, Rank::Member),
                _ => st.book.set_rank(&me, &who, Rank::Leader),
            };
            match done {
                Ok(()) => {
                    // MINEVATES PATCH (issue #76): kicked out, they only wait to come back to this clan
                    if verb == "kick" {
                        marcar_saida(st, &who, &who_name, mine.as_deref());
                    }
                    save(st);
                    let line = match verb {
                        "kick" => msg(th, &format!("&7{who_name} ถูกนำออกจากแคลน"), &format!("&7{who_name} foi expulso do clan")),
                        "leader" => msg(th, &format!("&a{who_name} เป็นหัวหน้าแคลนแล้ว"), &format!("&a{who_name} agora e o lider do clan")),
                        _ => msg(th, &format!("&a{who_name} เปลี่ยนยศแล้ว"), &format!("&aO cargo de {who_name} mudou")),
                    };
                    if let Some(tag) = &mine {
                        tell_clan(server, &st.book, tag, &line);
                    }
                    if verb == "kick"
                        && let Some(k) = c::game::online(server, &who)
                    {
                        c::tell(&k, &line);
                    }
                    Vec::new()
                }
                Err(e) => vec![problem(th, &e)],
            }
        }
        Some("info") => {
            let clan = match w.get(1) {
                Some(tag) => st.book.by_tag(tag),
                None => st.book.of(&me),
            };
            let Some(clan) = clan else { return vec![msg(th, "&cไม่มีแคลนนี้", "&cEsse clan nao existe")] };
            let mut out = vec![msg(th, &format!("&b[{}] &f{} &7สมาชิก {}/{}", clan.tag, clan.name, clan.members.len(), st.cfg.max_members), &format!("&b[{}] &f{} &7{}/{} membros", clan.tag, clan.name, clan.members.len(), st.cfg.max_members))];
            let mut members = clan.members.clone();
            members.sort_by(|a, b| b.rank.cmp(&a.rank).then(a.name.cmp(&b.name)));
            out.extend(members.iter().map(|m| format!("&8- &f{} &7{}{}", m.name, m.rank.label(th), if c::game::online(server, &m.key).is_some() { " &a●" } else { "" })));
            out.push(format!("&7PvP: &f{}", clan.pvp.nome()));
            if clan.pacifico {
                out.push("&a☮ Clan pacifico: &7nao compete; griefing no territorio dele e punido".to_owned());
            }
            out
        }
        // MINEVATES PATCH: /clan pacifico (issue #103), leader only.
        Some("pacifico" | "pacífico") => {
            let Some(clan) = st.book.of(&me) else { return vec![problem(th, &Problem::NotInAClan)] };
            let ligado = clan.pacifico;
            if w.get(1).map(String::as_str) != Some("confirmar") {
                let dias = st.cfg.pacifico_dias;
                return if ligado {
                    vec![
                        format!("{P}&a☮ O clan [{}] e pacifico.", clan.tag),
                        format!("&7O lider pode desfazer {dias} dias depois de ligar: &f/clan pacifico confirmar"),
                    ]
                } else {
                    vec![
                        format!("{P}&7Clan pacifico: o clan abre mao de competir e o territorio fica protegido."),
                        "&8- &7PvP de todos os membros travado em desligado, sem guerra de clans".to_owned(),
                        "&8- &7Nos terrenos dos membros e ate 16 blocos em volta, quem e de fora nao quebra, nao coloca, nao usa balde e nao fere animais".to_owned(),
                        "&8- &7Quem entra ve o aviso, e um holograma fica na casa do clan (/clan sethome)".to_owned(),
                        format!("&8- &7So da para desfazer {dias} dias depois. Sem custo."),
                        "&7O lider confirma com &f/clan pacifico confirmar".to_owned(),
                    ]
                };
            }
            if let Some(m) = clan.members.iter().find(|m| combat_left(st, &m.key) > 0) {
                return vec![format!("{P}&c{} esta em combate: espere a luta acabar", m.name)];
            }
            match st.book.mudar_pacifico(&me, &st.cfg, c::now_secs()) {
                Ok((agora, tag)) => {
                    save(st);
                    holo_pacifico(st, &tag);
                    let texto = if agora {
                        format!("{P}&a☮ O clan [{tag}] agora e pacifico: PvP desligado, fora da guerra, territorio protegido")
                    } else {
                        format!("{P}&7O clan [{tag}] deixou de ser pacifico. O PvP continua desligado ate o lider mudar (/clan pvp)")
                    };
                    tell_clan(server, &st.book, &tag, &texto);
                    st.recados.push(("eventos", serde_json::json!({ "kind": "discord", "texto": if agora { format!("☮️ [{tag}] agora é um clan pacífico") } else { format!("[{tag}] deixou de ser um clan pacífico") } })));
                    Vec::new()
                }
                Err(defs::PacErro::Cargo) => vec![problem(th, &Problem::NotAllowed)],
                Err(defs::PacErro::Espera(s)) => vec![format!("{P}&cO clan so pode deixar de ser pacifico daqui a {}d{}h", s / 86_400, s % 86_400 / 3600)],
            }
        }
        Some("list") => {
            let mut out = vec![msg(th, &format!("&fแคลน {} แคลน", st.book.clans.len()), &format!("&f{} clan(s)", st.book.clans.len()))];
            let mut list: Vec<&defs::Clan> = st.book.clans.iter().collect();
            list.sort_by(|a, b| b.members.len().cmp(&a.members.len()));
            out.extend(list.iter().take(30).map(|cl| format!("&b[{}] &f{} &7({})", cl.tag, cl.name, cl.members.len())));
            out
        }
        Some("chat" | "c") => {
            // MINEVATES PATCH: a player's `/clan c` is turned into `/cc` before it gets here
            // (OnArenaCommand); clan chat is a channel of Basics.
            vec![msg(th, "&f/cc <ข้อความ>", "&f/cc <mensagem>")]
        }
        Some("sethome") => {
            let Some(clan) = st.book.of_mut(&me) else { return vec![problem(th, &Problem::NotInAClan)] };
            if clan.rank_of(&me) < Some(Rank::Officer) {
                return vec![problem(th, &Problem::NotAllowed)];
            }
            let at = p.get_position();
            clan.home = Some(Home { world: p.get_world().get_dimension(), x: at.0, y: at.1, z: at.2, yaw: p.get_yaw() });
            let tag = clan.tag.clone();
            save(st);
            holo_pacifico(st, &tag);
            vec![msg(th, "&aตั้งบ้านแคลนแล้ว", "&aCasa do clan definida")]
        }
        Some("home") => {
            let Some(clan) = st.book.of(&me) else { return vec![problem(th, &Problem::NotInAClan)] };
            if clan.home.is_none() {
                return vec![msg(th, "&cแคลนยังไม่มีบ้าน (/clan sethome)", "&cO clan ainda nao tem casa (/clan sethome)")];
            }
            let fight = combat_left(st, &me);
            if fight > 0 {
                return vec![format!("&cVoce esta em combate! Espere {fight}s para se teleportar.")];
            }
            st.trips.retain(|t| t.player != me);
            st.trips.push(Trip { player: me, at: st.tick + u64::from(st.cfg.home_delay) * 20, from: p.get_position() });
            vec![msg(th, &format!("&7ยืนนิ่ง {} วินาที", st.cfg.home_delay), &format!("&7Fique parado por {}s", st.cfg.home_delay))]
        }
        Some("ff") => {
            let Some(clan) = st.book.of_mut(&me) else { return vec![problem(th, &Problem::NotInAClan)] };
            if clan.rank_of(&me) != Some(Rank::Leader) {
                return vec![problem(th, &Problem::NotAllowed)];
            }
            clan.friendly_fire = matches!(w.get(1).map(String::as_str), Some("on"));
            let on = clan.friendly_fire;
            save(st);
            vec![msg(th, if on { "&7สมาชิกตีกันได้แล้ว" } else { "&7สมาชิกตีกันไม่ได้แล้ว" }, if on { "&7Agora os membros podem se atacar" } else { "&7Agora os membros nao podem se atacar" })]
        }
        // MINEVATES PATCH: /clan pvp [livre|ligado|desligado]: the leader locks the members' PvP.
        // On by default; once per `pvp-espera-horas`, and leaving "on" costs `pvp-custo`.
        Some("pvp") => {
            let Some(clan) = st.book.of(&me) else { return vec![problem(th, &Problem::NotInAClan)] };
            let Some(modo) = w.get(1).and_then(|m| PvpModo::de(m)) else {
                return vec![
                    format!("{P}&7PvP do clan: &f{}", clan.pvp.nome()),
                    format!("&7O lider muda com &f/clan pvp ligado|livre|desligado &7(voltar para ligado e livre; sair do ligado so {}h depois da ultima mudanca e custa {} do caixa)", st.cfg.pvp_espera_horas, pilas(st.cfg.pvp_custo)),
                ];
            };
            // Ninguem do clan muda de lado no meio de uma luta
            if let Some(m) = clan.members.iter().find(|m| combat_left(st, &m.key) > 0) {
                return vec![format!("{P}&c{} esta em combate: espere a luta acabar", m.name)];
            }
            let tag = clan.tag.clone();
            match st.book.mudar_pvp(&me, modo, &st.cfg, c::now_secs()) {
                Ok(custo) => {
                    save(st);
                    let pago = if custo > 0.0 { format!(" &8(-{} do caixa)", pilas(custo)) } else { String::new() };
                    tell_clan(server, &st.book, &tag, &format!("{P}&7O lider mudou o PvP do clan: &f{}{pago}", modo.nome()));
                    Vec::new()
                }
                Err(defs::PvpErro::Cargo) => vec![problem(th, &Problem::NotAllowed)],
                Err(defs::PvpErro::Igual) => vec![format!("{P}&7O PvP do clan ja esta {}", modo.nome())],
                Err(defs::PvpErro::Espera(s)) => vec![format!("{P}&cO clan so pode sair do PvP ligado daqui a {}h{:02}min (ligar e na hora)", s / 3600, s % 3600 / 60)],
                Err(defs::PvpErro::Pacifico) => vec![format!("{P}&cClan pacifico tem o PvP sempre desligado (veja /clan pacifico)")],
                Err(defs::PvpErro::SemCaixa(tem)) => vec![format!("{P}&cSair do PvP ligado custa {} e o caixa tem {}. Deposite com /clan caixa depositar <valor>", pilas(st.cfg.pvp_custo), pilas(tem))],
            }
        }
        // MINEVATES PATCH: /pvp [on|off]: a player's own PvP (off until they turn it on).
        Some("meupvp") => {
            let agora = st.book.pvp_de(&me);
            let Some(quer) = (match w.get(1).map(|s| s.to_ascii_lowercase()).as_deref() {
                None => Some(!agora),
                Some("on" | "ligar" | "ligado") => Some(true),
                Some("off" | "desligar" | "desligado") => Some(false),
                Some(_) => None,
            }) else {
                return vec![format!("{P}&7Use &f/pvp &7(troca), &f/pvp on &7ou &f/pvp off")];
            };
            if let Some(clan) = st.book.of(&me).filter(|cl| cl.pvp != PvpModo::Livre) {
                return vec![format!("{P}&cO lider travou o PvP do clan [{}]: {}", clan.tag, clan.pvp.nome())];
            }
            let fight = combat_left(st, &me);
            if fight > 0 && quer != agora {
                return vec![format!("{P}&cVoce esta em combate! Espere {fight}s para mudar o PvP.")];
            }
            if quer {
                st.book.pvp.insert(me);
            } else {
                st.book.pvp.remove(&me);
            }
            save(st);
            vec![if quer { format!("{P}&cPvP ligado &4⚔ &7Quem tambem estiver com PvP ligado pode te atacar (fora dos terrenos).") } else { format!("{P}&aPvP desligado &2☮ &7Ninguem te ataca e voce nao ataca ninguem.") }]
        }
        // MINEVATES PATCH: /clan color <cor>, leader only; without a colour it lists them.
        Some("color" | "cor") => {
            let Some(clan) = st.book.of_mut(&me) else { return vec![problem(th, &Problem::NotInAClan)] };
            let list = || crate::defs::COLORS.iter().map(|(pt, _, code)| format!("{code}{pt}")).collect::<Vec<_>>().join("&7, ");
            let Some(code) = w.get(1).and_then(|c| crate::defs::color_code(c)) else {
                return vec![format!("&7Use &f/clan color <cor>&7: {}", list())];
            };
            if clan.rank_of(&me) != Some(Rank::Leader) {
                return vec![problem(th, &Problem::NotAllowed)];
            }
            clan.color = Some(code.to_owned());
            let tag = clan.tag.clone();
            save(st);
            vec![format!("&7Cor da tag: {code}[{tag}]")]
        }
        Some("delete") if admin => match w.get(1).and_then(|t| st.book.clans.iter().position(|cl| cl.tag.eq_ignore_ascii_case(t))) {
            Some(at) => {
                st.book.clans.remove(at);
                save(st);
                vec![msg(th, "&aลบแคลนแล้ว", "&aClan apagado")]
            }
            None => vec![msg(th, "&cไม่มีแคลนนี้", "&cEsse clan nao existe")],
        },
        Some("reload") if admin => {
            st.cfg = c::load_config::<Config>("config.toml").cleaned();
            vec![msg(st.cfg.thai(), "&aอ่านค่าตั้งใหม่แล้ว", "&aConfiguracao recarregada")]
        }
        // MINEVATES PATCH (issue #76): the staff ends someone's wait to enter a clan
        Some("liberar") if admin => vec![msg(false, "", &liberar(st, w.get(1)))],
        Some("version") => vec![format!("Clans {VERSION}")],
        _ => {
            let mut out = vec![
                msg(th, "&f/clan create <แท็ก> <ชื่อ> &7| &finvite <ผู้เล่น> &7| &fjoin <แท็ก> &7| &fleave &7| &finfo [แท็ก] &7| &flist", "&f/clan create <tag> <nome> &7| &finvite <jogador> &7| &fjoin <tag> &7| &fleave &7| &finfo [tag] &7| &flist"),
                msg(th, "&f/clan kick|promote|demote|leader <ผู้เล่น> &7| &fdisband confirm &7| &fsethome &7| &fhome &7| &fff on|off &7| &f/cc <ข้อความ>", "&f/clan kick|promote|demote|leader <jogador> &7| &fdisband confirm &7| &fsethome &7| &fhome &7| &fff on|off &7| &fpvp ligado|livre|desligado &7| &fpacifico &7| &fcolor <cor> &7| &f/cc <mensagem> &7| &f/pvp"),
            ];
            if admin {
                out.push(msg(th, "&f/clan delete <แท็ก> &7| &freload &7| &fversion", "&f/clan delete <tag> &7| &fliberar <jogador> &7| &freload &7| &fversion"));
            }
            out
        }
    }
}

/// Runs `f` on the state; `None` when it is busy or not loaded.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    try_lock().as_mut().and_then(|g| g.as_mut()).map(f)
}

/// The verbs that move money through Basics (IPC): `create`, `disband` and `caixa`. The state is
/// locked only between the calls. `None`: not one of these, `run` answers it.
async fn run_money(sender: &CommandSender, server: &Server, w: &[String]) -> Option<Vec<String>> {
    let verb = w.first().map(|s| s.to_ascii_lowercase());
    if !matches!(verb.as_deref(), Some("create" | "disband" | "caixa")) {
        return None;
    }
    let p = c::sender_player(sender)?;
    let me = c::game::key(&p);
    let name = p.get_name();
    let rest = |n: usize| w.iter().skip(n).cloned().collect::<Vec<_>>().join(" ");
    let Some((th, mine)) = with(|st| (st.cfg.thai(), st.book.of(&me).map(|cl| cl.tag.clone()))) else { return Some(Vec::new()) };
    Some(match verb.as_deref() {
        Some("create") => {
            let (Some(tag), name_text) = (w.get(1), rest(2)) else { return Some(vec![msg(th, "&f/clan create <แท็ก> <ชื่อแคลน>", "&f/clan create <tag> <nome>")]) };
            let clan_name = if name_text.trim().is_empty() { tag.clone() } else { name_text };
            // MINEVATES PATCH (issue #76): who left a clan waits to create one too
            if mine.is_none()
                && let Some(recusa) = with(|st| espera_recusa(st, &me, None)).flatten()
            {
                return Some(vec![recusa]);
            }
            let Some(cost) = with(|st| st.cfg.create_cost) else { return Some(Vec::new()) };
            if cost > 0.0 {
                if mine.is_some() {
                    return Some(vec![problem(th, &Problem::InAClan)]);
                }
                match c::game::money::withdraw(&name, cost).await {
                    Some(Ok(_)) => {}
                    Some(Err(_)) => return Some(vec![msg(th, &format!("&cต้องมีเงิน {cost} เพื่อตั้งแคลน"), &format!("&cCriar um clan custa {cost} pilas"))]),
                    None => return Some(vec![msg(th, "&cระบบเงิน (Basics) ไม่ตอบ ลองใหม่", "&cO sistema de dinheiro (Basics) nao respondeu: tente de novo")]),
                }
            }
            let done = with(|st| {
                let r = st.book.create(tag, &clan_name, &me, &name, c::now_secs());
                if r.is_ok() {
                    save(st);
                }
                r
            });
            match done {
                Some(Ok(())) => vec![msg(th, &format!("&aตั้งแคลน [{tag}] แล้ว เชิญเพื่อนด้วย /clan invite <ผู้เล่น>"), &format!("&aClan [{tag}] criado: convide amigos com /clan invite <jogador>"))],
                Some(Err(e)) => {
                    if cost > 0.0 {
                        let _ = c::game::money::deposit(&name, cost).await;
                    }
                    vec![problem(th, &e)]
                }
                None => {
                    if cost > 0.0 {
                        let _ = c::game::money::deposit(&name, cost).await;
                    }
                    Vec::new()
                }
            }
        }
        Some("disband") => {
            if w.get(1).map(String::as_str) != Some("confirm") {
                return Some(vec![msg(th, "&cพิมพ์ /clan disband confirm เพื่อยุบแคลน", "&cDigite /clan disband confirm para desfazer o clan")]);
            }
            let Some(done) = with(|st| {
                st.book.disband(&me).map(|clan| {
                    // MINEVATES PATCH: the bank (and a fee not yet spent) goes to the leader
                    let mut total = clan.caixa;
                    if let Some(at) = st.book.guerra.inscritos.iter().position(|i| i.tag == clan.tag) {
                        let i = st.book.guerra.inscritos.remove(at);
                        if !st.book.guerra.encerrada {
                            total += i.pago;
                        }
                    }
                    // MINEVATES PATCH (issue #76): the leader who undid it waits; the members do not
                    marcar_saida(st, &me, &name, None);
                    save(st);
                    holo_pacifico(st, &clan.tag);
                    (clan, total)
                })
            }) else {
                return Some(Vec::new());
            };
            match done {
                Ok((clan, total)) => {
                    if total > 0.0 && c::game::money::deposit(&name, total).await.is_none() {
                        c::log_info(&format!("clans: {total} pilas do caixa de [{}] nao chegaram a {name}", clan.tag));
                    }
                    for m in &clan.members {
                        if let Some(o) = c::game::online(server, &m.key) {
                            c::tell(&o, &msg(th, &format!("&7แคลน [{}] ถูกยุบแล้ว", clan.tag), &format!("&7O clan [{}] foi desfeito", clan.tag)));
                        }
                    }
                    Vec::new()
                }
                Err(e) => vec![problem(th, &e)],
            }
        }
        // MINEVATES PATCH: the clan's bank
        _ => {
            let Some(tag) = mine else { return Some(vec![problem(th, &Problem::NotInAClan)]) };
            let valor = w.get(2).and_then(|v| v.replace(',', ".").parse::<f64>().ok()).filter(|v| v.is_finite() && *v >= 0.01).map(|v| (v * 100.0).round() / 100.0);
            match (w.get(1).map(|s| s.to_ascii_lowercase()).as_deref(), valor) {
                (None, _) => {
                    let saldo = with(|st| st.book.by_tag(&tag).map_or(0.0, |cl| cl.caixa)).unwrap_or_default();
                    vec![msg(th, &format!("&eCaixa do clan: &a{}", pilas(saldo)), &format!("&eCaixa do clan: &a{}", pilas(saldo))), "&7/clan caixa depositar <valor> &8| &7/clan caixa sacar <valor> &8(so o lider)".into()]
                }
                (Some("depositar"), Some(v)) => match c::game::money::withdraw(&name, v).await {
                    Some(Ok(_)) => {
                        let guardado = with(|st| {
                            let saldo = st.book.depositar_caixa(&tag, v)?;
                            save(st);
                            tell_clan(server, &st.book, &tag, &msg(false, "", &format!("&a{name} depositou {} no caixa &7(agora {})", pilas(v), pilas(saldo))));
                            Some(())
                        })
                        .flatten();
                        // The clan was disbanded while Basics answered: the money goes back
                        if guardado.is_none() {
                            let _ = c::game::money::deposit(&name, v).await;
                            return Some(vec![msg(false, "", "&cO clan nao existe mais: o dinheiro voltou para voce")]);
                        }
                        Vec::new()
                    }
                    Some(Err(tem)) => vec![msg(false, "", &format!("&cVoce tem so {}", pilas(tem)))],
                    None => vec![msg(false, "", "&cO sistema de dinheiro (Basics) nao respondeu: tente de novo")],
                },
                (Some("sacar"), Some(v)) => {
                    let tirado = with(|st| {
                        if st.book.of(&me).and_then(|cl| cl.rank_of(&me)) != Some(Rank::Leader) {
                            return Err(vec![msg(false, "", "&cSo o lider saca do caixa")]);
                        }
                        let Some(cl) = st.book.clans.iter_mut().find(|cl| cl.tag == tag) else { return Err(Vec::new()) };
                        if cl.caixa + 1e-9 < v {
                            return Err(vec![msg(false, "", &format!("&cO caixa tem so {}", pilas(cl.caixa)))]);
                        }
                        cl.caixa -= v;
                        Ok(())
                    });
                    match tirado {
                        None => return Some(Vec::new()),
                        Some(Err(lines)) => return Some(lines),
                        Some(Ok(())) => {}
                    }
                    let pago = c::game::money::deposit(&name, v).await.is_some();
                    // ponytail: if the state is busy here the bank keeps the withdrawal in memory; never seen, the guest has one thread
                    let _ = with(|st| {
                        let Some(cl) = st.book.clans.iter_mut().find(|cl| cl.tag == tag) else {
                            if !pago {
                                c::log_info(&format!("clans: {v} pilas do caixa de [{tag}] nao chegaram a {name}, e o clan foi desfeito"));
                            }
                            return;
                        };
                        if !pago {
                            cl.caixa += v;
                            return;
                        }
                        let saldo = cl.caixa;
                        save(st);
                        tell_clan(server, &st.book, &tag, &msg(false, "", &format!("&e{name} sacou {} do caixa &7(agora {})", pilas(v), pilas(saldo))));
                    });
                    if pago { Vec::new() } else { vec![msg(false, "", "&cO sistema de dinheiro (Basics) nao respondeu: tente de novo")] }
                }
                _ => vec![msg(false, "", "&f/clan caixa &7| &f/clan caixa depositar <valor> &7| &f/clan caixa sacar <valor>")],
            }
        }
    })
}

async fn on_tick(server: Server) {
    let mut viagens = Vec::new();
    let feito = {
        let Some(mut guard) = try_lock() else { return };
        let Some(st) = guard.as_mut() else { return };
        st.tick += 1;
        if st.tick % 20 == 0 {
            Some(arena_tick(st, &server))
        } else {
            trips_due(st, &server, &mut viagens);
            None
        }
    };
    if let Some(feito) = feito {
        feito.fazer(&server).await;
        return;
    }
    for (p, home, world) in viagens {
        p.teleport((home.x, home.y, home.z), Some(home.yaw), None, world).await;
    }
}

/// The /clan home trips whose wait is over: who goes where (teleported after the lock).
fn trips_due(st: &mut State, server: &Server, out: &mut Vec<(Player, Home, pumpkin_plugin_api::world::World)>) {
    if st.trips.is_empty() {
        return;
    }
    let th = st.cfg.thai();
    let tick = st.tick;
    let (due, wait): (Vec<Trip>, Vec<Trip>) = std::mem::take(&mut st.trips).into_iter().partition(|t| tick >= t.at);
    st.trips = wait;
    for t in due {
        let Some(p) = c::game::online(server, &t.player) else { continue };
        if c::game::dist2(p.get_position(), t.from) > 0.25 {
            c::action_bar(&p, &msg(th, "&cขยับแล้ว ยกเลิกการวาร์ป", "&cVoce se mexeu: teleporte cancelado"));
            continue;
        }
        if combat_left(st, &t.player) > 0 {
            c::action_bar(&p, "&cVoce entrou em combate: teleporte cancelado");
            continue;
        }
        let Some(home) = st.book.of(&t.player).and_then(|cl| cl.home.clone()) else { continue };
        if let Some(world) = c::game::world_named(server, &home.world) {
            out.push((p, home, world));
        }
    }
}

/// MINEVATES PATCH: the `team` commands that put these players in the team of their clan tag
/// (see `defs::team_for`); only what changed. Admins (Basics `/eco`) get `[Admin]` too; this
/// replaced equipe.sk. Runs at a join and after every /clan command, never on a timer.
/// `players`: each with whether they have `basics:command.eco` (see `with_eco`).
fn team_commands(st: &mut State, players: &[(Player, bool)]) -> Vec<String> {
    let mut out = Vec::new();
    for (p, eco) in players {
        let k = c::game::key(p);
        let clan = st.book.of(&k).map(|cl| (cl.tag.as_str(), cl.color.as_deref()));
        let (team, prefix, suffix) = defs::team_for(clan, *eco, st.book.pvp_de(&k));
        let name = p.get_name();
        let look = format!("{prefix}{suffix}");
        if st.teams.get(&team) != Some(&look) {
            if !st.teams.contains_key(&team) {
                out.push(format!("team add {team}"));
                if team.starts_with("adm") {
                    out.push(format!("team modify {team} color red"));
                }
            }
            out.push(format!("team modify {team} prefix {prefix}"));
            out.push(format!("team modify {team} suffix {suffix}"));
            st.teams.insert(team.clone(), look);
        }
        if st.team_of.get(&k) != Some(&team) {
            out.push(format!("team join {team} {name}"));
            st.team_of.insert(k, team);
        }
    }
    out
}

/// Asked before the state is locked: the permission check is async.
async fn with_eco(players: Vec<Player>) -> Vec<(Player, bool)> {
    let mut out = Vec::with_capacity(players.len());
    for p in players {
        let eco = p.has_permission("basics:command.eco".into()).await;
        out.push((p, eco));
    }
    out
}

/// Outside the lock: a command runs before `execute_command` returns.
/// MINEVATES PATCH: Pumpkin keeps one scoreboard per world and sends a team change only to the
/// players of the world the command ran in (the console's is the overworld), and a player who
/// changes worlds is not sent the scoreboard again. So every team command runs in every world:
/// someone in the Nether saw the old PvP sign, and someone who joined there saw no clan tag.
async fn run_teams(server: &Server, commands: Vec<String>) {
    if commands.is_empty() {
        return;
    }
    let worlds: Vec<String> = server.get_all_worlds().into_iter().map(|w| w.get_dimension()).collect();
    for command in commands {
        for dim in &worlds {
            server.execute_command(format!("execute in {dim} run {command}"), ServerSender::Console).await;
        }
    }
}

/// MINEVATES PATCH: the tag shows from the join (Pumpkin forgets teams at a restart).
struct OnJoin;
impl EventHandler<PlayerJoinEvent> for OnJoin {
    async fn handle(&self, server: Server, ev: EventRef<'_, PlayerJoinEvent>) {
        let Ok(e) = ev.get() else { return };
        let players = with_eco(vec![e.player]).await;
        let teams = with(|st| team_commands(st, &players)).unwrap_or_default();
        run_teams(&server, teams).await;
    }
}

/// Members of one clan do not hurt each other (unless the clan allows it). MINEVATES PATCH:
/// outside the arena a hit between players needs both with PvP on (`/pvp`, `/clan pvp`).
struct OnHit;
impl EventHandler<EntityDamageByEntityEvent> for OnHit {
    async fn handle(&self, server: Server, ev: EventRef<'_, EntityDamageByEntityEvent>) {
        let Ok(e) = ev.get() else { return };
        if e.cancelled {
            return;
        }
        let Some(mut guard) = try_lock() else { return };
        let Some(st) = guard.as_mut() else { return };
        let players = server.get_all_players();
        let find = |id: i32| players.iter().find(|p| p.as_entity().get_id() as i32 == id);
        // An arrow or trident: whoever shot it
        let damager = st.tiros.get(&e.damager_id).map_or(e.damager_id, |(dono, _)| *dono);
        let (Some(pa), Some(pb)) = (find(damager), find(e.entity_id)) else { return };
        let (a, b) = (c::game::key(pa), c::game::key(pb));
        if a == b {
            return;
        }
        if !st.book.clans.is_empty() && st.book.friends(&a, &b) {
            let _ = ev.update(|e| e.cancelled = true);
            return;
        }
        // During a war fighters and everyone else do not hurt each other (arrows from the stands)
        if let Some(l) = &st.luta
            && l.vivos.contains_key(&a) != l.vivos.contains_key(&b)
        {
            let _ = ev.update(|e| e.cancelled = true);
            return;
        }
        let mundo = |p: &Player| p.get_world().get_dimension();
        let na_arena = st.cfg.arena.dentro(&mundo(pa), pa.get_position()) && st.cfg.arena.dentro(&mundo(pb), pb.get_position());
        if !na_arena && !(st.book.pvp_de(&a) && st.book.pvp_de(&b)) {
            let _ = ev.update(|e| e.cancelled = true);
            let aviso = if st.book.pvp_de(&a) { format!("&c{} esta com PvP desligado &7☮", pb.get_name()) } else { "&cSeu PvP esta desligado &7(/pvp para ligar)".to_owned() };
            c::action_bar(pa, &aviso);
            return;
        }
        // MINEVATES PATCH: a real PvP hit tags both players
        let now = st.tick;
        st.combat.insert(a, now);
        st.combat.insert(b, now);
    }
}

/// MINEVATES PATCH: remember who shot each projectile (see `State::tiros`).
struct OnLaunch;
impl EventHandler<ProjectileLaunchEvent> for OnLaunch {
    async fn handle(&self, _server: Server, ev: EventRef<'_, ProjectileLaunchEvent>) {
        let Ok(e) = ev.get() else { return };
        if let (Some(dono), Some(st)) = (e.shooter_id, try_lock().as_mut().and_then(|g| g.as_mut())) {
            let agora = st.tick;
            st.tiros.retain(|_, (_, t)| agora.saturating_sub(*t) < TIRO_TICKS);
            st.tiros.insert(e.entity_id, (dono, agora));
        }
    }
}

async fn answer(sender: &CommandSender, server: &Server, w: &[String]) -> i32 {
    let admin = c::has_perm(sender, &format!("{NS}:admin")).await;
    let money = run_money(sender, server, w).await;
    // A command may change anyone's clan (kick, disband, colour): check who is online
    let players = with_eco(server.get_all_players()).await;
    let (lines, teams, recados) = {
        let Some(mut guard) = try_lock() else { return 0 };
        let Some(st) = guard.as_mut() else { return 0 };
        let lines = money.unwrap_or_else(|| run(st, sender, server, admin, w));
        (lines, team_commands(st, &players), std::mem::take(&mut st.recados))
    };
    run_teams(server, teams).await;
    // Holograms (Basics) and Discord (Eventos), with the state free
    for (plugin, recado) in recados {
        let _ = c::ipc(plugin, &recado).await;
    }
    for line in lines {
        c::reply(sender, &line);
    }
    1
}

// ---- MINEVATES PATCH: weekly clan war (docs/guerra-de-clas.md) --------------------------

fn pilas(v: f64) -> String {
    if v.fract().abs() < 1e-9 { format!("{v:.0} pilas") } else { format!("{v:.2} pilas") }
}

/// Discord through the Eventos plugin (its webhook); nothing when it is not there.
/// MINEVATES PATCH: the peaceful clan's hologram, 2 blocks above its home (Basics makes it when
/// someone is near); taken away when the clan is not peaceful, has no home or is gone.
fn holo_pacifico(st: &mut State, tag: &str) {
    let name = format!("pacifico_{}", tag.to_lowercase());
    let clan = st.book.by_tag(tag).filter(|c| c.pacifico);
    let msg = match clan.and_then(|c| c.home.clone()) {
        Some(h) => serde_json::json!({ "kind": "holo", "op": "criar", "player": "", "name": name, "dim": h.world, "x": h.x, "y": h.y + 2.0, "z": h.z,
            "text": format!("&a☮ Territorio pacifico &f[{tag}]|&7Este clan nao compete.|&7Griefing aqui e punido.") }),
        None => serde_json::json!({ "kind": "holo", "op": "apagar", "player": "", "name": name }),
    };
    st.recados.push(("basics", msg));
}

async fn discord(texto: &str) {
    let _ = c::ipc("eventos", &serde_json::json!({ "kind": "discord", "texto": texto })).await;
}

fn erro(e: &Erro, cfg: &Config) -> String {
    let t = match e {
        Erro::Fechada => "&cAs inscricoes desta guerra estao fechadas (fecham sexta as 20h; abrem de novo no sabado)".to_owned(),
        Erro::JaInscrito => "&cSeu clan ja esta inscrito".to_owned(),
        Erro::NaoInscrito => "&cSeu clan nao esta inscrito".to_owned(),
        Erro::SemCaixa(tem) => format!("&cA inscricao custa {} e o caixa tem {}. Deposite com /clan caixa depositar <valor>", pilas(cfg.guerra_taxa), pilas(*tem)),
        Erro::Cargo => "&cSo o lider ou um oficial pode fazer isso (a escala, so o lider)".to_owned(),
        Erro::Escala(n) => format!("&cEscala invalida: {n} (so membros do clan, ate {} nomes)", cfg.guerra_max_lutadores),
        Erro::Pacifico => "&cClan pacifico nao entra na guerra de clans (veja /clan pacifico)".to_owned(),
        Erro::Resultado => format!("&cResultado invalido: use as tags dos clans inscritos, 1o primeiro (a guerra precisa de {} clans inscritos)", cfg.guerra_min_clas),
    };
    format!("{P}{t}")
}

/// `admin`: asked before the lock. Discord messages go to `f`, sent after the lock.
fn guerra(st: &mut State, sender: &CommandSender, server: &Server, admin: bool, f: &mut Feito, w: &[String]) -> Vec<String> {
    let now = c::now_secs();
    let devolvido = st.book.virar_semana(now);
    if !devolvido.is_empty() {
        save(st);
        for (tag, v) in &devolvido {
            c::log_info(&format!("guerra sem resultado: {} devolvidos ao caixa de [{tag}]", pilas(*v)));
        }
    }
    let p = c::sender_player(sender);
    let me = p.as_ref().map(c::game::key).unwrap_or_default();
    let (sexta, aberta) = defs::sexta_alvo(now);
    let quando = format!("sexta {} as {}h", defs::data(sexta), defs::LUTA_HORA);
    match w.first().map(|s| s.to_ascii_lowercase()).as_deref() {
        None | Some("info") => {
            let g = &st.book.guerra;
            let mut out = vec![format!("{P}&6Guerra de clans: &f{quando}")];
            out.push(if g.encerrada {
                "&7Esta guerra ja terminou.".into()
            } else if aberta {
                format!("&7Inscricoes ate sexta as {}h: &f{} &7(caixa do clan). Inscritos: &f{} &7(minimo {})", defs::FECHA_HORA, pilas(st.cfg.guerra_taxa), g.inscritos.len(), st.cfg.guerra_min_clas)
            } else {
                "&7Inscricoes fechadas.".into()
            });
            for i in &g.inscritos {
                out.push(format!("&8- &f[{}] &7escala: {}", i.tag, if i.escala.is_empty() { "a definir".to_owned() } else { i.escala.join(", ") }));
            }
            out.push("&7/guerra inscrever &8| &7/guerra sair &8| &7/guerra escalar <nicks> &8(lider, ate 6)".into());
            // MINEVATES PATCH: the fee comes from the clan's bank, so say how to fill it
            if let Some(cl) = st.book.of(&me) {
                out.push(format!("&7Caixa do [{}]: &f{} &8| &7/clan caixa depositar <valor> &8(qualquer membro) &8| &7/clan caixa sacar <valor> &8(lider)", cl.tag, pilas(cl.caixa)));
            }
            if admin {
                out.push("&7Admin: /guerra resultado <1o> [2o] &8| &7/guerra cancelar &8| &7/guerra comecar &8| &7/guerra parar".into());
            }
            out
        }
        Some("inscrever") => match st.book.inscrever(&me, &st.cfg, now) {
            Ok(tag) => {
                save(st);
                let n = st.book.guerra.inscritos.len();
                let min = st.cfg.guerra_min_clas;
                let falta = if n < min { format!(", faltam {} para a guerra acontecer", min - n) } else { String::new() };
                let texto = format!("[{tag}] se inscreveu na guerra de clans de {quando} ({n} inscritos{falta})");
                for o in server.get_all_players() {
                    c::tell(&o, &format!("{P}&6{texto}"));
                }
                f.discord.push(format!("⚔️ {texto}"));
                Vec::new()
            }
            Err(e) => vec![erro(&e, &st.cfg)],
        },
        Some("sair") => match st.book.sair(&me, now) {
            Ok(tag) => {
                save(st);
                tell_clan(server, &st.book, &tag, &format!("{P}&7A inscricao na guerra foi desfeita e a taxa voltou ao caixa"));
                Vec::new()
            }
            Err(e) => vec![erro(&e, &st.cfg)],
        },
        Some("escalar") => match st.book.escalar(&me, &w[1..], &st.cfg, now) {
            Ok(escala) => {
                save(st);
                let tag = st.book.of(&me).map(|cl| cl.tag.clone()).unwrap_or_default();
                tell_clan(server, &st.book, &tag, &format!("{P}&aEscala da guerra: &f{}", escala.join(", ")));
                Vec::new()
            }
            Err(e) => vec![erro(&e, &st.cfg)],
        },
        Some("resultado") if admin => match st.book.resultado(&w[1..], &st.cfg, now) {
            Ok(pago) => {
                save(st);
                let linhas: Vec<String> = pago.iter().enumerate().map(|(i, (tag, v))| format!("{}o [{tag}] +{} no caixa", i + 1, pilas(*v))).collect();
                for o in server.get_all_players() {
                    c::tell(&o, &format!("{P}&6Resultado da guerra de clans:"));
                    for l in &linhas {
                        c::tell(&o, &format!("&e{l}"));
                    }
                }
                f.discord.push(format!("🏆 Resultado da guerra de clans\n{}", linhas.join("\n")));
                c::log_info(&format!("guerra: {}", linhas.join("; ")));
                Vec::new()
            }
            Err(e) => vec![erro(&e, &st.cfg)],
        },
        Some("cancelar") if admin => {
            let devolvido = st.book.cancelar(now);
            save(st);
            for (tag, v) in &devolvido {
                tell_clan(server, &st.book, tag, &format!("{P}&7A guerra foi cancelada: {} voltaram ao caixa", pilas(*v)));
            }
            vec![format!("{P}&7Guerra cancelada, {} clan(s) reembolsado(s)", devolvido.len())]
        }
        _ => vec!["&7/guerra &8| &7/guerra inscrever &8| &7/guerra sair &8| &7/guerra escalar <nicks>".into()],
    }
}

// ---- MINEVATES PATCH: the fight in the arena, by itself (arena.rs) -------------------------

/// What to do once the lock is gone: console commands, and messages.
#[derive(Default)]
struct Feito {
    cmds: Vec<String>,
    todos: Vec<String>,
    discord: Vec<String>,
    /// Visitors in the arena during a war: sent to spawn unless they are admins (asked here).
    expulsar: Vec<String>,
}

impl Feito {
    async fn fazer(self, server: &Server) {
        for k in &self.expulsar {
            let Some(p) = c::game::online(server, k) else { continue };
            if p.has_permission(format!("{NS}:admin")).await {
                continue;
            }
            c::tell(&p, &format!("{A}&cDurante a guerra a arena e so para quem esta lutando. Assista da arquibancada."));
            server.execute_command(format!("spawn {}", p.get_name()), ServerSender::Console).await;
        }
        for c in self.cmds {
            server.execute_command(c, ServerSender::Console).await;
        }
        if !self.todos.is_empty() {
            for o in server.get_all_players() {
                for t in &self.todos {
                    c::tell(&o, t);
                }
            }
        }
        for d in &self.discord {
            discord(d).await;
        }
    }
}

const A: &str = "&8[&6Guerra&8]&r ";
const EXPULSA_SEG: u64 = 10;

fn arena_tick(st: &mut State, server: &Server) -> Feito {
    let mut f = Feito::default();
    let now = c::now_secs();
    let a = st.cfg.arena.clone();
    // During a war nobody but fighters standing (and admins) stays in the arena, however they got
    // in; outside a war it is open to visit. The /spawn of basics waits `teleport-delay` seconds
    // standing still, so this ran every second (warning plus "wait 3s") and a visitor who moved
    // never left: one warning and one /spawn per EXPULSA_SEG.
    st.expulsos.retain(|_, t| now < *t + EXPULSA_SEG);
    let players = server.get_all_players();
    for p in &players {
        let k = c::game::key(p);
        let lutando = st.luta.as_ref().is_some_and(|l| l.vivos.contains_key(&k));
        let dentro = a.dentro(&p.get_world().get_dimension(), p.get_position());
        if lutando {
            sem_poderes(p, &mut f);
        }
        if lutando && !dentro && st.luta.as_ref().is_some_and(|l| l.fase != Fase::Chamada || now > l.abre.saturating_sub(u64::from(a.chamada_min) * 60) + 20) {
            if let Some(l) = st.luta.as_mut() {
                let nome = l.nomes.get(&k).cloned().unwrap_or_default();
                f.todos.push(format!("{A}&7{nome} saiu da arena e esta fora da guerra"));
                if let Some(tag) = l.caiu(&k) {
                    f.todos.push(format!("{A}&c[{tag}] foi eliminado"));
                }
            }
        } else if dentro && !lutando && st.luta.is_some() && !st.expulsos.contains_key(&k) {
            // An admin is skipped in `fazer` (the permission check is async); one check per EXPULSA_SEG
            f.expulsar.push(k.clone());
            st.expulsos.insert(k, now);
        }
    }
    // Who is called but offline is out
    if let Some(l) = st.luta.as_mut().filter(|l| l.fase != Fase::Chamada) {
        let fora: Vec<String> = l.vivos.keys().filter(|k| !players.iter().any(|p| &c::game::key(p) == *k)).cloned().collect();
        for k in fora {
            if let Some(tag) = l.caiu(&k) {
                f.todos.push(format!("{A}&c[{tag}] foi eliminado"));
            }
        }
    }
    if !a.automatica {
        return f;
    }
    match st.luta.as_ref().map(|l| l.fase) {
        None => {
            let Some(abre) = crate::arena::luta_hoje(now) else { return f };
            let chamada = abre.saturating_sub(u64::from(a.chamada_min) * 60);
            if now < chamada || now >= abre + 600 || st.luta_feita == abre {
                return f;
            }
            st.luta_feita = abre;
            chamar(st, server, &mut f, abre, now);
        }
        Some(Fase::Chamada) => {
            if let Some(l) = st.luta.as_mut()
                && now >= l.abre
            {
                l.fase = Fase::Valendo;
                f.cmds.extend(a.abrir.iter().cloned());
                f.todos.push(format!("{A}&6&lVALENDO! &eAs grades abriram. Ultimo clan de pe vence."));
                f.discord.push("⚔️ A guerra de clans comecou!".into());
            }
        }
        Some(Fase::Valendo) => {
            let Some(l) = st.luta.as_ref() else { return f };
            let Some(ordem) = l.ordem(now) else { return f };
            // Everyone the winning clan brought, standing or not
            let nomes: Vec<String> = st.book.by_tag(&ordem[0]).map(|cl| l.nomes.iter().filter(|(k, _)| cl.members.iter().any(|m| &m.key == *k)).map(|(_, n)| n.clone()).collect()).unwrap_or_default();
            fim(st, &mut f, &ordem, &nomes, now);
        }
        Some(Fase::Saque(ate)) => {
            if now >= ate
                && let Some(l) = st.luta.take()
            {
                for k in l.vivos.keys() {
                    if let Some(n) = l.nomes.get(k) {
                        f.cmds.push(format!("spawn {n}"));
                    }
                }
                f.cmds.extend(a.fechar.iter().cloned());
                f.cmds.push(format!("kill @e[type=!player,x={},y={},z={},dx={},dy={},dz={}]", a.min[0], a.min[1], a.min[2], a.max[0] - a.min[0], a.max[1] - a.min[1], a.max[2] - a.min[2]));
            }
        }
    }
    f
}

/// A fighter fights in Survival with no flight and no god mode (basics /fly, /god, /admin).
fn sem_poderes(p: &Player, f: &mut Feito) {
    if !matches!(p.get_gamemode(), GameMode::Survival) {
        f.cmds.push(format!("gamemode survival {}", p.get_name()));
    }
    let mut ab = p.get_abilities();
    if ab.invulnerable || ab.allow_flying || ab.flying {
        (ab.invulnerable, ab.allow_flying, ab.flying) = (false, false, false);
        p.set_abilities(ab);
        p.set_invulnerable(false);
    }
}

/// Takes the fighters to the niches. `abre`: when the bars open.
fn chamar(st: &mut State, server: &Server, f: &mut Feito, abre: u64, now: u64) {
    st.book.virar_semana(now);
    let g = &st.book.guerra;
    if g.encerrada || g.inscritos.is_empty() {
        return;
    }
    // MINEVATES: without a rival the war is called off now and the fees go back at once,
    // instead of waiting for someone to use /guerra after Friday
    if g.inscritos.len() < st.cfg.guerra_min_clas.max(2) {
        let volta = st.book.cancelar(now);
        save(st);
        for (tag, v) in &volta {
            c::log_info(&format!("guerra sem rival: {} devolvidos ao caixa de [{tag}]", pilas(*v)));
        }
        f.todos.push(format!("{A}&7A guerra de hoje foi cancelada: faltaram clans inscritos. {} taxa(s) devolvida(s) ao caixa", volta.len()));
        return;
    }
    let players = server.get_all_players();
    let mut chamados = Vec::new();
    let mut ausentes = Vec::new();
    for i in &g.inscritos {
        let Some(cl) = st.book.by_tag(&i.tag) else { continue };
        let gente: Vec<(String, String)> = cl
            .members
            .iter()
            .filter(|m| m.pode_lutar(abre) && (i.escala.is_empty() || i.escala.iter().any(|n| n.eq_ignore_ascii_case(&m.name))))
            .filter_map(|m| players.iter().find(|p| c::game::key(p) == m.key).map(|p| (m.key.clone(), p.get_name())))
            .take(st.cfg.guerra_max_lutadores)
            .collect();
        if gente.is_empty() {
            ausentes.push(i.tag.clone());
        } else {
            chamados.push((i.tag.clone(), gente));
        }
    }
    let a = st.cfg.arena.clone();
    match chamados.len() {
        0 => {
            let volta = st.book.cancelar(now);
            save(st);
            f.todos.push(format!("{A}&7Ninguem dos clans inscritos esta online: guerra cancelada, {} taxa(s) devolvida(s)", volta.len()));
            return;
        }
        1 => {
            let ordem = vec![chamados[0].0.clone()];
            f.todos.push(format!("{A}&7So [{}] apareceu: vence por W.O.", ordem[0]));
            let nomes: Vec<String> = chamados[0].1.iter().map(|(_, n)| n.clone()).collect();
            fim(st, f, &ordem, &nomes, now);
            st.luta = None;
            return;
        }
        _ => {}
    }
    let (luta, onde) = Luta::nova(&chamados, a.nichos.len(), defs::local(now).0 / 7, abre, a.limite_min);
    f.cmds.extend(a.fechar.iter().cloned());
    for ((tag, gente), n) in chamados.iter().zip(onde) {
        let Some(at) = a.nichos.get(n) else { continue };
        for (_, nome) in gente {
            f.cmds.push(format!("tp {nome} {} {} {}", at[0], at[1], at[2]));
        }
        f.todos.push(format!("{A}&e[{tag}] &7entra com &f{}", gente.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>().join(", ")));
    }
    for t in &ausentes {
        f.todos.push(format!("{A}&7[{t}] nao tem ninguem online e fica de fora"));
    }
    let min = abre.saturating_sub(now).div_ceil(60);
    f.todos.push(format!("{A}&6Lutadores nos nichos! As grades abrem em {min} min. Comandos travados ate o fim."));
    f.discord.push(format!("⚔️ Guerra de clans: {} clans na arena, comeca em {min} min", chamados.len()));
    st.luta = Some(luta);
}

/// `vencedores`: names of the winning clan's fighters, who get `guerra-premio-itens`.
fn fim(st: &mut State, f: &mut Feito, ordem: &[String], vencedores: &[String], now: u64) {
    match st.book.resultado(ordem, &st.cfg, now) {
        Ok(pago) => {
            save(st);
            let linhas: Vec<String> = pago.iter().enumerate().map(|(i, (tag, v))| format!("{}o [{tag}] +{} no caixa", i + 1, pilas(*v))).collect();
            f.todos.push(format!("{A}&6&lFIM! &e[{}] venceu a guerra de clans!", ordem[0]));
            f.todos.extend(linhas.iter().map(|l| format!("&e{l}")));
            f.discord.push(format!("🏆 [{}] venceu a guerra de clans!\n{}", ordem[0], linhas.join("\n")));
            for n in vencedores {
                for item in &st.cfg.guerra_premio_itens {
                    f.cmds.push(format!("give {n} {item}"));
                }
            }
            f.todos.push(format!("{A}&6★ &e[{}] e o clan campeao ate a proxima guerra", ordem[0]));
            c::log_info(&format!("guerra: {}", linhas.join("; ")));
        }
        Err(_) => f.todos.push(format!("{A}&cA guerra acabou mas o resultado nao fechou: um admin confere com /guerra")),
    }
    let saque = u64::from(st.cfg.arena.saque_seg);
    if let Some(l) = st.luta.as_mut() {
        l.fase = Fase::Saque(now + saque);
        f.todos.push(format!("{A}&7Os vencedores tem {saque} s para pegar o saque."));
    }
}

/// `/guerra comecar` (test or late start) and `/guerra parar`.
fn arena_admin(st: &mut State, server: &Server, verbo: &str) -> Feito {
    let mut f = Feito::default();
    let now = c::now_secs();
    match verbo {
        "comecar" if st.luta.is_none() => {
            chamar(st, server, &mut f, now + 30, now);
            if st.luta.is_none() && f.todos.is_empty() {
                f.todos.push(format!("{A}&cNao deu: a guerra precisa de {} clans inscritos e nao encerrada", st.cfg.guerra_min_clas));
            }
        }
        "parar" => {
            if let Some(l) = st.luta.take() {
                for n in l.vivos.keys().filter_map(|k| l.nomes.get(k)) {
                    f.cmds.push(format!("spawn {n}"));
                }
                f.cmds.extend(st.cfg.arena.fechar.iter().cloned());
                f.todos.push(format!("{A}&7A luta foi interrompida por um admin."));
            }
        }
        _ => f.todos.push(format!("{A}&cJa tem uma luta rodando")),
    }
    f
}

struct OnArenaDeath;
impl EventHandler<PlayerDeathEvent> for OnArenaDeath {
    async fn handle(&self, server: Server, ev: EventRef<'_, PlayerDeathEvent>) {
        let Ok(e) = ev.get() else { return };
        let mut f = Feito::default();
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut())
            && let Some(l) = st.luta.as_mut()
        {
            let k = c::game::key(&e.player);
            if l.vivos.contains_key(&k) {
                f.todos.push(format!("{A}&7{} caiu", e.player.get_name()));
                if let Some(tag) = l.caiu(&k) {
                    f.todos.push(format!("{A}&c[{tag}] foi eliminado"));
                }
            }
        }
        f.fazer(&server).await;
    }
}

struct OnArenaCommand;
impl EventHandler<PlayerCommandPreprocessEvent> for OnArenaCommand {
    async fn handle(&self, _server: Server, ev: EventRef<'_, PlayerCommandPreprocessEvent>) {
        let Ok(e) = ev.get() else { return };
        // A player at the login prompt types a password: never touch that line
        if e.cancelled || c::awaiting_login(&e.player) {
            return;
        }
        let mut e = e;
        // `/clan c` is clan chat, a channel of Basics: the line is turned into `/cc`
        let trocou = defs::como_cc(&e.command).map(|cc| e.command = cc).is_some();
        let k = c::game::key(&e.player);
        let fora = with(|st| st.luta.as_ref().is_some_and(|l| l.vivos.contains_key(&k)) && !st.cfg.arena.livre(&e.command)).unwrap_or(false);
        let aviso = if fora {
            Some("&cNa guerra so vale o chat (/g, /p, /cc, /msg) e /guerra. Saiu da arena, esta fora.")
        } else if with(|st| st.luta.is_some()).unwrap_or(false)
            && e.command.trim_start_matches('/').split_whitespace().map(str::to_ascii_lowercase).collect::<Vec<_>>() == ["warp", "arena"]
            && !e.player.has_permission(format!("{NS}:admin")).await
        {
            Some("&cGuerra em andamento: assista com &b/warp arquibancada")
        } else {
            None
        };
        if let Some(aviso) = aviso {
            e.cancelled = true;
            c::tell(&e.player, &format!("{A}{aviso}"));
        }
        if trocou || aviso.is_some() {
            let _ = ev.set(e);
        }
    }
}

struct GuerraCmd;
impl CommandHandler for GuerraCmd {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let w = c::words(&args, "args");
        let admin = c::has_perm(&sender, &format!("{NS}:admin")).await;
        if let Some(v) = w.first().map(|s| s.to_ascii_lowercase()).filter(|v| admin && (v == "comecar" || v == "parar")) {
            let feito = {
                let Some(mut guard) = try_lock() else { return Ok(0) };
                let Some(st) = guard.as_mut() else { return Ok(0) };
                arena_admin(st, &server, &v)
            };
            if feito.todos.is_empty() {
                c::reply(&sender, &format!("{A}&7Nada a fazer"));
            }
            feito.fazer(&server).await;
            return Ok(1);
        }
        let mut feito = Feito::default();
        let lines = {
            let Some(mut guard) = try_lock() else { return Ok(0) };
            let Some(st) = guard.as_mut() else { return Ok(0) };
            guerra(st, &sender, &server, admin, &mut feito, &w)
        };
        for line in lines {
            c::reply(&sender, &line);
        }
        feito.fazer(&server).await;
        Ok(1)
    }
}

struct Cmd;
impl CommandHandler for Cmd {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        Ok(answer(&sender, &server, &c::words(&args, "args")).await)
    }
}

struct PvpCmd;
impl CommandHandler for PvpCmd {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let mut w = vec!["meupvp".to_owned()];
        w.extend(c::words(&args, "args"));
        Ok(answer(&sender, &server, &w).await)
    }
}

struct Clans;

impl Plugin for Clans {
    fn new() -> Self {
        Clans
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: NS.into(),
            version: VERSION.into(),
            authors: vec!["MCSV".into()],
            description: "Clans with tags, ranks, a home and their own chat".into(),
            dependencies: vec![],
            permissions: vec![FS_READ_DATA.into(), FS_WRITE_DATA.into()],
        }
    }

    async fn on_load(&self, context: Context) -> Result<(), String> {
        c::init_data_dir(context.get_data_folder());
        let _ = context.register_permission(&Permission { node: format!("{NS}:use"), description: "Make and join clans".into(), default: PermissionDefault::Allow, children: vec![] });
        let _ = context.register_permission(&Permission { node: format!("{NS}:admin"), description: "Delete clans".into(), default: PermissionDefault::Op(PermissionLevel::Two), children: vec![] });
        let cfg = c::load_config::<Config>("config.toml").cleaned();
        let book: Book = c::load_json(FILE).unwrap_or_default();
        c::log_info(&format!("{} clan(s)", book.clans.len()));
        *STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(State { cfg, book, invites: HashMap::new(), trips: Vec::new(), tick: 0, combat: HashMap::new(), teams: HashMap::new(), team_of: HashMap::new(), luta: None, luta_feita: 0, tiros: HashMap::new(), expulsos: HashMap::new(), recados: Vec::new() });
        let cmd = Command::new(&["clan".to_owned(), NS.to_owned()], "Clans").execute(Cmd).then(CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(Cmd));
        context.register_command(cmd, format!("{NS}:use")).await;
        let guerra = Command::new(&["guerra".to_owned()], "Guerra de clans").execute(GuerraCmd).then(CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(GuerraCmd));
        context.register_command(guerra, format!("{NS}:use")).await;
        let pvp = Command::new(&["pvp".to_owned()], "Liga ou desliga o seu PvP").execute(PvpCmd).then(CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(PvpCmd));
        context.register_command(pvp, format!("{NS}:use")).await;
        context.register_event_handler(OnHit, EventPriority::Normal, true);
        context.register_event_handler(OnLaunch, EventPriority::Normal, false);
        // Not blocking: these two only read, and a blocking handler that runs late cancels the event
        context.register_event_handler(OnJoin, EventPriority::Normal, false);
        context.register_event_handler(OnArenaDeath, EventPriority::Normal, false);
        context.register_event_handler(OnArenaCommand, EventPriority::High, true);
        schedule_repeating_task(1, 1, on_tick);
        // MINEVATES PATCH: after a hotreload, who is already online gets the tag at once
        schedule_delayed_task(20, |server: Server| async move {
            let players = with_eco(server.get_all_players()).await;
            let teams = with(|st| team_commands(st, &players)).unwrap_or_default();
            run_teams(&server, teams).await;
        });
        c::mark_running(VERSION);
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<(), String> {
        c::mark_stopped();
        if let Ok(guard) = STATE.lock()
            && let Some(st) = guard.as_ref()
        {
            save(st);
        }
        Ok(())
    }

    /// `%clans_tag%`, `%clans_name%`, `%clans_rank%` for the Placeholders plugin; `{"kind":
    /// "clan","player":<uuid hex>}` says a player's clan. MINEVATES PATCH: `{"kind":"chat","player",
    /// "name","message"}` answers a line of clan chat ready to send and the members' keys.
    async fn handle_ipc_message(&self, _sender: String, message: Vec<u8>) -> Result<Vec<u8>, String> {
        let v: serde_json::Value = serde_json::from_slice(&message).map_err(|e| e.to_string())?;
        let guard = try_lock().ok_or("busy")?;
        let st = guard.as_ref().ok_or("not loaded")?;
        let text = |k: &str| v.get(k).and_then(serde_json::Value::as_str).unwrap_or_default().replace('-', "").to_ascii_lowercase();
        let answer = match v.get("kind").and_then(serde_json::Value::as_str).unwrap_or_default() {
            "placeholder" => {
                let key = text("uuid");
                let clan = st.book.of(&key);
                let value = match v.get("params").and_then(serde_json::Value::as_str).unwrap_or_default() {
                    "tag" => Some(clan.map(|c| c.tag.clone()).unwrap_or_default()),
                    "name" => Some(clan.map(|c| c.name.clone()).unwrap_or_default()),
                    "rank" => Some(clan.and_then(|c| c.rank_of(&key)).map(|r| r.label(st.cfg.thai()).to_owned()).unwrap_or_default()),
                    "members" => Some(clan.map_or(0, |c| c.members.len()).to_string()),
                    _ => None,
                };
                serde_json::json!({ "value": value })
            }
            "clan" => {
                let clan = st.book.of(&text("player"));
                // MINEVATES PATCH: the last war's winner shows a gold star after the tag
                let tag = clan.map(|c| if st.book.campeao.as_ref() == Some(&c.tag) { format!("{}&6★", c.tag) } else { c.tag.clone() });
                serde_json::json!({ "ok": true, "tag": tag, "name": clan.map(|c| c.name.clone()), "color": clan.and_then(|c| c.color.clone()) })
            }
            // MINEVATES PATCH: peaceful clans and their members, for the claims plugin
            "pacificos" => {
                let list: Vec<serde_json::Value> = st.book.clans.iter().filter(|c| c.pacifico).map(|c| serde_json::json!({ "tag": c.tag, "membros": c.members.iter().map(|m| m.key.clone()).collect::<Vec<_>>() })).collect();
                serde_json::json!({ "ok": true, "clans": list })
            }
            "chat" => match st.book.of(&text("player")) {
                Some(clan) => {
                    let raw = |k: &str| v.get(k).and_then(serde_json::Value::as_str).unwrap_or_default();
                    let members: Vec<&str> = clan.members.iter().map(|m| m.key.as_str()).collect();
                    serde_json::json!({ "ok": true, "tag": clan.tag, "line": defs::chat_line(&st.cfg, &clan.tag, raw("name"), raw("message")), "members": members })
                }
                None => serde_json::json!({ "ok": false }),
            },
            other => return Err(format!("unknown kind {other}")),
        };
        serde_json::to_vec(&answer).map_err(|e| e.to_string())
    }
}

register_plugin!(Clans);
