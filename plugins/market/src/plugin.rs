//! Pumpkin WASM glue for Market: selling from the hand, the windows, buying, paying and licenses.
//!
//! Everything is kept in `market.json`, written after every change. Money goes through the
//! Basics plugin: the buyer pays first, then gets the item; the seller is paid at once (Basics
//! knows offline players by name), or later when Basics did not answer. Windows are locked:
//! clicks only choose; items move by this plugin alone.
//!
//! MINEVATES PATCH (issue #16): in Portuguese; the first window lists the items on sale, a click
//! shows that item's listings cheapest per unit first; no tax: licenses (`/market licenca`, run by
//! the `/shop` from the console) raise how many listings a player may have up at once.
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

use mcsv_common as c;
use pumpkin_plugin_api::command::{ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::events::{EventHandler, EventPriority, EventRef, InventoryClickEvent, InventoryCloseEvent, PlayerJoinEvent, PlayerLeaveEvent};
use pumpkin_plugin_api::gui::Gui;
use pumpkin_plugin_api::inventory::Inventory;
use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
use pumpkin_plugin_api::permissions::{FS_READ_DATA, FS_WRITE_DATA};
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::scheduler::schedule_repeating_task;
use pumpkin_plugin_api::screens_wit::Screen;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::server::CommandSender as ServerSender;
use pumpkin_plugin_api::{Context, ItemStack, Plugin, PluginMetadata, Server, register_plugin};

use crate::take;
use crate::defs::{self, Book, Boxed, Config, MAX_ITEM, NS, Refusal, money};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const P: &str = "&8[&aMercado&8]&r ";
const FILE: &str = "market.json";
const PER_PAGE: usize = 45;
const SLOT_PREV: u32 = 45;
const SLOT_BACK: u32 = 46;
const SLOT_SHOP: u32 = 47;
const SLOT_MINE: u32 = 48;
const SLOT_BOX: u32 = 49;
const SLOT_LICENSE: u32 = 50;
const SLOT_SELL: u32 = 51;
const SLOT_NEXT: u32 = 53;
const SLOT_YES: u32 = 11;
const SLOT_ITEM: u32 = 13;
const SLOT_NO: u32 = 15;

#[derive(Clone)]
enum View {
    Kinds { page: usize, names: Vec<String> },
    Offers { name: String, page: usize, ids: Vec<u64> },
    Confirm { listing: defs::Listing, quantity: u8, name: String, page: usize },
    CancelConfirm { id: u64, back: Box<View> },
    Mine { ids: Vec<u64>, back: Box<View> },
    Box { back: Box<View> },
    Licenses { back: Box<View> },
    LicenseConfirm { tier: u32, back: Box<View> },
    SellPick { items: Vec<String>, back: Box<View> },
    SellSetup { item: String, quantity: u8, unit: f64, back: Box<View> },
}

enum Act {
    Click { player: String, slot: i16 },
    /// `/market abrir <jogador>` from the `/shop`: opened next tick, after the shop's window closed.
    Open { player: String },
    /// Sale notices for who just came in.
    Join { player: String },
}

impl Act {
    fn player(&self) -> &str {
        match self {
            Act::Click { player, .. } | Act::Open { player } | Act::Join { player } => player,
        }
    }
}

struct State {
    cfg: Config,
    book: Book,
    views: HashMap<String, View>,
    tick: u64,
}

/// Held by one job at a time, across its awaits ([`take`]): no two deals run together.
static STATE: Mutex<Option<State>> = Mutex::new(None);

/// What the event handlers need while a job holds the state. Never held across an await.
struct Ui {
    wins: BTreeMap<String, Inventory>,
    acts: Vec<Act>,
    /// Whose window is being swapped: the close of the old one is not the player's.
    opening: Option<String>,
}

static UI: Mutex<Ui> = Mutex::new(Ui { wins: BTreeMap::new(), acts: Vec::new(), opening: None });

fn ui() -> std::sync::MutexGuard<'static, Ui> {
    UI.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

async fn show(st: &mut State, p: &Player, view: View, gui: Gui, inv: Inventory) {
    let me = c::game::key(p);
    st.views.insert(me.clone(), view);
    {
        let mut ui = ui();
        ui.wins.insert(me.clone(), inv);
        ui.opening = Some(me);
    }
    p.open_gui(gui).await;
    ui().opening = None;
}

fn msg(text: &str) -> String {
    format!("{P}{text}")
}

fn save(st: &State) -> bool {
    let ok = c::save_json(FILE, &st.book);
    if !ok { c::log_info("could not write market.json"); }
    ok
}

async fn stack_of(item: &str, count: u8) -> Option<ItemStack> {
    c::make_stack(&c::items::decode(item), count).await
}

/// What is in an inventory slot, when something is.
async fn held(p: &Player, slot: u8) -> Option<ItemStack> {
    let stack = p.get_inventory_item(slot)?;
    (!c::game::is_empty_stack(&stack).await).then_some(stack)
}

/// Use client translations where the item translation key is known; other ids use a readable fallback.
fn item_label(item: &str) -> TextComponent {
    match defs::name(item) {
        id @ ("diamond" | "gold_ingot" | "iron_ingot" | "coal" | "lapis_lazuli" | "redstone") => TextComponent::translate(&format!("item.minecraft.{id}"), vec![]),
        _ => c::color(&defs::display_name(item)),
    }
}

fn left(secs: u64) -> String {
    let (d, h, m) = (secs / 86_400, secs / 3600 % 24, secs / 60 % 60);
    if d > 0 { format!("{d}d {h}h") } else { format!("{h}h {m}min") }
}

fn license_line(st: &State, me: &str) -> String {
    let now = c::now_secs();
    match st.book.licenses.get(me).filter(|l| l.until > now) {
        Some(l) => format!("&7Licenca +&f{} &7(total {}), vale mais &f{}", l.listings, st.cfg.free_listings.saturating_add(l.listings), left(l.until - now)),
        None => format!("&7Sem licenca: &f{} &7anuncios", st.cfg.free_listings),
    }
}

// ---- windows ------------------------------------------------------------------------

async fn open_window(title: &str, rows6: bool) -> (Gui, Inventory) {
    let gui = Gui::new(if rows6 { Screen::Generic9x6 } else { Screen::Generic9x3 }, c::color(title));
    gui.set_allow_grab_items(false).await;
    gui.set_allow_put_items(false).await;
    let inv = gui.get_inventory().await;
    (gui, inv)
}

/// The bottom row every list shows: pages, my listings, my box, my license.
async fn bottom(st: &State, inv: &Inventory, me: &str, page: usize, pages: usize) {
    if page > 0 {
        inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eVoltar", &[]).await)).await;
    }
    if page + 1 < pages {
        inv.set_item(SLOT_NEXT, Some(c::game::button("minecraft:arrow", "&eProxima pagina", &[]).await)).await;
    }
    inv.set_item(SLOT_SHOP, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[]).await)).await;
    inv.set_item(SLOT_BACK, Some(c::game::button("minecraft:arrow", "&eVoltar", &[]).await)).await;
    let mine = st.book.listings.iter().filter(|l| l.seller == me).count();
    let limit = st.book.limit(&st.cfg, me, c::now_secs());
    inv.set_item(SLOT_MINE, Some(c::game::button("minecraft:writable_book", &format!("&fMeus anuncios &7({mine}/{limit})"), &["&7Para vender: segure o item e use".into(), "&f/market vender <preco por unidade> [quantidade]".into()]).await)).await;
    let boxed = st.book.boxes.get(me).map_or(0, Vec::len);
    inv.set_item(SLOT_BOX, Some(c::game::button("minecraft:chest", &format!("&fDevolvidos &7({boxed})"), &["&7Anuncios que venceram sem vender".into()]).await)).await;
    inv.set_item(SLOT_LICENSE, Some(c::game::button("minecraft:name_tag", "&fLicenca", &[license_line(st, me)]).await)).await;
    inv.set_item(SLOT_SELL, Some(c::game::button("minecraft:gold_ingot", "&aVender um item", &[]).await)).await;
}

