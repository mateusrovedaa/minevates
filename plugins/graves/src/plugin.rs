//! Pumpkin WASM glue for Graves: taking the items at a death, drawing graves, giving items back.
//!
//! At a death (unless the world keeps inventories) the player's items are written to
//! `graves.json` first and taken out of the inventory only once that write worked, so a failed
//! write leaves everything to the game as before. An item too big to keep stays to the game.
//! Items of the Cosmetics plugin (worn hats) are left alone. Pumpkin 0.2.2 drops only the 36
//! inventory slots at a death and keeps armor on the player; with `take-armor` the grave takes
//! armor and the off hand too, as the game itself does.
use std::collections::HashMap;
use std::sync::Mutex;

use mcsv_common as c;
use pumpkin_plugin_api::command::{ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::events::{EntityDamageEvent, EventHandler, EventPriority, FromIntoEvent, InventoryCloseEvent, PlayerDeathEvent, PlayerInteractEntityEvent};
use pumpkin_plugin_api::gui::Gui;
use pumpkin_plugin_api::inventory::Inventory;
use pumpkin_plugin_api::screens_wit::Screen;
use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
use pumpkin_plugin_api::permissions::{FS_READ_DATA, FS_WRITE_DATA};
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::scheduler::SchedulerExt;
use pumpkin_plugin_api::wit::pumpkin::plugin::event::EntityInteractionAction;
use pumpkin_plugin_api::wit::pumpkin::plugin::world::Entity;
use pumpkin_plugin_api::{BillboardMode, Context, EntityDisplayExt, EntityType, GameRule, GameRuleValue, ItemDisplayMode, ItemStack, Plugin, PluginMetadata, Server, register_plugin};

// MINEVATES PATCH: `guia.rs` is ours
use crate::guia::{self, Guia};
use crate::defs::{self, CHEST, Config, FEET, Grave, HEAD, Kept, LEGS, MAX_ITEM, NS, OFF_HAND, Yard};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const P: &str = "&8[&7Graves&8]&r ";
const FILE: &str = "graves.json";
const SHOW: f64 = 48.0;
/// MINEVATES PATCH: ticks between the click and the opening (1 s at 20 TPS).
const OPEN_DELAY: u64 = 20;

struct Shown {
    entities: Vec<Entity>,
    hit: i32,
}

// MINEVATES PATCH: `pub(crate)` for `guia.rs`
pub(crate) struct State {
    pub(crate) cfg: Config,
    pub(crate) yard: Yard,
    shown: HashMap<u64, Shown>,
    boxes: HashMap<i32, u64>,
    /// MINEVATES PATCH: (player, grave, tick clicked). Opened a few ticks later, see `OPEN_DELAY`.
    opens: Vec<(String, u64, u64)>,
    pub(crate) tick: u64,
    /// MINEVATES PATCH: a grave open in a window, by the player looking (key). One window per grave.
    janelas: HashMap<String, Janela>,
    /// MINEVATES PATCH: who is being led to a grave now (`guia.rs`), by player (key).
    pub(crate) guias: HashMap<String, Guia>,
    /// MINEVATES PATCH: what each block state is to the beam. The answer never changes.
    pub(crate) blocos: HashMap<u16, defs::Bloco>,
}

/// MINEVATES PATCH: someone else's grave shown as a chest: items are taken one by one, the rest
/// stays. `visto` is what the window held at the last look, to write the grave only on a change.
struct Janela {
    grave: u64,
    inv: Inventory,
    visto: Vec<Option<(String, u8)>>,
    /// The inventory slot of the item each window slot showed at the opening.
    slots: Vec<u8>,
}

/// MINEVATES PATCH: 45 slots: the 36 of the inventory, armor and the off hand fit.
const JANELA: u32 = 45;
/// MINEVATES PATCH: farther than this from the grave, its window closes.
const JANELA_LONGE: f64 = 6.0;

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

fn save(st: &State) -> bool {
    c::save_json(FILE, &st.yard)
}

// ---- a death -------------------------------------------------------------------------

/// What a slot holds now, and how to empty it.
fn read_slot(p: &Player, slot: u8) -> Option<ItemStack> {
    let inv = p.get_inventory();
    let stack = match slot {
        HEAD => inv.get_helmet(),
        CHEST => inv.get_chestplate(),
        LEGS => inv.get_leggings(),
        FEET => inv.get_boots(),
        OFF_HAND => inv.get_off_hand(),
        s => p.get_inventory_item(s),
    };
    stack.filter(|s| !c::game::is_empty_stack(s))
}

fn write_slot(p: &Player, slot: u8, stack: Option<ItemStack>) {
    let inv = p.get_inventory();
    match slot {
        HEAD => inv.set_helmet(stack),
        CHEST => inv.set_chestplate(stack),
        LEGS => inv.set_leggings(stack),
        FEET => inv.set_boots(stack),
        OFF_HAND => inv.set_off_hand(stack),
        s => p.set_inventory_item(s, stack),
    }
}

fn died(st: &mut State, p: &Player) {
    let th = st.cfg.thai();
    let world = p.get_world();
    if matches!(world.get_game_rule(GameRule::KeepInventory), GameRuleValue::Bool(true)) {
        return;
    }
    // MINEVATES PATCH: no grave in the arena; the game drops the items
    let pos = p.get_position();
    let dim = world.get_dimension();
    if st.cfg.sem_tumulo.iter().any(|a| a.contem(&dim, pos.0, pos.2)) {
        return;
    }
    let mut slots: Vec<u8> = (0u8..36).collect();
    if st.cfg.take_armor {
        slots.extend([HEAD, CHEST, LEGS, FEET, OFF_HAND]);
    }
    let mut items = Vec::new();
    for slot in slots {
        let Some(stack) = read_slot(p, slot) else { continue };
        // A worn cosmetic comes back by itself
        if stack.has_custom_data("cosmetics", "id") {
            continue;
        }
        let Some(text) = c::item_text(&stack, MAX_ITEM).filter(|t| !t.ends_with("|!")) else { continue };
        items.push(Kept { slot, item: text, count: stack.get_count() });
    }
    if items.is_empty() {
        return;
    }
    st.yard.next_id += 1;
    let grave = Grave { id: st.yard.next_id, owner: c::game::key(p), owner_name: p.get_name(), world: world.get_dimension(), x: pos.0, y: defs::grave_y(pos.1, world.get_min_y()), z: pos.2, made: c::now_secs(), items, sem_guia: false };
    st.yard.graves.push(grave.clone());
    if !save(st) {
        // Nothing is taken when it could not be written down: the game drops what it drops
        st.yard.graves.pop();
        c::log_info(&format!("could not write {FILE}: {}'s items were left to the game", p.get_name()));
        return;
    }
    for k in &grave.items {
        write_slot(p, k.slot, None);
    }
    c::tell(p, &msg(th, &format!("&fของของคุณอยู่ในหลุมศพที่ &e{:.0} {:.0} {:.0}", grave.x, grave.y, grave.z), &format!("&fSeus itens estao em um tumulo em &e{:.0} {:.0} {:.0}&f. Clique com o botao direito no cranio ou, perto dele, use &e/tumulo abrir", grave.x, grave.y, grave.z)));
    if let Some(left) = grave.left(&st.cfg, grave.made) {
        c::tell(p, &msg(th, &format!("&7หลุมศพอยู่ได้อีก {}", defs::span(th, left)), &format!("&7O tumulo dura mais {}", defs::span(th, left))));
    }
}

// ---- drawing --------------------------------------------------------------------------

fn label(cfg: &Config, g: &Grave, now: u64) -> String {
    let th = cfg.thai();
    let mut text = format!("&c{} {}", if th { "หลุมศพของ" } else { "Tumulo de" }, g.owner_name);
    if let Some(left) = g.left(cfg, now) {
        text.push_str(&format!("\n&7{} {}", if th { "เหลือ" } else { "Desaparece em" }, defs::span(th, left)));
    }
    text
}

fn show(st: &mut State, server: &Server, g: &Grave) {
    let Some(world) = c::game::world_named(server, &g.world) else { return };
    let at = (g.x, g.y, g.z);
    let stone = world.spawn_entity(EntityType::ItemDisplay, at);
    c::game::sweep_near(&stone, NS, 0.5);
    c::game::mark(&stone, NS);
    if let Some(item) = stone.as_item_display() {
        item.set_item(Some(ItemStack::new("minecraft:skeleton_skull", 1)));
        item.set_item_display_mode(ItemDisplayMode::Ground);
    }
    let text = world.spawn_entity(EntityType::TextDisplay, (at.0, at.1 + 0.9, at.2));
    c::game::mark(&text, NS);
    if let Some(t) = text.as_text_display() {
        t.set_text(c::color(&label(&st.cfg, g, c::now_secs())));
        t.get_display().set_billboard(BillboardMode::Center);
    }
    let hit = world.spawn_entity(EntityType::Interaction, (at.0, at.1, at.2));
    c::game::mark(&hit, NS);
    if let Some(b) = hit.as_interaction() {
        b.set_width(0.8);
        b.set_height(0.8);
        b.set_response(true);
    }
    let id = hit.get_id() as i32;
    st.boxes.insert(id, g.id);
    st.shown.insert(g.id, Shown { entities: vec![stone, text, hit], hit: id });
}

fn hide(st: &mut State, id: u64) {
    if let Some(s) = st.shown.remove(&id) {
        st.boxes.remove(&s.hit);
        for e in s.entities {
            e.remove();
        }
    }
}

fn look_around(st: &mut State, server: &Server) {
    let players: Vec<(String, (f64, f64, f64))> = server.get_all_players().iter().map(|p| (p.get_world().get_dimension(), p.get_position())).collect();
    let now = c::now_secs();
    for g in st.yard.graves.clone() {
        let shown = st.shown.contains_key(&g.id);
        let reach = if shown { SHOW + 8.0 } else { SHOW };
        let near = players.iter().any(|(w, p)| *w == g.world && c::game::dist2(*p, (g.x, g.y, g.z)) <= reach * reach);
        match (near, shown) {
            (true, false) => show(st, server, &g),
            (false, true) => hide(st, g.id),
            (true, true) => {
                // The time left on the label
                if let Some(t) = st.shown.get(&g.id).and_then(|s| s.entities.get(1)).and_then(EntityDisplayExt::as_text_display) {
                    t.set_text(c::color(&label(&st.cfg, &g, now)));
                }
            }
            _ => {}
        }
    }
}

/// A player opens a grave: items go back where they were, what finds no room stays.
fn open(st: &mut State, p: &Player, id: u64) {
    // MINEVATES PATCH: died between the click and the opening: the respawn empties the inventory, so the items stay here
    if p.get_health() <= 0.0 {
        return;
    }
    let th = st.cfg.thai();
    let now = c::now_secs();
    let admin = p.has_permission(&format!("{NS}:admin"));
    let Some(at) = st.yard.graves.iter().position(|g| g.id == id) else { return };
    let g = st.yard.graves[at].clone();
    if !g.may_open(&st.cfg, &c::game::key(p), admin, now) {
        // MINEVATES PATCH: the arrow does not cover this warning
        guia::esperar(st, p);
        let wait = (g.made + u64::from(st.cfg.public_minutes) * 60).saturating_sub(now);
        c::action_bar(p, &msg(th, &format!("&cหลุมศพของ {}{}", g.owner_name, if st.cfg.public_minutes > 0 { format!(" &7(เปิดได้ทุกคนในอีก {})", defs::span(th, wait)) } else { String::new() }), &format!("&cEste e o tumulo de {}{}", g.owner_name, if st.cfg.public_minutes > 0 { format!(" &7(qualquer um pode abrir em {})", defs::span(th, wait)) } else { String::new() })));
        return;
    }
    // MINEVATES PATCH: one window at a time on a grave, or an item could be taken twice
    if st.janelas.iter().any(|(k, j)| j.grave == id && *k != c::game::key(p)) {
        guia::esperar(st, p);
        c::action_bar(p, &msg(th, "&cมีคนกำลังเปิดหลุมศพนี้อยู่", "&cAlguem esta mexendo neste tumulo agora, espere"));
        return;
    }
    // MINEVATES PATCH: someone else's grave opens as a chest; only the owner gets it all back in place
    if g.owner != c::game::key(p) {
        abrir_janela(st, p, &g);
        return;
    }
    let free = |slot: u8| read_slot(p, slot).is_none();
    let plan = defs::placement(&g.items, &free);
    let mut moved = Vec::new();
    for (i, slot) in plan {
        let k = &g.items[i];
        if let Some(stack) = c::make_stack(&c::items::decode(&k.item), k.count) {
            write_slot(p, slot, Some(stack));
            moved.push(i);
        }
    }
    let left: Vec<Kept> = g.items.iter().enumerate().filter(|(i, _)| !moved.contains(i)).map(|(_, k)| k.clone()).collect();
    if left.is_empty() {
        st.yard.graves.remove(at);
        hide(st, id);
        c::tell(p, &msg(th, &format!("&aได้ของคืนครบ {} ชิ้น", moved.len()), &format!("&aTodos os {} item(ns) voltaram", moved.len())));
    } else {
        st.yard.graves[at].items = left.clone();
        // MINEVATES PATCH: found: what did not fit is no reason to keep pointing here
        st.yard.graves[at].sem_guia = true;
        c::tell(p, &msg(th, &format!("&6ได้คืน {} ชิ้น เหลือในหลุมศพ {} ชิ้น (กระเป๋าเต็ม)", moved.len(), left.len()), &format!("&6{} item(ns) de volta, {} ainda no tumulo (inventario cheio)", moved.len(), left.len())));
    }
    save(st);
}

// ---- MINEVATES PATCH: someone else's grave in a chest window ---------------------------

fn abrir_janela(st: &mut State, p: &Player, g: &Grave) {
    let k = c::game::key(p);
    fechar(st, &k);
    let gui = Gui::new(Screen::Generic9x5, c::color(&format!("&8Tumulo de {}", g.owner_name)));
    gui.set_allow_grab_items(true);
    gui.set_allow_put_items(false);
    let inv = gui.get_inventory();
    let mut visto = Vec::with_capacity(JANELA as usize);
    for i in 0..JANELA {
        let item = g.items.get(i as usize).and_then(|k| c::make_stack(&c::items::decode(&k.item), k.count));
        visto.push(g.items.get(i as usize).filter(|_| item.is_some()).map(|k| (k.item.clone(), k.count)));
        inv.set_item(i, item);
    }
    // A grave with more than fits (it never has): the rest stays out of the window and in the grave
    let slots = g.items.iter().take(JANELA as usize).map(|k| k.slot).collect();
    st.janelas.insert(k, Janela { grave: g.id, inv, visto, slots });
    p.open_gui(gui);
}

/// What the window holds now, slot by slot.
fn ler(inv: &Inventory) -> Vec<Option<(String, u8)>> {
    (0..JANELA).map(|i| inv.get_item(i).filter(|s| !c::game::is_empty_stack(s)).and_then(|s| c::item_text(&s, MAX_ITEM).map(|t| (t, s.get_count())))).collect()
}

/// Bring the grave in line with its window. False when the grave is gone or empty now.
fn sincronizar(st: &mut State, k: &str) -> bool {
    let Some(j) = st.janelas.get_mut(k) else { return false };
    let agora = ler(&j.inv);
    let Some(at) = st.yard.graves.iter().position(|g| g.id == j.grave) else { return false };
    if agora == j.visto {
        return true;
    }
    let g = &mut st.yard.graves[at];
    // ponytail: a grave holds at most 41 items (36 + armor + off hand), all in the 45-slot window;
    // more would need pages
    g.items = defs::depois_da_janela(&j.slots, &agora);
    j.visto = agora;
    let vazio = g.items.is_empty();
    let id = g.id;
    if vazio {
        st.yard.graves.remove(at);
        hide(st, id);
    }
    save(st);
    !vazio
}

/// End a window: last changes reach the grave and nothing is left in it to take.
fn fechar(st: &mut State, k: &str) {
    sincronizar(st, k);
    if let Some(j) = st.janelas.remove(k) {
        j.inv.clear();
    }
}

/// Every few ticks: windows follow their graves; one whose player left, walked away or whose
/// grave is gone or empty is closed.
fn olhar_janelas(st: &mut State, server: &Server) {
    let ks: Vec<String> = st.janelas.keys().cloned().collect();
    for k in ks {
        let vivo = sincronizar(st, &k);
        let p = c::game::online(server, &k);
        let perto = p.as_ref().is_some_and(|p| {
            let grave = st.janelas.get(&k).and_then(|j| st.yard.graves.iter().find(|g| g.id == j.grave));
            grave.is_some_and(|g| p.get_world().get_dimension() == g.world && c::game::dist2(p.get_position(), (g.x, g.y, g.z)) <= JANELA_LONGE * JANELA_LONGE)
        });
        if vivo && perto {
            continue;
        }
        fechar(st, &k);
        if let Some(p) = p
            && let Some(java) = p.as_java()
        {
            use pumpkin_plugin_api::java_packets::{CCloseContainer, ClientboundPacket};
            java.send_packet(&ClientboundPacket::CCloseContainer(CCloseContainer { sync_id: 0 }));
        }
    }
}

fn on_tick(server: Server) {
    let Some(mut guard) = try_lock() else { return };
    let Some(st) = guard.as_mut() else { return };
    st.tick += 1;
    if st.tick == 40 {
        c::game::sweep(&server, NS);
    }
    // MINEVATES PATCH: opening removes the grave's entities. Done at once, another plugin could
    // still be handling the same click, and Pumpkin 0.2.2 panics ("entity not found",
    // pumpkin-wasm-host-v0_1 events/player.rs) when it looks the entity up after that plugin.
    let now_tick = st.tick;
    let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut st.opens).into_iter().partition(|(_, _, at)| now_tick >= at + OPEN_DELAY);
    st.opens = wait;
    for (player, id, _) in due {
        if let Some(p) = c::game::online(&server, &player) {
            open(st, &p, id);
        }
    }
    if st.tick % 5 == 0 && !st.janelas.is_empty() {
        olhar_janelas(st, &server);
    }
    if st.tick >= 40 && st.tick % 20 == 0 {
        let now = c::now_secs();
        let gone: Vec<u64> = st.yard.graves.iter().filter(|g| g.expired(&st.cfg, now)).map(|g| g.id).collect();
        if !gone.is_empty() {
            // A window on a grave that runs out closes first (olhar_janelas sees it gone)
            for id in &gone {
                hide(st, *id);
                if let Some(g) = st.yard.graves.iter().find(|g| g.id == *id) {
                    c::log_info(&format!("grave {} of {} ran out with {} item(s)", g.id, g.owner_name, g.items.len()));
                    // MINEVATES PATCH: or the arrow would go away with no reason
                    if let Some(p) = c::game::online(&server, &g.owner) {
                        c::tell(&p, &msg(st.cfg.thai(), "&cหลุมศพของคุณหมดเวลาแล้ว ของข้างในหายไป", "&cO tempo do seu tumulo acabou e os itens dele se foram"));
                    }
                }
            }
            st.yard.graves.retain(|g| !gone.contains(&g.id));
            save(st);
        }
        look_around(st, &server);
    }
    // MINEVATES PATCH: after the graves that ran out are gone, or their owner would still be told to go there
    if st.tick >= 40 && st.tick % guia::PASSO == 0 {
        guia::on_tick(st, &server);
    }
    if st.tick >= 40 && st.tick % 200 == 0 {
        sweep_orphans(st, &server);
    }
}

