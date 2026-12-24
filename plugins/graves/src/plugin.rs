//! Pumpkin WASM glue for Graves: taking the items at a death, drawing graves, giving items back.
//!
//! At a death (unless the world keeps inventories) the player's items are written to
//! `graves.json` first and taken out of the inventory only once that write worked, so a failed
//! write leaves everything to the game as before. An item too big to keep stays to the game.
//! Items of the Cosmetics plugin (worn hats) are left alone. Pumpkin 0.2.2 drops only the 36
//! inventory slots at a death and keeps armor on the player; with `take-armor` the grave takes
//! armor and the off hand too, as the game itself does.
use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use mcsv_common as c;
use pumpkin_plugin_api::command::{ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::events::{EntityDamageEvent, EventHandler, EventPriority, EventRef, InventoryCloseEvent, PlayerDeathEvent, PlayerInteractEntityEvent};
use pumpkin_plugin_api::gui::Gui;
use pumpkin_plugin_api::inventory::Inventory;
use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
use pumpkin_plugin_api::permissions::{FS_READ_DATA, FS_WRITE_DATA};
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::scheduler::schedule_repeating_task;
use pumpkin_plugin_api::screens_wit::Screen;
use pumpkin_plugin_api::wit::pumpkin::plugin::event::EntityInteractionAction;
use pumpkin_plugin_api::wit::pumpkin::plugin::world::{Entity, World};
use pumpkin_plugin_api::{BillboardMode, Context, EntityDisplayExt, EntityType, GameRule, GameRuleValue, ItemDisplayMode, ItemStack, Plugin, PluginMetadata, Server, register_plugin};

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

struct State {
    cfg: Config,
    yard: Yard,
    shown: HashMap<u64, Shown>,
    boxes: HashMap<i32, u64>,
    /// MINEVATES PATCH: (player, grave, tick clicked). Opened a few ticks later, see `OPEN_DELAY`.
    opens: Vec<(String, u64, u64)>,
    tick: u64,
    /// MINEVATES PATCH: a grave open in a window, by the player looking (key). One window per grave.
    janelas: HashMap<String, Janela>,
    /// Graves whose items are on their way back to the owner (between awaits), opened once.
    abrindo: HashSet<u64>,
}

/// MINEVATES PATCH: someone else's grave shown as a chest: items are taken one by one, the rest
/// stays. `visto` is what the window held at the last look, to write the grave only on a change.
struct Janela {
    grave: u64,
    inv: Arc<Inventory>,
    visto: Vec<Option<(String, u8)>>,
    /// The inventory slot of the item each window slot showed at the opening.
    slots: Vec<u8>,
}

/// MINEVATES PATCH: 45 slots: the 36 of the inventory, armor and the off hand fit.
const JANELA: u32 = 45;
/// MINEVATES PATCH: farther than this from the grave, its window closes.
const JANELA_LONGE: f64 = 6.0;

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// A tick still suspended at an await: the next one waits for it.
static TICKING: AtomicBool = AtomicBool::new(false);
/// Whose grave window is being opened right now (see `OnClose`).
static OPENING: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn try_lock() -> Option<std::sync::MutexGuard<'static, Option<State>>> {
    match STATE.try_lock() {
        Ok(g) => Some(g),
        Err(std::sync::TryLockError::Poisoned(e)) => Some(e.into_inner()),
        Err(std::sync::TryLockError::WouldBlock) => None,
    }
}

/// Runs `f` on the state under the lock. Never await inside `f`.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    let mut g = try_lock()?;
    g.as_mut().map(f)
}

fn msg(th: bool, thai: &str, english: &str) -> String {
    format!("{P}{}", if th { thai } else { english })
}

fn save(st: &State) -> bool {
    c::save_json(FILE, &st.yard)
}

// ---- a death -------------------------------------------------------------------------

/// What a slot holds now, and how to empty it.
async fn read_slot(p: &Player, slot: u8) -> Option<ItemStack> {
    let inv = p.get_inventory();
    let stack = match slot {
        HEAD => inv.get_helmet(),
        CHEST => inv.get_chestplate(),
        LEGS => inv.get_leggings(),
        FEET => inv.get_boots(),
        OFF_HAND => inv.get_off_hand(),
        s => p.get_inventory_item(s),
    }?;
    if c::game::is_empty_stack(&stack).await { None } else { Some(stack) }
}