async fn kinds(st: &mut State, p: &Player, page: usize) {
    let mut kinds = Vec::new();
    for k in st.book.kinds() {
        if let Some(stack) = stack_of(&k.name, 1).await { kinds.push((k, stack)); }
    }
    let pages = kinds.len().div_ceil(PER_PAGE).max(1);
    let page = page.min(pages - 1);
    let (gui, inv) = open_window(&format!("&8Mercado &7{}/{}", page + 1, pages), true).await;
    let mut names = Vec::new();
    for (slot, (k, stack)) in kinds.into_iter().skip(page * PER_PAGE).take(PER_PAGE).enumerate() {
        stack.add_lore(c::game::upright(&format!("&fA partir de &a{} &7a unidade", money(k.cheapest)))).await;
        stack.add_lore(c::game::upright(&format!("&7{} anuncio(s), {} unidade(s)", k.listings, k.quantity))).await;
        stack.add_lore(c::game::upright("&eClique para ver, do mais barato")).await;
        inv.set_item(slot as u32, Some(stack)).await;
        names.push(k.name.clone());
    }
    let me = c::game::key(p);
    bottom(st, &inv, &me, page, pages).await;
    show(st, p, View::Kinds { page, names }, gui, inv).await;
}

async fn offers(st: &mut State, p: &Player, name: &str, page: usize) {
    let now = c::now_secs();
    let me = c::game::key(p);
    let mut all = Vec::new();
    for l in st.book.of_kind(name) {
        let own = !l.may_buy(&me);
        let stack = if own { stack_of("gray_stained_glass_pane", 1).await } else { stack_of(&l.item, l.count).await };
        if let Some(stack) = stack { all.push((l.clone(), stack, own)); }
    }
    if all.is_empty() {
        return kinds(st, p, 0).await;
    }
    let pages = all.len().div_ceil(PER_PAGE).max(1);
    let page = page.min(pages - 1);
    let title = c::color("&8Mercado: ").add_child(item_label(name)).add_child(c::color(&format!(" &7{}/{}", page + 1, pages)));
    let gui = Gui::new(Screen::Generic9x6, title);
    gui.set_allow_grab_items(false).await;
    gui.set_allow_put_items(false).await;
    let inv = gui.get_inventory().await;
    let mut ids = Vec::new();
    for (slot, (l, stack, own)) in all.into_iter().skip(page * PER_PAGE).take(PER_PAGE).enumerate() {
        if own {
            let label = c::game::upright(&format!("&7Seu anuncio: {}x ", l.count)).add_child(item_label(&l.item));
            stack.set_custom_name(Some(label)).await;
        }
        stack.add_lore(c::game::upright("&8----------")).await;
        stack.add_lore(c::game::upright(&format!("&a{} &7a unidade", money(l.unit())))).await;
        stack.add_lore(c::game::upright(&format!("&f{} por {}", money(l.price), l.count))).await;
        stack.add_lore(c::game::upright(&format!("&7Vendedor: {}", l.seller_name))).await;
        stack.add_lore(c::game::upright(&format!("&7Termina em {}", left(l.ends.saturating_sub(now))))).await;
        stack.add_lore(c::game::upright(if own { "&7Seu anuncio: voce nao pode comprar" } else { "&eClique para comprar" })).await;
        if own { stack.add_lore(c::game::upright("&eClique para cancelar")).await; }
        inv.set_item(slot as u32, Some(stack)).await;
        ids.push(l.id);
    }
    let me = c::game::key(p);
    bottom(st, &inv, &me, page, pages).await;
    // On the first page, "back" goes to the list of items
    if page == 0 {
        inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eVoltar aos itens", &[]).await)).await;
    }
    show(st, p, View::Offers { name: name.to_owned(), page, ids }, gui, inv).await;
}

async fn confirm(st: &mut State, p: &Player, listing: defs::Listing, quantity: u8, name: &str, page: usize) {
    let quantity = quantity.clamp(1, listing.count.max(1));
    let (gui, inv) = open_window("&8Confirmar a compra", false).await;
    if let Some(stack) = stack_of(&listing.item, quantity).await { inv.set_item(SLOT_ITEM, Some(stack)).await; }
    let price = listing.quote(&listing, quantity, c::now_secs());
    let label = price.map_or("&cOferta indisponivel".to_owned(), |(price, _)| format!("&aComprar por {}", money(price)));
    inv.set_item(SLOT_YES, Some(c::game::button("minecraft:lime_concrete", &label, &[format!("&7{} unidade(s) de {}", quantity, listing.seller_name)]).await)).await;
    for (slot, n) in [1u8, 8, 16, 32, listing.count].iter().enumerate() {
        inv.set_item(slot as u32, Some(c::game::button("minecraft:paper", &format!("&e{} unidade(s)", (*n).min(listing.count)), &[]).await)).await;
    }
    inv.set_item(5, Some(c::game::button("minecraft:lime_dye", "&a+1 unidade", &[]).await)).await;
    inv.set_item(6, Some(c::game::button("minecraft:gray_dye", "&7-1 unidade", &[]).await)).await;
    inv.set_item(SLOT_NO, Some(c::game::button("minecraft:red_concrete", "&cCancelar", &[]).await)).await;
    inv.set_item(18, Some(c::game::button("minecraft:arrow", "&eVoltar", &[]).await)).await;
    inv.set_item(26, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[]).await)).await;
    show(st, p, View::Confirm { listing, quantity, name: name.to_owned(), page }, gui, inv).await;
}