/// MINEVATES PATCH: grave entities nothing tracks any more, around players. The start-up sweep
/// only reaches loaded chunks and `sweep_near` only the skull's spot, so a label (0.9 above it)
/// left by an earlier run, or a part whose chunk was unloaded when it was hidden, stayed forever.
fn sweep_orphans(st: &State, server: &Server) {
    let tracked: std::collections::HashSet<i64> = st.shown.values().flat_map(|s| s.entities.iter().map(|e| i64::from(e.get_id()))).collect();
    for p in server.get_all_players() {
        for e in p.as_entity().get_nearby_entities(SHOW, SHOW, SHOW) {
            if e.get_custom_data(NS, "part").is_some() && !tracked.contains(&i64::from(e.get_id())) {
                e.remove();
            }
        }
    }
}

// ---- events --------------------------------------------------------------------------

type Data<E> = <E as FromIntoEvent>::Data;

struct OnDeath;
impl EventHandler<PlayerDeathEvent> for OnDeath {
    fn handle(&self, _server: Server, e: Data<PlayerDeathEvent>) -> Data<PlayerDeathEvent> {
        if e.cancelled {
            return e;
        }
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            died(st, &e.player);
        }
        e
    }
}

struct OnClick;
impl EventHandler<PlayerInteractEntityEvent> for OnClick {
    fn handle(&self, _server: Server, mut e: Data<PlayerInteractEntityEvent>) -> Data<PlayerInteractEntityEvent> {
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut())
            && let Some(id) = st.boxes.get(&e.entity_id).copied()
        {
            e.cancelled = true;
            if !matches!(e.action, EntityInteractionAction::Attack) && !st.opens.iter().any(|(_, g, _)| *g == id) {
                st.opens.push((c::game::key(&e.player), id, st.tick));
            }
        }
        e
    }
}