async fn write_slot(p: &Player, slot: u8, stack: Option<ItemStack>) {
    let inv = p.get_inventory();
    match slot {
        HEAD => inv.set_helmet(stack).await,
        CHEST => inv.set_chestplate(stack).await,
        LEGS => inv.set_leggings(stack).await,
        FEET => inv.set_boots(stack).await,
        OFF_HAND => inv.set_off_hand(stack).await,
        s => p.set_inventory_item(s, stack).await,
    }
}

async fn died(p: &Player) {
    let world = p.get_world();
    if matches!(world.get_game_rule(GameRule::KeepInventory), GameRuleValue::Bool(true)) {
        return;
    }
    // MINEVATES PATCH: no grave in the arena; the game drops the items
    let pos = p.get_position();
    let dim = world.get_dimension();
    let Some(take_armor) = with(|st| (!st.cfg.sem_tumulo.iter().any(|a| a.contem(&dim, pos.0, pos.2))).then_some(st.cfg.take_armor)).flatten() else { return };
    let mut slots: Vec<u8> = (0u8..36).collect();
    if take_armor {
        slots.extend([HEAD, CHEST, LEGS, FEET, OFF_HAND]);
    }
    let mut items = Vec::new();
    for slot in slots {
        let Some(stack) = read_slot(p, slot).await else { continue };
        // A worn cosmetic comes back by itself
        if stack.has_custom_data("cosmetics".into(), "id".into()).await {
            continue;
        }
        let Some(text) = c::item_text(&stack, MAX_ITEM).await.filter(|t| !t.ends_with("|!")) else { continue };
        items.push(Kept { slot, item: text, count: stack.get_count().await });
    }
    if items.is_empty() {
        return;
    }
    let made = with(|st| {
        st.yard.next_id += 1;
        let grave = Grave { id: st.yard.next_id, owner: c::game::key(p), owner_name: p.get_name(), world: dim.clone(), x: pos.0, y: defs::grave_y(pos.1, world.get_min_y()), z: pos.2, made: c::now_secs(), items };
        st.yard.graves.push(grave.clone());
        if !save(st) {
            // Nothing is taken when it could not be written down: the game drops what it drops
            st.yard.graves.pop();
            c::log_info(&format!("could not write {FILE}: {}'s items were left to the game", p.get_name()));
            return None;
        }
        let left = grave.left(&st.cfg, grave.made);
        Some((grave, st.cfg.thai(), left))
    })
    .flatten();
    let Some((grave, th, left)) = made else { return };
    for k in &grave.items {
        write_slot(p, k.slot, None).await;
    }
    c::tell(p, &msg(th, &format!("&fของของคุณอยู่ในหลุมศพที่ &e{:.0} {:.0} {:.0}", grave.x, grave.y, grave.z), &format!("&fSeus itens estao em um tumulo em &e{:.0} {:.0} {:.0}&f. Clique com o botao direito no cranio ou, perto dele, use &e/grave abrir", grave.x, grave.y, grave.z)));
    if let Some(left) = left {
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

/// Spawns a grave's skull, label and click box. Stored by the caller.
async fn show(world: &World, g: &Grave, text_label: &str) -> Shown {
    let at = (g.x, g.y, g.z);
    let stone = world.spawn_entity(EntityType::ItemDisplay, at).await;
    c::game::sweep_near(&stone, NS, 0.5);
    c::game::mark(&stone, NS);
    if let Some(item) = stone.as_item_display() {
        item.set_item(Some(ItemStack::new("minecraft:skeleton_skull", 1))).await;
        item.set_item_display_mode(ItemDisplayMode::Ground);
    }
    let text = world.spawn_entity(EntityType::TextDisplay, (at.0, at.1 + 0.9, at.2)).await;
    c::game::mark(&text, NS);
    if let Some(t) = text.as_text_display() {
        t.set_text(c::color(text_label));
        t.get_display().set_billboard(BillboardMode::Center);
    }
    let hit = world.spawn_entity(EntityType::Interaction, (at.0, at.1, at.2)).await;
    c::game::mark(&hit, NS);
    if let Some(b) = hit.as_interaction() {
        b.set_width(0.8);
        b.set_height(0.8);
        b.set_response(true);
    }
    let id = hit.get_id() as i32;
    Shown { entities: vec![stone, text, hit], hit: id }
}

fn hide(st: &mut State, id: u64) {
    if let Some(s) = st.shown.remove(&id) {
        st.boxes.remove(&s.hit);
        for e in s.entities {
            e.remove();
        }
    }
}

async fn look_around(server: &Server) {
    let players: Vec<(String, (f64, f64, f64))> = server.get_all_players().iter().map(|p| (p.get_world().get_dimension(), p.get_position())).collect();
    let now = c::now_secs();
    let Some(to_show) = with(|st| {
        let mut to_show = Vec::new();
        for g in st.yard.graves.clone() {
            let shown = st.shown.contains_key(&g.id);
            let reach = if shown { SHOW + 8.0 } else { SHOW };
            let near = players.iter().any(|(w, p)| *w == g.world && c::game::dist2(*p, (g.x, g.y, g.z)) <= reach * reach);
            match (near, shown) {
                (true, false) => {
                    let l = label(&st.cfg, &g, now);
                    to_show.push((g, l));
                }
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
        to_show
    }) else {
        return;
    };
    for (g, l) in to_show {
        let Some(world) = c::game::world_named(server, &g.world) else { continue };
        let mut s = Some(show(&world, &g, &l).await);
        // The grave may have been opened or removed while its parts were spawning
        with(|st| {
            if !st.shown.contains_key(&g.id) && st.yard.graves.iter().any(|x| x.id == g.id)
                && let Some(s) = s.take()
            {
                st.boxes.insert(s.hit, g.id);
                st.shown.insert(g.id, s);
            }
        });
        for e in s.into_iter().flat_map(|s| s.entities) {
            e.remove();
        }
    }
}

/// A player opens a grave: items go back where they were, what finds no room stays.
async fn open(p: &Player, id: u64) {
    let now = c::now_secs();
    let admin = p.has_permission(format!("{NS}:admin")).await;
    let k = c::game::key(p);
    let Some(Some((g, th))) = with(|st| {
        let th = st.cfg.thai();
        let g = st.yard.graves.iter().find(|g| g.id == id)?.clone();
        if !g.may_open(&st.cfg, &k, admin, now) {
            let wait = (g.made + u64::from(st.cfg.public_minutes) * 60).saturating_sub(now);
            c::action_bar(p, &msg(th, &format!("&cหลุมศพของ {}{}", g.owner_name, if st.cfg.public_minutes > 0 { format!(" &7(เปิดได้ทุกคนในอีก {})", defs::span(th, wait)) } else { String::new() }), &format!("&cEste e o tumulo de {}{}", g.owner_name, if st.cfg.public_minutes > 0 { format!(" &7(qualquer um pode abrir em {})", defs::span(th, wait)) } else { String::new() })));
            return None;
        }
        // MINEVATES PATCH: one window at a time on a grave, or an item could be taken twice
        if st.abrindo.contains(&id) || st.janelas.iter().any(|(o, j)| j.grave == id && *o != k) {
            c::action_bar(p, &msg(th, "&cมีคนกำลังเปิดหลุมศพนี้อยู่", "&cAlguem esta mexendo neste tumulo agora, espere"));
            return None;
        }
        if g.owner == k {
            st.abrindo.insert(id);
        }
        Some((g, th))
    }) else {
        return;
    };
    // MINEVATES PATCH: someone else's grave opens as a chest; only the owner gets it all back in place
    if g.owner != k {
        abrir_janela(p, &g, th).await;
        return;
    }
    let mut livres = HashSet::new();
    for slot in (0u8..36).chain([HEAD, CHEST, LEGS, FEET, OFF_HAND]) {
        if read_slot(p, slot).await.is_none() {
            livres.insert(slot);
        }
    }
    let plan = defs::placement(&g.items, &|s| livres.contains(&s));
    let mut moved = Vec::new();
    for (i, slot) in plan {
        let k = &g.items[i];
        // The slot is checked again: something may have landed there since `livres` was read
        if let Some(stack) = c::make_stack(&c::items::decode(&k.item), k.count).await
            && read_slot(p, slot).await.is_none()
        {
            write_slot(p, slot, Some(stack)).await;
            moved.push(i);
        }
    }
    let left: Vec<Kept> = g.items.iter().enumerate().filter(|(i, _)| !moved.contains(i)).map(|(_, k)| k.clone()).collect();
    with(|st| {
        st.abrindo.remove(&id);
        // Ran out while the items were going back: what was left goes with it, as before
        let at = st.yard.graves.iter().position(|g| g.id == id);
        if left.is_empty() {
            if let Some(at) = at {
                st.yard.graves.remove(at);
            }
            hide(st, id);
            c::tell(p, &msg(th, &format!("&aได้ของคืนครบ {} ชิ้น", moved.len()), &format!("&aTodos os {} item(ns) voltaram", moved.len())));
        } else {
            if let Some(at) = at {
                st.yard.graves[at].items = left.clone();
            }
            c::tell(p, &msg(th, &format!("&6ได้คืน {} ชิ้น เหลือในหลุมศพ {} ชิ้น (กระเป๋าเต็ม)", moved.len(), left.len()), &format!("&6{} item(ns) de volta, {} ainda no tumulo (inventario cheio)", moved.len(), left.len())));
        }
        save(st);
    });
}

// ---- MINEVATES PATCH: someone else's grave in a chest window ---------------------------

async fn abrir_janela(p: &Player, g: &Grave, th: bool) {
    let k = c::game::key(p);
    fechar(&k).await;
    let gui = Gui::new(Screen::Generic9x5, c::color(&format!("&8Tumulo de {}", g.owner_name)));
    gui.set_allow_grab_items(true).await;
    gui.set_allow_put_items(false).await;
    let inv = gui.get_inventory().await;
    let mut visto = Vec::with_capacity(JANELA as usize);
    for i in 0..JANELA {
        let item = match g.items.get(i as usize) {
            Some(k) => c::make_stack(&c::items::decode(&k.item), k.count).await,
            None => None,
        };
        visto.push(g.items.get(i as usize).filter(|_| item.is_some()).map(|k| (k.item.clone(), k.count)));
        inv.set_item(i, item).await;
    }
    // A grave with more than fits (it never has): the rest stays out of the window and in the grave
    let slots = g.items.iter().take(JANELA as usize).map(|k| k.slot).collect();
    let inv = Arc::new(inv);
    // Someone else may have opened it while this window was being filled
    let livre = with(|st| {
        let livre = !st.abrindo.contains(&g.id) && !st.janelas.values().any(|j| j.grave == g.id) && st.yard.graves.iter().any(|x| x.id == g.id);
        if livre {
            st.janelas.insert(k.clone(), Janela { grave: g.id, inv: inv.clone(), visto, slots });
        }
        livre
    });
    if livre != Some(true) {
        inv.clear().await;
        c::action_bar(p, &msg(th, "&cมีคนกำลังเปิดหลุมศพนี้อยู่", "&cAlguem esta mexendo neste tumulo agora, espere"));
        return;
    }
    let _opening = c::Opening::mark(&OPENING, k.clone());
    p.open_gui(gui).await;
}

/// What these window stacks are, slot by slot.
async fn ler(stacks: Vec<Option<ItemStack>>) -> Vec<Option<(String, u8)>> {
    let mut out = Vec::with_capacity(JANELA as usize);
    for stack in stacks {
        let mut v = None;
        if let Some(s) = stack
            && !c::game::is_empty_stack(&s).await
            && let Some(t) = c::item_text(&s, MAX_ITEM).await
        {
            v = Some((t, s.get_count().await));
        }
        out.push(v);
    }
    out
}

/// The grave becomes what `agora` says is left of its window. False when it is gone or empty.
fn aplicar(st: &mut State, j: &mut Janela, agora: Vec<Option<(String, u8)>>) -> bool {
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

/// Bring the grave in line with its window. False when the grave is gone or empty now.
async fn sincronizar(k: &str) -> bool {
    let Some(Some(inv)) = with(|st| st.janelas.get(k).map(|j| j.inv.clone())) else { return false };
    // One read of the whole window: an item moved meanwhile is not counted twice or missed
    let agora = ler(inv.get_all_items()).await;
    with(|st| {
        let Some(mut j) = st.janelas.remove(k) else { return false };
        let vivo = aplicar(st, &mut j, agora);
        st.janelas.insert(k.to_owned(), j);
        vivo
    })
    .unwrap_or(false)
}

/// End a window: what is left in it goes back to the grave and nothing is left in it to take.
async fn fechar(k: &str) {
    // `abrindo` while the items come out, so that nobody opens the grave as it was before
    let Some(Some(mut j)) = with(|st| {
        let j = st.janelas.remove(k)?;
        st.abrindo.insert(j.grave);
        Some(j)
    }) else {
        return;
    };
    // Slot by slot, each taken out in one host call: it is either still here or the player's
    let mut stacks = Vec::with_capacity(JANELA as usize);
    for i in 0..JANELA {
        stacks.push(j.inv.remove_item(i).await);
    }
    let agora = ler(stacks).await;
    with(|st| {
        aplicar(st, &mut j, agora);
        st.abrindo.remove(&j.grave);
    });
}

/// Every few ticks: windows follow their graves; one whose player left, walked away or whose
/// grave is gone or empty is closed.
async fn olhar_janelas(server: &Server) {
    let ks: Vec<String> = with(|st| st.janelas.keys().cloned().collect()).unwrap_or_default();
    for k in ks {
        let vivo = sincronizar(&k).await;
        let p = c::game::online(server, &k);
        let perto = p.as_ref().is_some_and(|p| {
            with(|st| {
                let grave = st.janelas.get(&k).and_then(|j| st.yard.graves.iter().find(|g| g.id == j.grave));
                grave.is_some_and(|g| p.get_world().get_dimension() == g.world && c::game::dist2(p.get_position(), (g.x, g.y, g.z)) <= JANELA_LONGE * JANELA_LONGE)
            })
            .unwrap_or(false)
        });
        if vivo && perto {
            continue;
        }
        fechar(&k).await;
        if let Some(p) = p
            && let Some(java) = p.as_java()
        {
            use pumpkin_plugin_api::java_packets::{CCloseContainer, ClientboundPacket};
            java.send_packet(ClientboundPacket::CCloseContainer(CCloseContainer { sync_id: 0 })).await;
        }
    }
}

async fn on_tick(server: Server) {
    let Some(_ticking) = c::Up::take(&TICKING) else { return };
    tick(&server).await;
}

async fn tick(server: &Server) {
    // MINEVATES PATCH: opening removes the grave's entities. Done at once, another plugin could
    // still be handling the same click, and Pumpkin 0.2.2 panics ("entity not found",
    // pumpkin-wasm-host-v0_1 events/player.rs) when it looks the entity up after that plugin.
    let Some((now_tick, due, janelas)) = with(|st| {
        st.tick += 1;
        if st.tick == 40 {
            c::game::sweep(server, NS);
        }
        let now_tick = st.tick;
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut st.opens).into_iter().partition(|(_, _, at)| now_tick >= at + OPEN_DELAY);
        st.opens = wait;
        (now_tick, due, !st.janelas.is_empty())
    }) else {
        return;
    };
    for (player, id, _) in due {
        if let Some(p) = c::game::online(server, &player) {
            open(&p, id).await;
        }
    }
    if now_tick % 5 == 0 && janelas {
        olhar_janelas(server).await;
    }
    if now_tick >= 40 && now_tick % 20 == 0 {
        with(|st| {
            let now = c::now_secs();
            let gone: Vec<u64> = st.yard.graves.iter().filter(|g| g.expired(&st.cfg, now)).map(|g| g.id).collect();
            if !gone.is_empty() {
                // A window on a grave that runs out closes first (olhar_janelas sees it gone)
                for id in &gone {
                    hide(st, *id);
                    if let Some(g) = st.yard.graves.iter().find(|g| g.id == *id) {
                        c::log_info(&format!("grave {} of {} ran out with {} item(s)", g.id, g.owner_name, g.items.len()));
                    }
                }
                st.yard.graves.retain(|g| !gone.contains(&g.id));
                save(st);
            }
        });
        look_around(server).await;
    }
    if now_tick >= 40 && now_tick % 200 == 0 {
        with(|st| sweep_orphans(st, server));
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

struct OnDeath;
impl EventHandler<PlayerDeathEvent> for OnDeath {
    async fn handle(&self, _server: Server, ev: EventRef<'_, PlayerDeathEvent>) {
        let Ok(e) = ev.get() else { return };
        if e.cancelled {
            return;
        }
        died(&e.player).await;
    }
}

struct OnClick;
impl EventHandler<PlayerInteractEntityEvent> for OnClick {
    async fn handle(&self, _server: Server, ev: EventRef<'_, PlayerInteractEntityEvent>) {
        let Ok(mut e) = ev.get() else { return };
        let hit = with(|st| {
            let id = st.boxes.get(&e.entity_id).copied()?;
            if !matches!(e.action, EntityInteractionAction::Attack) && !st.opens.iter().any(|(_, g, _)| *g == id) {
                st.opens.push((c::game::key(&e.player), id, st.tick));
            }
            Some(())
        });
        if let Some(Some(())) = hit {
            e.cancelled = true;
            let _ = ev.set(e);
        }
    }
}

/// MINEVATES PATCH: the window closed: the grave keeps what was not taken.
struct OnClose;
impl EventHandler<InventoryCloseEvent> for OnClose {
    async fn handle(&self, _server: Server, ev: EventRef<'_, InventoryCloseEvent>) {
        let Ok(e) = ev.get() else { return };
        let k = c::game::key(&e.player);
        if !c::Opening::is(&OPENING, &k) && with(|st| st.janelas.contains_key(&k)) == Some(true) {
            fechar(&k).await;
        }
    }
}

/// Grave entities are not hurt (an interaction box can be "hit").
struct OnHurt;
impl EventHandler<EntityDamageEvent> for OnHurt {
    async fn handle(&self, _server: Server, ev: EventRef<'_, EntityDamageEvent>) {
        let Ok(e) = ev.get() else { return };
        if with(|st| st.boxes.contains_key(&e.entity_id)) == Some(true) {
            let _ = ev.update(|e| e.cancelled = true);
        }
    }
}

// ---- commands ----------------------------------------------------------------------

/// What a command does after the state is let go.
enum Then {
    Nothing,
    Open(Player, u64),
    Tp(Player, World, (f64, f64, f64)),
}

fn run(st: &mut State, me: Option<Player>, admin: bool, server: &Server, w: &[String]) -> (Vec<String>, Then) {
    let th = st.cfg.thai();
    let now = c::now_secs();
    let line = |g: &Grave| format!("&e#{} &7{} &f{:.0} {:.0} {:.0} &7{} &8| &7{} {}{}", g.id, g.owner_name, g.x, g.y, g.z, g.world.trim_start_matches("minecraft:"), g.items.len(), if th { "ชิ้น" } else { "item(ns)" }, g.left(&st.cfg, now).map(|l| format!(" &8| &7{}", defs::span(th, l))).unwrap_or_default());
    let lines = match w.first().map(|s| s.to_ascii_lowercase()).as_deref() {
        None | Some("list") if !(admin && w.get(1).is_some_and(|a| a == "all")) => {
            let Some(p) = me else { return (vec![msg(th, "&f/graves list all", "&f/graves list all")], Then::Nothing) };
            let k = c::game::key(&p);
            let mine: Vec<String> = st.yard.graves.iter().filter(|g| g.owner == k).map(line).collect();
            if mine.is_empty() { vec![msg(th, "&7คุณไม่มีหลุมศพ", "&7Voce nao tem tumulos")] } else { mine }
        }
        Some("list") => {
            let mut out = vec![msg(th, &format!("&fหลุมศพ {} หลุม", st.yard.graves.len()), &format!("&f{} tumulo(s)", st.yard.graves.len()))];
            out.extend(st.yard.graves.iter().take(40).map(line));
            out
        }
        // MINEVATES PATCH: open the closest grave without clicking it (on a chest, Bedrock)
        Some("abrir" | "open") => {
            let Some(p) = me else { return (vec![msg(th, "&cใช้ได้ในเกมเท่านั้น", "&cSo dentro do jogo")], Then::Nothing) };
            let k = c::game::key(&p);
            let found = defs::nearest_openable(&st.yard.graves, &st.cfg, &k, admin, &p.get_world().get_dimension(), p.get_position(), now, 4.0);
            match found {
                Some(id) => return (Vec::new(), Then::Open(p, id)),
                None => vec![msg(th, "&cไม่มีหลุมศพที่เปิดได้ในระยะ 4 บล็อก", "&cNenhum tumulo que voce possa abrir a ate 4 blocos")],
            }
        }
        Some("tp") if admin => {
            let Some(p) = me else { return (vec![msg(th, "&cใช้ได้ในเกมเท่านั้น", "&cSo dentro do jogo")], Then::Nothing) };
            let Some(g) = w.get(1).and_then(|n| n.trim_start_matches('#').parse::<u64>().ok()).and_then(|id| st.yard.graves.iter().find(|g| g.id == id)) else { return (vec![msg(th, "&cไม่มีหลุมศพนี้", "&cEsse tumulo nao existe")], Then::Nothing) };
            if let Some(world) = c::game::world_named(server, &g.world) {
                return (Vec::new(), Then::Tp(p, world, (g.x, g.y + 0.5, g.z)));
            }
            Vec::new()
        }
        Some("remove") if admin => {
            let Some(id) = w.get(1).and_then(|n| n.trim_start_matches('#').parse::<u64>().ok()) else { return (vec![msg(th, "&f/graves remove <เลข>", "&f/graves remove <numero>")], Then::Nothing) };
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
            let mut out = vec![msg(th, "&f/graves &7หลุมศพของคุณ", "&f/graves &7seus tumulos &8| &f/graves abrir &7abre o tumulo mais perto")];
            if admin {
                out.push(msg(th, "&f/graves list all &7| &ftp <เลข> &7| &fremove <เลข> &7| &freload &7| &fversion", "&f/graves list all &7| &ftp <n> &7| &fremove <n> &7| &freload &7| &fversion"));
            }
            out
        }
    };
    (lines, Then::Nothing)
}

struct Cmd;
impl CommandHandler for Cmd {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let w = c::words(&args, "args");
        let admin = c::has_perm(&sender, &format!("{NS}:admin")).await;
        let me = c::sender_player(&sender);
        let Some((lines, then)) = with(|st| run(st, me, admin, &server, &w)) else { return Ok(0) };
        for line in lines {
            c::reply(&sender, &line);
        }
        match then {
            Then::Nothing => {}
            Then::Open(p, id) => open(&p, id).await,
            Then::Tp(p, world, at) => p.teleport(at, None, None, world).await,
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

    async fn on_load(&self, context: Context) -> Result<(), String> {
        c::init_data_dir(context.get_data_folder());
        let _ = context.register_permission(&Permission { node: format!("{NS}:use"), description: "List your graves".into(), default: PermissionDefault::Allow, children: vec![] });
        let _ = context.register_permission(&Permission { node: format!("{NS}:admin"), description: "Open and manage every grave".into(), default: PermissionDefault::Op(PermissionLevel::Two), children: vec![] });
        let cfg = c::load_config::<Config>("config.toml").cleaned();
        let yard: Yard = c::load_json(FILE).unwrap_or_default();
        c::log_info(&format!("{} grave(s)", yard.graves.len()));
        *STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(State { cfg, yard, shown: HashMap::new(), boxes: HashMap::new(), opens: Vec::new(), tick: 0, janelas: HashMap::new(), abrindo: HashSet::new() });
        let cmd = Command::new(&[NS.to_owned(), "grave".to_owned()], "Graves").execute(Cmd).then(CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(Cmd));
        context.register_command(cmd, format!("{NS}:use")).await;
        context.register_event_handler(OnDeath, EventPriority::Lowest, true);
        context.register_event_handler(OnClick, EventPriority::Normal, true);
        context.register_event_handler(OnHurt, EventPriority::Normal, true);
        context.register_event_handler(OnClose, EventPriority::Normal, true);
        schedule_repeating_task(1, 1, on_tick);
        c::mark_running(VERSION);
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<(), String> {
        c::mark_stopped();
        let ks: Vec<String> = with(|st| st.janelas.keys().cloned().collect()).unwrap_or_default();
        for k in ks {
            fechar(&k).await;
        }
        with(|st| {
            let ids: Vec<u64> = st.shown.keys().copied().collect();
            for id in ids {
                hide(st, id);
            }
            save(st);
        });
        Ok(())
    }
}

register_plugin!(Graves);