async fn cancel_confirm(st: &mut State, p: &Player, id: u64, back: View) {
    let (gui, inv) = open_window("&8Cancelar seu anuncio?", false).await;
    inv.set_item(SLOT_YES, Some(c::game::button("minecraft:lime_concrete", "&aSim, cancelar", &[]).await)).await;
    inv.set_item(SLOT_NO, Some(c::game::button("minecraft:red_concrete", "&cNao", &[]).await)).await;
    inv.set_item(18, Some(c::game::button("minecraft:arrow", "&eVoltar", &[]).await)).await;
    inv.set_item(26, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[]).await)).await;
    show(st, p, View::CancelConfirm { id, back: Box::new(back) }, gui, inv).await;
}

async fn mine(st: &mut State, p: &Player, back: View) {
    let me = c::game::key(p);
    let now = c::now_secs();
    let (gui, inv) = open_window("&8Meus anuncios", true).await;
    let mut ids = Vec::new();
    let mut entries = Vec::new();
    for l in st.book.listings.iter().filter(|l| l.seller == me) {
        if let Some(stack) = stack_of(&l.item, l.count).await { entries.push((l, stack)); }
    }
    for (slot, (l, stack)) in entries.into_iter().take(PER_PAGE).enumerate() {
        stack.add_lore(c::game::upright(&format!("&a{} &7a unidade, &f{} &7por {}", money(l.unit()), money(l.price), l.count))).await;
        stack.add_lore(c::game::upright(&format!("&7Termina em {}", left(l.ends.saturating_sub(now))))).await;
        stack.add_lore(c::game::upright("&cClique para cancelar e pegar de volta")).await;
        inv.set_item(slot as u32, Some(stack)).await;
        ids.push(l.id);
    }
    inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eVoltar", &[]).await)).await;
    inv.set_item(SLOT_SHOP, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[]).await)).await;
    inv.set_item(SLOT_LICENSE, Some(c::game::button("minecraft:name_tag", "&fLicenca", &[license_line(st, &me)]).await)).await;
    inv.set_item(SLOT_SELL, Some(c::game::button("minecraft:gold_ingot", "&aVender um item", &[]).await)).await;
    show(st, p, View::Mine { ids, back: Box::new(back) }, gui, inv).await;
}

async fn boxed(st: &mut State, p: &Player, back: View) {
    let me = c::game::key(p);
    let (gui, inv) = open_window("&8Devolvidos", true).await;
    for (slot, b) in st.book.boxes.get(&me).map(Vec::as_slice).unwrap_or_default().iter().take(PER_PAGE).enumerate() {
        if let Some(stack) = stack_of(&b.item, b.count).await {
            stack.add_lore(c::game::upright("&eClique para pegar")).await;
            inv.set_item(slot as u32, Some(stack)).await;
        }
    }
    inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eVoltar", &[]).await)).await;
    inv.set_item(SLOT_SHOP, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[]).await)).await;
    show(st, p, View::Box { back: Box::new(back) }, gui, inv).await;
}

async fn licenses(st: &mut State, p: &Player, back: View) {
    let me = c::game::key(p);
    let (gui, inv) = open_window("&8Licencas do mercado", true).await;
    for (slot, tier) in st.cfg.licenses.iter().take(3).enumerate() {
        inv.set_item((10 + slot * 2) as u32, Some(c::game::button("minecraft:paper", &format!("&f+{} anuncios (total {})", tier.listings, st.cfg.free_listings.saturating_add(tier.listings)), &[format!("&a{} por {} dias", money(tier.price), st.cfg.license_days), license_line(st, &me), "&eClique para confirmar".into()]).await)).await;
    }
    inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eVoltar", &[]).await)).await;
    inv.set_item(SLOT_SHOP, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[]).await)).await;
    show(st, p, View::Licenses { back: Box::new(back) }, gui, inv).await;
}

async fn license_confirm(st: &mut State, p: &Player, tier: u32, back: View) {
    let Some(t) = st.cfg.tier(tier) else { return licenses(st, p, back).await };
    let (gui, inv) = open_window("&8Confirmar licenca", false).await;
    inv.set_item(SLOT_YES, Some(c::game::button("minecraft:lime_concrete", &format!("&aConfirmar: {}", money(t.price)), &[format!("&f+{} anuncios (total {}) por {} dias", tier, st.cfg.free_listings.saturating_add(tier), st.cfg.license_days)]).await)).await;
    inv.set_item(18, Some(c::game::button("minecraft:arrow", "&eVoltar", &[]).await)).await;
    inv.set_item(26, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[]).await)).await;
    show(st, p, View::LicenseConfirm { tier, back: Box::new(back) }, gui, inv).await;
}

async fn restore(st: &mut State, p: &Player, view: View) {
    match view {
        View::Kinds { page, .. } => kinds(st, p, page).await,
        View::Offers { name, page, .. } => offers(st, p, &name, page).await,
        View::Confirm { listing, quantity, name, page } => confirm(st, p, listing, quantity, &name, page).await,
        View::CancelConfirm { id, back } => cancel_confirm(st, p, id, *back).await,
        View::Mine { back, .. } => mine(st, p, *back).await,
        View::Box { back } => boxed(st, p, *back).await,
        View::Licenses { back } => licenses(st, p, *back).await,
        View::LicenseConfirm { tier, back } => license_confirm(st, p, tier, *back).await,
        View::SellPick { back, .. } => sell_pick(st, p, *back).await,
        View::SellSetup { item, quantity, unit, back } => sell_setup(st, p, item, quantity, unit, *back).await,
    }
}

/// Matching components are grouped; one listing never exceeds the item's vanilla stack limit.
async fn carried(p: &Player, item: &str) -> (u32, u8) {
    let mut total = 0u32;
    let mut max = 0;
    for slot in 0u8..36 {
        if let Some(stack) = held(p, slot).await
            && c::item_text(&stack, MAX_ITEM).await.as_deref() == Some(item) {
            total += u32::from(stack.get_count().await);
            max = stack.get_max_count().await.min(64);
        }
    }
    (total, max)
}

async fn sell_pick(st: &mut State, p: &Player, back: View) {
    let (gui, inv) = open_window("&8Escolha o item para vender", true).await;
    let mut items: Vec<String> = Vec::new();
    for slot in 0u8..36 {
        let Some(stack) = held(p, slot).await else { continue };
        let Some(text) = c::item_text(&stack, MAX_ITEM).await else { continue };
        if text.ends_with("|!") || items.contains(&text) { continue; }
        let (total, _) = carried(p, &text).await;
        let Some(icon) = stack_of(&text, stack.get_count().await).await else { continue };
        icon.add_lore(c::game::upright(&format!("&7Voce tem {total}; clique para vender"))).await;
        inv.set_item(items.len() as u32, Some(icon)).await;
        items.push(text);
    }
    inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eVoltar", &[]).await)).await;
    inv.set_item(SLOT_SHOP, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[]).await)).await;
    show(st, p, View::SellPick { items, back: Box::new(back) }, gui, inv).await;
}