/// MINEVATES PATCH: the window closed: the grave keeps what was not taken.
struct OnClose;
impl EventHandler<InventoryCloseEvent> for OnClose {
    fn handle(&self, _server: Server, e: Data<InventoryCloseEvent>) -> Data<InventoryCloseEvent> {
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            let k = c::game::key(&e.player);
            if st.janelas.contains_key(&k) {
                fechar(st, &k);
            }
        }
        e
    }
}

/// Grave entities are not hurt (an interaction box can be "hit").
struct OnHurt;
impl EventHandler<EntityDamageEvent> for OnHurt {
    fn handle(&self, _server: Server, mut e: Data<EntityDamageEvent>) -> Data<EntityDamageEvent> {
        if let Some(st) = try_lock().as_ref().and_then(|g| g.as_ref())
            && st.boxes.contains_key(&e.entity_id)
        {
            e.cancelled = true;
        }
        e
    }
}

// ---- commands ----------------------------------------------------------------------

fn run(st: &mut State, sender: &CommandSender, server: &Server, w: &[String]) -> Vec<String> {
    let th = st.cfg.thai();
    let me = c::sender_player(sender);
    let admin = c::has_perm(sender, &format!("{NS}:admin"));
    let now = c::now_secs();
    let line = |g: &Grave| format!("&e#{} &7{} &f{:.0} {:.0} {:.0} &7{} &8| &7{} {}{}", g.id, g.owner_name, g.x, g.y, g.z, g.world.trim_start_matches("minecraft:"), g.items.len(), if th { "ชิ้น" } else { "item(ns)" }, g.left(&st.cfg, now).map(|l| format!(" &8| &7{}", defs::span(th, l))).unwrap_or_default());
    match w.first().map(|s| s.to_ascii_lowercase()).as_deref() {
        None | Some("list") if !(admin && w.get(1).is_some_and(|a| a == "all")) => {
            let Some(p) = me else { return vec![msg(th, "&f/graves list all", "&f/graves list all")] };
            let k = c::game::key(&p);
            let mut mine: Vec<String> = st.yard.graves.iter().filter(|g| g.owner == k).map(line).collect();
            if mine.is_empty() { vec![msg(th, "&7คุณไม่มีหลุมศพ", "&7Voce nao tem tumulos")] } else {
                // MINEVATES PATCH: what to do with them
                if !th {
                    mine.push("&7Perto dele: &f/tumulo abrir &8| &7Tirar a seta: &f/tumulo esconder".to_owned());
                }
                mine
            }
        }
        Some("list") => {
            let mut out = vec![msg(th, &format!("&fหลุมศพ {} หลุม", st.yard.graves.len()), &format!("&f{} tumulo(s)", st.yard.graves.len()))];
            out.extend(st.yard.graves.iter().take(40).map(line));
            out
        }
        // MINEVATES PATCH: open the closest grave without clicking it (on a chest, Bedrock)
        Some("abrir" | "open") => {
            let Some(p) = me else { return vec![msg(th, "&cใช้ได้ในเกมเท่านั้น", "&cSo dentro do jogo")] };
            let k = c::game::key(&p);
            let found = defs::nearest_openable(&st.yard.graves, &st.cfg, &k, admin, &p.get_world().get_dimension(), p.get_position(), now, 4.0);
            match found {
                Some(id) => {
                    open(st, &p, id);
                    Vec::new()
                }
                None => vec![msg(th, "&cไม่มีหลุมศพที่เปิดได้ในระยะ 4 บล็อก", "&cNenhum tumulo que voce possa abrir a ate 4 blocos")],
            }
        }
        // MINEVATES PATCH: the [Esconder] button of the guide
        Some("esconder" | "hide") => {
            let Some(p) = me else { return vec![msg(th, "&cใช้ได้ในเกมเท่านั้น", "&cSo dentro do jogo")] };
            let k = c::game::key(&p);
            let mut mudou = false;
            for g in st.yard.graves.iter_mut().filter(|g| g.owner == k && !g.sem_guia) {
                g.sem_guia = true;
                mudou = true;
            }
            if !mudou {
                return vec![msg(th, "&7ไม่มีลูกศรให้ซ่อน", "&7Nenhuma seta para esconder")];
            }
            if !save(st) {
                return vec![msg(th, "&6ซ่อนลูกศรแล้ว แต่บันทึกไม่ได้", "&6Seta escondida, mas nao consegui salvar: ela pode voltar se o servidor reiniciar")];
            }
            vec![msg(th, "&7ซ่อนลูกศรแล้ว ดูพิกัดได้ที่ &f/graves", "&7Seta escondida ate a proxima morte. As coordenadas continuam em &f/tumulo")]
        }
        Some("tp") if admin => {
            let Some(p) = me else { return vec![msg(th, "&cใช้ได้ในเกมเท่านั้น", "&cSo dentro do jogo")] };
            let Some(g) = w.get(1).and_then(|n| n.trim_start_matches('#').parse::<u64>().ok()).and_then(|id| st.yard.graves.iter().find(|g| g.id == id)) else { return vec![msg(th, "&cไม่มีหลุมศพนี้", "&cEsse tumulo nao existe")] };
            if let Some(world) = c::game::world_named(server, &g.world) {
                p.teleport((g.x, g.y + 0.5, g.z), None, None, world);
            }
            Vec::new()
        }
        Some("remove") if admin => {
            let Some(id) = w.get(1).and_then(|n| n.trim_start_matches('#').parse::<u64>().ok()) else { return vec![msg(th, "&f/graves remove <เลข>", "&f/graves remove <numero>")] };
            hide(st, id);
            let before = st.yard.graves.len();
            st.yard.graves.retain(|g| g.id != id);
            save(st);
            vec![if st.yard.graves.len() < before { msg(th, "&aลบแล้ว (ของในหลุมหายไปด้วย)", "&aRemovido (junto com os itens)") } else { msg(th, "&cไม่มีหลุมศพนี้", "&cEsse tumulo nao existe") }]
        }
        Some("reload") if admin => {
            st.cfg = c::load_config::<Config>("config.toml").cleaned();
            vec![msg(st.cfg.thai(), "&aอ่านค่าตั้งใหม่แล้ว", "&aConfiguracao recarregada")]
        }
        Some("version") => vec![format!("Graves {VERSION}")],
        _ => {
            let mut out = vec![msg(th, "&f/graves &7หลุมศพของคุณ", "&f/tumulo &7onde estao os seus tumulos\n&f/tumulo abrir &7pega os itens do tumulo a ate 4 blocos\n&f/tumulo esconder &7tira a seta e o feixe")];
            if admin {
                out.push(msg(th, "&f/graves list all &7| &ftp <เลข> &7| &fremove <เลข> &7| &freload &7| &fversion", "&f/graves list all &7| &ftp <n> &7| &fremove <n> &7| &freload &7| &fversion"));
            }
            out
        }
    }
}