async fn sell_setup(st: &mut State, p: &Player, item: String, quantity: u8, unit: f64, back: View) {
    let (total, max) = carried(p, &item).await;
    if total == 0 || max == 0 { c::tell(p, &msg("&cVoce nao tem mais esse item")); return sell_pick(st, p, back).await; }
    let cap = total.min(u32::from(max)) as u8;
    let quantity = quantity.clamp(1, cap);
    let range = st.cfg.range(&item);
    let Some((lo, hi)) = range.cent_bounds() else { c::tell(p, &msg("&cA faixa desse item nao tem preco em centavos; avise a staff")); return sell_pick(st, p, back).await; };
    let unit = defs::round2(unit).clamp(lo, hi);
    let cheapest = st.book.of_kind(defs::kind(&item)).first().map(|l| money(l.unit())).unwrap_or_else(|| "nenhuma oferta".into());
    let me = c::game::key(p);
    let used = st.book.listings.iter().filter(|l| l.seller == me).count();
    let limit = st.book.limit(&st.cfg, &me, c::now_secs()) as usize;
    let (gui, inv) = open_window("&8Preparar anuncio", true).await;
    for (slot, delta) in [-100.0, -10.0, -1.0, -0.1, 0.1, 1.0, 10.0, 100.0].iter().enumerate() {
        inv.set_item(slot as u32, Some(c::game::button("minecraft:gold_nugget", &format!("&e{delta:+} pilas por unidade"), &[]).await)).await;
    }
    for (idx, n) in [1u8, 8, 16, 32, 64, cap].iter().enumerate() {
        let label = if idx == 5 { format!("&fPilha cheia: {} unidade(s)", cap) } else { format!("&f{} unidade(s)", (*n).min(cap)) };
        inv.set_item((9 + idx) as u32, Some(c::game::button("minecraft:paper", &label, &[]).await)).await;
    }
    inv.set_item(15, Some(c::game::button("minecraft:lime_dye", "&a+1 unidade", &[]).await)).await;
    inv.set_item(16, Some(c::game::button("minecraft:gray_dye", "&7-1 unidade", &[]).await)).await;
    inv.set_item(22, Some(c::game::button("minecraft:book", "&fSeu anuncio", &[format!("&7Quantidade: {quantity} (voce tem {total}; maximo {max} por anuncio)"), format!("&7Unidade: {} | Total: {}", money(unit), money(unit * f64::from(quantity))), format!("&7Faixa: {} a {}", money(range.min), money(range.max)), format!("&7Menor oferta: {cheapest}"), format!("&7Vagas restantes: {}", limit.saturating_sub(used))]).await)).await;
    inv.set_item(31, Some(c::game::button("minecraft:lime_concrete", "&aConfirmar anuncio", &[]).await)).await;
    inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eEscolher outro item", &[]).await)).await;
    inv.set_item(SLOT_SHOP, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[]).await)).await;
    show(st, p, View::SellSetup { item, quantity, unit, back: Box::new(back) }, gui, inv).await;
}

// ---- deals ---------------------------------------------------------------------------

async fn buy(st: &mut State, server: &Server, p: &Player, expected: &defs::Listing, quantity: u8) {
    let id = expected.id;
    let me = c::game::key(p);
    let Some(l) = st.book.listings.iter().find(|l| l.id == id).cloned() else {
        c::tell(p, &msg("&cAlguem ja comprou esse"));
        return;
    };
    if l.ends <= c::now_secs() {
        c::tell(p, &msg("&cEsse anuncio ja venceu"));
        return;
    }
    if !l.may_buy(&me) {
        c::tell(p, &msg("&cEsse anuncio e seu (cancele em Meus anuncios)"));
        return;
    }
    let Some((price, remainder)) = l.quote(expected, quantity, c::now_secs()) else {
        c::tell(p, &msg("&cOferta mudou ou nao permite essa quantidade; abra de novo"));
        return;
    };
    if c::game::empty_slots(p).await == 0 {
        c::tell(p, &msg("&cInventario cheio: abra espaco antes"));
        return;
    }
    let Some(stack) = stack_of(&l.item, quantity).await else {
        c::tell(p, &msg("&cEsse item nao existe mais neste servidor"));
        return;
    };
    match c::game::money::withdraw(&p.get_name(), price).await {
        Some(Ok(_)) => {}
        Some(Err(have)) => {
            c::tell(p, &msg(&format!("&cPilas insuficientes (voce tem {})", money(have))));
            return;
        }
        None => {
            c::tell(p, &msg("&cO sistema de pilas nao respondeu: tente de novo"));
            return;
        }
    }
    st.book.take(id);
    if quantity < l.count {
        let mut remaining = l.clone();
        remaining.count -= quantity;
        remaining.price = remainder;
        st.book.listings.push(remaining);
    }
    if !save(st) {
        st.book.take(id);
        st.book.listings.push(l.clone());
        if c::game::money::deposit(&p.get_name(), price).await.is_none() {
            st.book.owe(&me, &p.get_name(), price);
            save(st);
        }
        c::log_info(&format!("market reembolso pendente comprador={} id={} preco={}", p.get_name(), id, price));
        c::tell(p, &msg("&cCompra cancelada: erro ao salvar. Avise a staff se o saldo nao voltar"));
        return;
    }
    if c::game::online(server, &me).is_none() || !c::game::give_stack(p, stack).await {
        st.book.take(id);
        st.book.listings.push(l.clone());
        save(st);
        if c::game::money::deposit(&p.get_name(), price).await.is_none() {
            st.book.owe(&me, &p.get_name(), price);
            save(st);
        }
        c::tell(p, &msg("&cInventario cheio: compra cancelada e valor devolvido"));
        return;
    }
    c::log_info(&format!("market compra id={} vendedor={} comprador={} item={} quantidade={} preco={}", l.id, l.seller_name, p.get_name(), defs::name(&l.item), quantity, price));
    if c::game::money::deposit(&l.seller_name, price).await.is_none() {
        st.book.owe(&l.seller, &l.seller_name, price);
    }
    st.book.sales += 1;
    let seller = c::game::online(server, &l.seller);
    if seller.is_none() {
        st.book.notices.entry(l.seller.clone()).or_default().push(format!("&aEnquanto voce estava fora: vendeu {}x {} por {}", quantity, defs::display_name(&l.item), money(price)));
    }
    save(st);
    c::tell(p, &msg(&format!("&aComprado por {}", money(price))));
    if let Some(seller) = seller {
        c::tell(&seller, &msg(&format!("&a{} comprou seu anuncio: voce recebeu {}", p.get_name(), money(price))));
    }
}

/// Cancel only after the stack can be reconstructed; keep a recoverable record on delivery failure.
async fn cancel_listing(st: &mut State, p: &Player, id: u64) {
    let me = c::game::key(p);
    let Some(l) = st.book.listings.iter().find(|l| l.id == id && l.seller == me).cloned() else { return };
    let Some(stack) = stack_of(&l.item, l.count).await else { c::tell(p, &msg("&cEsse item nao existe mais neste servidor; avise a staff")); return };
    if c::game::empty_slots(p).await == 0 { c::tell(p, &msg("&cInventario cheio: abra espaco antes")); return; }
    st.book.take(l.id);
    if !save(st) { st.book.listings.push(l); c::tell(p, &msg("&cNao foi possivel salvar; tente de novo")); return; }
    if !c::game::give_stack(p, stack).await {
        st.book.boxes.entry(me.clone()).or_default().push(Boxed { item: l.item.clone(), count: l.count });
        if !save(st) {
            if let Some(items) = st.book.boxes.get_mut(&me) { items.pop(); if items.is_empty() { st.book.boxes.remove(&me); } }
            c::log_info(&format!("market recuperacao pendente tipo=cancelamento id={} jogador={} item={} quantidade={} preco={}", l.id, p.get_name(), l.item, l.count, l.price));
            st.book.listings.push(l);
            c::tell(p, &msg("&cFalha ao salvar a devolucao; avise a staff"));
        } else {
            c::tell(p, &msg("&cInventario cheio: item guardado em Devolvidos"));
        }
        return;
    }
    c::log_info(&format!("market cancelamento id={} vendedor={} item={} quantidade={} preco={}", l.id, l.seller_name, defs::name(&l.item), l.count, l.price));
}

async fn click(st: &mut State, server: &Server, p: &Player, slot: i16) {
    let me = c::game::key(p);
    if !ui().wins.contains_key(&me) { return }
    let Some(view) = st.views.get(&me).cloned() else { return };
    let slot = u32::try_from(slot).unwrap_or(u32::MAX);
    let small = matches!(view, View::Confirm { .. } | View::CancelConfirm { .. } | View::LicenseConfirm { .. });
    if slot == (if small { 26 } else { SLOT_SHOP }) || (slot == SLOT_BACK && matches!(view, View::Kinds { .. })) {
        st.views.remove(&me);
        ui().wins.remove(&me);
        server.execute_command(format!("shop {}", p.get_name()), ServerSender::Console).await;
        return;
    }
    let previous = view.clone();
    match view {
        View::Kinds { page, names } => match slot {
            SLOT_PREV if page > 0 => kinds(st, p, page - 1).await,
            SLOT_NEXT => kinds(st, p, page + 1).await,
            SLOT_MINE => mine(st, p, previous).await,
            SLOT_BOX => boxed(st, p, previous).await,
            SLOT_LICENSE => licenses(st, p, previous).await,
            SLOT_SELL => sell_pick(st, p, previous).await,
            s if (s as usize) < names.len() => offers(st, p, &names[s as usize], 0).await,
            _ => {}
        },
        View::Offers { name, page, ids } => match slot {
            SLOT_PREV if page == 0 => { let parent = st.book.kinds().iter().position(|k| k.name == name).unwrap_or(0) / PER_PAGE; kinds(st, p, parent).await },
            SLOT_PREV => offers(st, p, &name, page - 1).await,
            SLOT_NEXT => offers(st, p, &name, page + 1).await,
            SLOT_MINE => mine(st, p, previous).await,
            SLOT_BOX => boxed(st, p, previous).await,
            SLOT_LICENSE => licenses(st, p, previous).await,
            SLOT_SELL => sell_pick(st, p, previous).await,
            SLOT_BACK => { let parent = st.book.kinds().iter().position(|k| k.name == name).unwrap_or(0) / PER_PAGE; kinds(st, p, parent).await },
            s if (s as usize) < ids.len() => {
                if let Some(l) = st.book.listings.iter().find(|l| l.id == ids[s as usize]).cloned() {
                    if l.may_buy(&me) { let count = l.count; confirm(st, p, l, count, &name, page).await; }
                    else { cancel_confirm(st, p, l.id, previous).await; }
                }
            },
            _ => {}
        },
        View::Confirm { listing, quantity, name, page } => match slot {
            SLOT_YES => { buy(st, server, p, &listing, quantity).await; offers(st, p, &name, page).await; }
            SLOT_NO | 18 => offers(st, p, &name, page).await,
            0..=4 => { let choices = [1, 8, 16, 32, listing.count]; let n = choices[slot as usize].min(listing.count); confirm(st, p, listing, n, &name, page).await; }
            5 => { let n = quantity.saturating_add(1).min(listing.count); confirm(st, p, listing, n, &name, page).await; }
            6 => { let n = quantity.saturating_sub(1).max(1); confirm(st, p, listing, n, &name, page).await; }
            _ => {}
        },
        View::CancelConfirm { id, back } => match slot {
            SLOT_YES => { cancel_listing(st, p, id).await; restore(st, p, *back).await; }
            SLOT_NO | 18 => restore(st, p, *back).await,
            _ => {}
        },
        View::Mine { ids, back } => match slot {
            SLOT_PREV => restore(st, p, *back).await,
            SLOT_LICENSE => licenses(st, p, previous).await,
            SLOT_SELL => sell_pick(st, p, previous).await,
            s if (s as usize) < ids.len() => cancel_confirm(st, p, ids[s as usize], previous).await,
            _ => {}
        },
        View::SellPick { items, back } => match slot {
            SLOT_PREV => restore(st, p, *back).await,
            s if (s as usize) < items.len() => {
                let item = items[s as usize].clone();
                let suggestion = st.cfg.suggestion(&st.book, &item);
                sell_setup(st, p, item, 1, suggestion, *back).await;
            }
            _ => {}
        },
        View::SellSetup { item, quantity, unit, back } => match slot {
            SLOT_PREV => sell_pick(st, p, *back).await,
            0..=7 => { let delta = [-100.0, -10.0, -1.0, -0.1, 0.1, 1.0, 10.0, 100.0][slot as usize]; sell_setup(st, p, item, quantity, unit + delta, *back).await; }
            9..=14 => { let (total, max) = carried(p, &item).await; let cap = total.min(u32::from(max)) as u8; let n = [1, 8, 16, 32, 64, cap][(slot - 9) as usize].min(cap); sell_setup(st, p, item, n, unit, *back).await; }
            15 => sell_setup(st, p, item, quantity.saturating_add(1), unit, *back).await,
            16 => sell_setup(st, p, item, quantity.saturating_sub(1).max(1), unit, *back).await,
            31 => { let result = sell_item(st, p, unit, Some(quantity), Some(item)).await; c::tell(p, &result); restore(st, p, *back).await; }
            _ => {}
        },
        View::Box { back } => match slot {
            SLOT_PREV => restore(st, p, *back).await,
            s if (s as usize) < PER_PAGE => {
                if let Some(b) = st.book.boxes.get(&me).and_then(|v| v.get(s as usize)).cloned() {
                    let Some(stack) = stack_of(&b.item, b.count).await else { c::tell(p, &msg("&cEsse item nao existe mais neste servidor; avise a staff")); return; };
                    if c::game::empty_slots(p).await == 0 {
                        c::tell(p, &msg("&cInventario cheio: abra espaco antes"));
                        return;
                    }
                    if let Some(v) = st.book.boxes.get_mut(&me) {
                        v.remove(s as usize);
                        if v.is_empty() {
                            st.book.boxes.remove(&me);
                        }
                    }
                    if !save(st) {
                        st.book.boxes.entry(me.clone()).or_default().insert(s as usize, b);
                        c::tell(p, &msg("&cNao foi possivel salvar; tente de novo"));
                        return;
                    }
                    if !c::game::give_stack(p, stack).await {
                        st.book.boxes.entry(me.clone()).or_default().insert(s as usize, b.clone());
                        if !save(st) {
                            c::log_info(&format!("market recuperacao pendente tipo=devolvido jogador={} item={} quantidade={}", p.get_name(), b.item, b.count));
                            c::tell(p, &msg("&cFalha ao salvar a devolucao; avise a staff"));
                        } else {
                            c::tell(p, &msg("&cInventario cheio: item mantido em Devolvidos"));
                        }
                    } else {
                        c::log_info(&format!("market devolvido jogador={} item={} quantidade={}", p.get_name(), defs::name(&b.item), b.count));
                    }
                }
                boxed(st, p, *back).await;
            }
            _ => {}
        },
        View::Licenses { back } => match slot {
            SLOT_PREV => restore(st, p, *back).await,
            10 | 12 | 14 => {
                if let Some(t) = st.cfg.licenses.get(((slot - 10) / 2) as usize).copied() {
                    license_confirm(st, p, t.listings, *back).await;
                }
            }
            _ => {}
        },
        View::LicenseConfirm { tier, back } => match slot {
            18 => licenses(st, p, *back).await,
            SLOT_YES => { license(st, server, &p.get_name(), Some(tier), true).await; licenses(st, p, *back).await; }
            _ => {}
        },
    }
}