/// MINEVATES PATCH: the word already picked by Tab, or free text.
struct Cmd(Option<&'static str>);
impl CommandHandler for Cmd {
    fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let w = self.0.map_or_else(|| c::words(&args, "args"), |fixo| vec![fixo.to_owned()]);
        let lines = {
            let Some(mut guard) = try_lock() else { return Ok(0) };
            let Some(st) = guard.as_mut() else { return Ok(0) };
            run(st, &sender, &server, &w)
        };
        for line in lines {
            c::reply(&sender, &line);
        }
        Ok(1)
    }
}

// ---- the plugin ------------------------------------------------------------------

struct Graves;

impl Plugin for Graves {
    fn new() -> Self {
        Graves
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: NS.into(),
            version: VERSION.into(),
            authors: vec!["MCSV".into()],
            description: "Graves that keep a player's items where they died".into(),
            dependencies: vec![],
            permissions: vec![FS_READ_DATA.into(), FS_WRITE_DATA.into()],
        }
    }

    fn on_load(&self, context: Context) -> Result<(), String> {
        c::init_data_dir(context.get_data_folder());
        let _ = context.register_permission(&Permission { node: format!("{NS}:use"), description: "List your graves".into(), default: PermissionDefault::Allow, children: vec![] });
        let _ = context.register_permission(&Permission { node: format!("{NS}:admin"), description: "Open and manage every grave".into(), default: PermissionDefault::Op(PermissionLevel::Two), children: vec![] });
        let cfg = c::load_config::<Config>("config.toml").cleaned();
        let yard: Yard = c::load_json(FILE).unwrap_or_default();
        c::log_info(&format!("{} grave(s)", yard.graves.len()));
        *STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(State { cfg, yard, shown: HashMap::new(), boxes: HashMap::new(), opens: Vec::new(), tick: 0, janelas: HashMap::new(), guias: HashMap::new(), blocos: HashMap::new() });
        // MINEVATES PATCH: `/tumulo`, and literals for Tab as in `claims` (no `.suggest()`: it panics Pumpkin on TTY consoles)
        let mut cmd = Command::new(&[NS.to_owned(), "grave".to_owned(), "tumulo".to_owned()], "Seus tumulos. Use /tumulo ajuda").execute(Cmd(None));
        for lit in ["abrir", "esconder", "ajuda"] {
            // More words after it are fine (`/tumulo abrir 1`), as before the literals
            let resto = CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(Cmd(Some(lit)));
            cmd = cmd.then(CommandNode::literal(lit).execute(Cmd(Some(lit))).then(resto));
        }
        let cmd = cmd.then(CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(Cmd(None)));
        context.register_command(cmd, &format!("{NS}:use"));
        context.register_event_handler(OnDeath, EventPriority::Lowest, true)?;
        context.register_event_handler(OnClick, EventPriority::Normal, true)?;
        context.register_event_handler(OnHurt, EventPriority::Normal, true)?;
        context.register_event_handler(OnClose, EventPriority::Normal, true)?;
        context.schedule_repeating_task(1, 1, on_tick);
        c::mark_running(VERSION);
        Ok(())
    }

    fn on_unload(&self, context: Context) -> Result<(), String> {
        c::mark_stopped();
        if let Ok(mut guard) = STATE.lock()
            && let Some(st) = guard.as_mut()
        {
            // MINEVATES PATCH: no arrow or fake block stays on a screen
            guia::fim(st, &context.get_server());
            let ks: Vec<String> = st.janelas.keys().cloned().collect();
            for k in ks {
                fechar(st, &k);
            }
            let ids: Vec<u64> = st.shown.keys().copied().collect();
            for id in ids {
                hide(st, id);
            }
            save(st);
        }
        Ok(())
    }
}

register_plugin!(Graves);