async fn sell(st: &mut State, p: &Player, unit: f64, count: Option<u8>) -> String {
    sell_item(st, p, unit, count, None).await
}

/// Both entry points validate and remove the exact same item record; the command uses only the held slot.
async fn sell_item(st: &mut State, p: &Player, unit: f64, count: Option<u8>, chosen: Option<String>) -> String {
    let me = c::game::key(p);
    if (unit - defs::round2(unit)).abs() > 0.000_000_1 { return msg("&cUse no maximo duas casas decimais no preco por unidade"); }
    let selected = p.get_selected_slot();
    let gui = chosen.is_some();
    let text = match chosen {
        Some(t) => Some(t),
        None => match held(p, selected).await {
            Some(s) => c::item_text(&s, MAX_ITEM).await,
            None => None,
        },
    };
    match defs::may_list(&st.cfg, &st.book, &me, text.as_deref(), unit, c::now_secs()) {
        Ok(()) => {}
        Err(Refusal::Price(r)) => return msg(&format!("&cO preco por unidade desse item vai de {} a {}", money(r.min), money(r.max))),
        Err(Refusal::NoItem) => return msg("&cSegure na mao o item que vai vender"),
        Err(Refusal::TooBig) => return msg("&cEsse item tem dados demais para o mercado"),
        Err(Refusal::TooMany(n)) => return msg(&format!("&cVoce ja tem {n} anuncio(s), o seu limite. Cancele um em &f/market meus &cou compre uma licenca na tela do &f/mercado")),
    }
    let Some(text) = text else { return String::new() };
    let mut found = Vec::new();
    for slot in 0u8..36 {
        if !gui && slot != selected { continue; }
        if let Some(stack) = held(p, slot).await
            && c::item_text(&stack, MAX_ITEM).await.as_deref() == Some(&text) {
            found.push((slot, stack));
        }
    }
    let Some((_, first)) = found.first() else { return msg("&cO item mudou: escolha novamente") };
    let mut have = 0u32;
    for (_, s) in &found { have += u32::from(s.get_count().await); }
    let max = u32::from(first.get_max_count().await.min(64));
    let n = count.map(u32::from).unwrap_or(have).min(have).min(max);
    if n == 0 || (gui && Some(n as u8) != count) { return msg("&cQuantidade mudou: escolha novamente"); }
    // The player keeps playing during the awaits: each slot is read again right before it is
    // emptied, and anything different puts back what was taken and lists nothing.
    let mut originals: Vec<(u8, ItemStack)> = Vec::new();
    let mut left = n;
    for (slot, seen) in found {
        if left == 0 { break; }
        let had = seen.get_count().await;
        let copy = stack_of(&text, had).await;
        let now = held(p, slot).await;
        let same = match &now {
            Some(s) => s.get_count().await == had && c::item_text(s, MAX_ITEM).await.as_deref() == Some(&text),
            None => false,
        };
        let (Some(copy), Some(stack), true) = (copy, now, same) else {
            for (slot, original) in originals { p.set_inventory_item(slot, Some(original)).await; }
            return msg("&cO item mudou: escolha novamente");
        };
        let take = left.min(u32::from(had));
        let remaining = u32::from(had) - take;
        if remaining == 0 { p.set_inventory_item(slot, None).await; }
        else { stack.set_count(remaining as u8).await; p.set_inventory_item(slot, Some(stack)).await; }
        originals.push((slot, copy));
        left -= take;
    }
    let id = st.book.add(&st.cfg, &me, &p.get_name(), text.clone(), n as u8, unit, c::now_secs());
    if !save(st) {
        st.book.take(id);
        for (slot, original) in originals { p.set_inventory_item(slot, Some(original)).await; }
        return msg("&cNao foi possivel salvar: os itens voltaram ao inventario");
    }
    c::log_info(&format!("market venda id={} vendedor={} item={} quantidade={} preco={}", id, p.get_name(), defs::name(&text), n, unit * f64::from(n)));
    let total = st.book.listings.iter().find(|l| l.id == id).map_or(0.0, |l| l.price);
    msg(&format!("&aAnunciado (#{id}): {n} por {} ({} a unidade). Sem taxa: voce recebe tudo", money(total), money(unit)))
}

/// `/market licenca <jogador> <anuncios> [confirmar]`, from the console (the `/shop` runs it):
/// without `confirmar` it says what it costs, with it the player pays and gets it.
async fn license(st: &mut State, server: &Server, name: &str, listings: Option<u32>, buy: bool) -> Vec<String> {
    let Some(p) = server.get_player_by_name(name) else { return vec![msg("&cJogador nao esta online")] };
    let Some(tier) = listings.and_then(|n| st.cfg.tier(n)) else {
        let on_sale: Vec<String> = st.cfg.licenses.iter().map(|t| format!("+{} anuncios, total {} ({})", t.listings, st.cfg.free_listings.saturating_add(t.listings), money(t.price))).collect();
        return vec![msg(&format!("&f/market licenca <jogador> <anuncios> [confirmar] &7- a venda: {}", on_sale.join(", ")))];
    };
    let me = c::game::key(&p);
    let now = c::now_secs();
    let current = st.book.licenses.get(&me).filter(|l| l.until > now).copied();
    let what = match current {
        Some(l) if l.listings == tier.listings => format!("mais {} dias na sua licenca de +{} anuncios (total {})", st.cfg.license_days, tier.listings, st.cfg.free_listings.saturating_add(tier.listings)),
        Some(l) => format!("licenca de +{} anuncios (total {}) por {} dias, no lugar da de +{} (que vale mais {})", tier.listings, st.cfg.free_listings.saturating_add(tier.listings), st.cfg.license_days, l.listings, left(l.until - now)),
        None => format!("licenca de +{} anuncios (total {}) no mercado por {} dias", tier.listings, st.cfg.free_listings.saturating_add(tier.listings), st.cfg.license_days),
    };
    if !buy {
        c::tell(&p, &msg(&format!("&f{what}: &a{}&f. &fAbra Licenca no mercado para confirmar", money(tier.price))));
        return Vec::new();
    }
    match c::game::money::withdraw(&p.get_name(), tier.price).await {
        Some(Ok(_)) => {}
        Some(Err(have)) => {
            c::tell(&p, &msg(&format!("&cPilas insuficientes: custa {} e voce tem {}", money(tier.price), money(have))));
            return Vec::new();
        }
        None => {
            c::tell(&p, &msg("&cO sistema de pilas nao respondeu: tente de novo"));
            return Vec::new();
        }
    }
    let Some(lic) = st.book.grant(&st.cfg, &me, tier.listings, now) else { return Vec::new() };
    if !save(st) {
        match current {
            Some(old) => { st.book.licenses.insert(me.clone(), old); }
            None => { st.book.licenses.remove(&me); }
        }
        if c::game::money::deposit(&p.get_name(), tier.price).await.is_none() {
            st.book.owe(&me, &p.get_name(), tier.price);
            save(st);
        }
        c::log_info(&format!("market licenca erro ao salvar jogador={} anuncios={} preco={}", p.get_name(), tier.listings, tier.price));
        c::tell(&p, &msg("&cLicenca cancelada: erro ao salvar. Avise a staff se o saldo nao voltar"));
        return Vec::new();
    }
    c::tell(&p, &msg(&format!("&aComprado: {what}. Seu limite agora e {} anuncios; vale ate daqui a {}", st.cfg.free_listings.saturating_add(lic.listings), left(lic.until - now))));
    c::log_info(&format!("license {} for {} until {}", tier.listings, p.get_name(), lic.until));
    Vec::new()
}

async fn on_tick(server: Server) {
    // A job still waiting on the server: the queue stays for the next tick
    let Some(mut st) = take(&STATE) else { return };
    st.tick += 1;
    let acts = std::mem::take(&mut ui().acts);
    for a in acts {
        let Some(p) = c::game::online(&server, a.player()) else { continue };
        match a {
            Act::Click { slot, .. } => click(&mut st, &server, &p, slot).await,
            Act::Open { .. } => kinds(&mut st, &p, 0).await,
            Act::Join { player } => {
                if let Some(lines) = st.book.notices.remove(&player) {
                    if save(&st) { for line in lines { c::tell(&p, &msg(&line)); } }
                    else { st.book.notices.insert(player, lines); }
                }
            }
        }
    }
    if st.tick % 1200 == 0 {
        let before: Vec<(String, usize)> = st.book.boxes.iter().map(|(k, v)| (k.clone(), v.len())).collect();
        let licenses = st.book.licenses.len();
        if st.book.expire(c::now_secs()) > 0 || st.book.licenses.len() != licenses {
            for (k, v) in &st.book.boxes {
                let was = before.iter().find(|(b, _)| b == k).map_or(0, |(_, n)| *n);
                if v.len() > was
                    && let Some(p) = c::game::online(&server, k)
                {
                    c::tell(&p, &msg("&7Um anuncio venceu sem vender: pegue de volta em &f/market caixa"));
                }
            }
            save(&st);
        }
        let owed: Vec<(String, String, f64)> = st.book.owed.iter().map(|(k, (n, a))| (k.clone(), n.clone(), *a)).collect();
        for (k, name, amount) in owed {
            if c::game::money::deposit(&name, amount).await.is_some() {
                st.book.owed.remove(&k);
                save(&st);
            }
        }
    }
}

// ---- events ------------------------------------------------------------------------

struct OnClick;
impl EventHandler<InventoryClickEvent> for OnClick {
    async fn handle(&self, _server: Server, ev: EventRef<'_, InventoryClickEvent>) {
        let Ok(mut e) = ev.get() else { return };
        if e.window_type.is_none() {
            return;
        }
        let me = c::game::key(&e.player);
        {
            let mut ui = ui();
            if !ui.wins.contains_key(&me) {
                return;
            }
            // Next tick: opening the next window from inside the click would close it again
            if !ui.acts.iter().any(|a| a.player() == me) {
                ui.acts.push(Act::Click { player: me, slot: e.raw_slot });
            }
        }
        e.cancelled = true;
        let _ = ev.set(e);
    }
}

struct OnClose;
impl EventHandler<InventoryCloseEvent> for OnClose {
    async fn handle(&self, _server: Server, ev: EventRef<'_, InventoryCloseEvent>) {
        let Ok(e) = ev.get() else { return };
        let me = c::game::key(&e.player);
        let inv = {
            let mut ui = ui();
            // A window we just opened in its place is not closed by the close of the old one
            if ui.opening.as_ref() == Some(&me) || ui.acts.iter().any(|a| a.player() == me) {
                return;
            }
            ui.wins.remove(&me)
        };
        if let Some(inv) = inv {
            inv.clear().await;
        }
    }
}

struct OnJoin;
impl EventHandler<PlayerJoinEvent> for OnJoin {
    async fn handle(&self, _server: Server, ev: EventRef<'_, PlayerJoinEvent>) {
        let Ok(e) = ev.get() else { return };
        let me = c::game::key(&e.player);
        let mut ui = ui();
        // A window of an earlier session, when its close and leave were missed
        ui.wins.remove(&me);
        ui.acts.push(Act::Join { player: me });
    }
}

struct OnLeave;
impl EventHandler<PlayerLeaveEvent> for OnLeave {
    async fn handle(&self, _server: Server, ev: EventRef<'_, PlayerLeaveEvent>) {
        let Ok(e) = ev.get() else { return };
        ui().wins.remove(&c::game::key(&e.player));
    }
}

// ---- commands ----------------------------------------------------------------------

async fn run(st: &mut State, server: &Server, sender: &CommandSender, admin: bool, w: &[String]) -> Vec<String> {
    let me = c::sender_player(sender);
    let in_game = || vec![msg("&cSo dentro do jogo")];
    match w.first().map(|s| s.to_ascii_lowercase()).as_deref() {
        None => {
            let Some(p) = me else { return in_game() };
            kinds(st, &p, 0).await;
            Vec::new()
        }
        Some("vender" | "sell") => {
            let Some(p) = me else { return in_game() };
            let Some(unit) = w.get(1).and_then(|x| x.replace(',', ".").parse::<f64>().ok()) else { return vec![msg("&f/market vender <preco por unidade> [quantidade] &7- com o item na mao")] };
            let count = w.get(2).and_then(|n| n.parse::<u8>().ok());
            vec![sell(st, &p, unit, count).await]
        }
        Some("meus" | "mine") => {
            let Some(p) = me else { return in_game() };
            mine(st, &p, View::Kinds { page: 0, names: Vec::new() }).await;
            Vec::new()
        }
        Some("caixa" | "box") => {
            let Some(p) = me else { return in_game() };
            boxed(st, &p, View::Kinds { page: 0, names: Vec::new() }).await;
            Vec::new()
        }
        Some("info") => {
            let mut out = vec![msg(&format!("&f{} anuncio(s) no ar, {} venda(s) ate hoje. Sem taxa sobre as vendas", st.book.listings.len(), st.book.sales))];
            if let Some(p) = &me {
                out.push(msg(&license_line(st, &c::game::key(p))));
            }
            out
        }
        Some("licenca") if admin => {
            let Some(name) = w.get(1) else { return license(st, server, "", None, false).await };
            let buy = w.iter().any(|x| x.eq_ignore_ascii_case("confirmar"));
            license(st, server, name, w.get(2).and_then(|n| n.parse().ok()), buy).await
        }
        Some("recarregar" | "reload") if admin => {
            st.cfg = c::load_config::<Config>("config.toml").cleaned();
            vec![msg("&aConfiguracao lida de novo")]
        }
        Some("remover" | "remove") if admin => {
            let Some(id) = w.get(1).and_then(|n| n.trim_start_matches('#').parse::<u64>().ok()) else { return vec![msg("&f/market remover <numero>")] };
            match st.book.take(id) {
                Some(l) => {
                    st.book.boxes.entry(l.seller.clone()).or_default().push(Boxed { item: l.item, count: l.count });
                    save(st);
                    vec![msg("&aRetirado: o item foi para os devolvidos do vendedor")]
                }
                None => vec![msg("&cNao existe esse anuncio")],
            }
        }
        Some("version") => vec![format!("Market {VERSION}")],
        _ => {
            let mut out = vec![msg("&f/market &7abre o mercado &7| &fvender <preco por unidade> [quantidade] &7| &fmeus &7| &fcaixa &7| &finfo")];
            if admin {
                out.push(msg("&f/market remover <numero> &7| &flicenca <jogador> <anuncios> [confirmar] &7| &fabrir <jogador> &7| &frecarregar"));
            }
            out
        }
    }
}

struct Cmd;
impl CommandHandler for Cmd {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let w = c::words(&args, "args");
        let admin = c::has_perm(&sender, &format!("{NS}:admin")).await;
        // `abrir` comes from the /shop, maybe while this plugin waits on that very command:
        // it only queues and needs no state
        let lines = if admin && w.first().is_some_and(|x| x.eq_ignore_ascii_case("abrir")) {
            match w.get(1).and_then(|n| server.get_player_by_name(n)) {
                Some(p) => { ui().acts.push(Act::Open { player: c::game::key(&p) }); Vec::new() }
                None => vec![msg("&cJogador nao esta online")],
            }
        } else {
            match take(&STATE) {
                Some(mut st) => run(&mut st, &server, &sender, admin, &w).await,
                None => vec![msg("&cO mercado esta ocupado: tente de novo")],
            }
        };
        for line in lines {
            c::reply(&sender, &line);
        }
        Ok(1)
    }
}

// ---- the plugin ------------------------------------------------------------------

struct Market;

impl Plugin for Market {
    fn new() -> Self {
        Market
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: NS.into(),
            version: VERSION.into(),
            authors: vec!["MCSV".into()],
            description: "A market where players sell items to each other".into(),
            dependencies: vec![],
            permissions: vec![FS_READ_DATA.into(), FS_WRITE_DATA.into()],
        }
    }

    async fn on_load(&self, context: Context) -> Result<(), String> {
        c::init_data_dir(context.get_data_folder());
        let _ = context.register_permission(&Permission { node: format!("{NS}:use"), description: "Buy and sell on the market".into(), default: PermissionDefault::Allow, children: vec![] });
        let _ = context.register_permission(&Permission { node: format!("{NS}:admin"), description: "Take listings down, sell licenses".into(), default: PermissionDefault::Op(PermissionLevel::Two), children: vec![] });
        let cfg = c::load_config::<Config>("config.toml").cleaned();
        let book: Book = c::load_json(FILE).unwrap_or_default();
        c::log_info(&format!("{} listing(s), {} sale(s) so far", book.listings.len(), book.sales));
        *STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(State { cfg, book, views: HashMap::new(), tick: 0 });
        let cmd = Command::new(&[NS.to_owned(), "mercado".to_owned()], "Mercado").execute(Cmd).then(CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(Cmd));
        context.register_command(cmd, format!("{NS}:use")).await;
        context.register_event_handler(OnClick, EventPriority::Normal, true);
        context.register_event_handler(OnClose, EventPriority::Normal, false);
        context.register_event_handler(OnJoin, EventPriority::Normal, false);
        context.register_event_handler(OnLeave, EventPriority::Normal, false);
        schedule_repeating_task(1, 1, on_tick);
        c::mark_running(VERSION);
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<(), String> {
        c::mark_stopped();
        let wins = std::mem::take(&mut ui().wins);
        for inv in wins.into_values() {
            inv.clear().await;
        }
        // A job still running saved its own changes as it made them
        if let Some(st) = take(&STATE) {
            save(&st);
        }
        Ok(())
    }
}

register_plugin!(Market);
