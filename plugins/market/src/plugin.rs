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
use std::collections::HashMap;
use std::sync::Mutex;

use mcsv_common as c;
use pumpkin_plugin_api::command::{ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::common::Hand;
use pumpkin_plugin_api::events::{EventHandler, EventPriority, FromIntoEvent, InventoryClickEvent, InventoryCloseEvent, PlayerJoinEvent, PlayerLeaveEvent};
use pumpkin_plugin_api::gui::Gui;
use pumpkin_plugin_api::inventory::Inventory;
use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
use pumpkin_plugin_api::permissions::{FS_READ_DATA, FS_WRITE_DATA};
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::scheduler::SchedulerExt;
use pumpkin_plugin_api::screens_wit::Screen;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::server::CommandSender as ServerSender;
use pumpkin_plugin_api::{Context, ItemStack, Plugin, PluginMetadata, Server, register_plugin};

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
const SLOT_NEXT: u32 = 53;
const SLOT_YES: u32 = 11;
const SLOT_ITEM: u32 = 13;
const SLOT_NO: u32 = 15;

#[derive(Clone)]
enum View {
    Kinds { page: usize, names: Vec<String> },
    Offers { name: String, page: usize, ids: Vec<u64> },
    Confirm { listing: defs::Listing, quantity: u8, name: String, page: usize },
    CancelConfirm { id: u64, name: String, page: usize },
    Mine { ids: Vec<u64>, back: Box<View> },
    Box { back: Box<View> },
    Licenses { back: Box<View> },
    LicenseConfirm { tier: u32, back: Box<View> },
}

struct Win {
    view: View,
    inv: Inventory,
}

enum Act {
    Click { player: String, slot: i16 },
    /// `/market abrir <jogador>` from the `/shop`: opened next tick, after the shop's window closed.
    Open { player: String },
}

impl Act {
    fn player(&self) -> &str {
        match self {
            Act::Click { player, .. } | Act::Open { player } => player,
        }
    }
}

struct State {
    cfg: Config,
    book: Book,
    wins: HashMap<String, Win>,
    acts: Vec<Act>,
    tick: u64,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn try_lock() -> Option<std::sync::MutexGuard<'static, Option<State>>> {
    match STATE.try_lock() {
        Ok(g) => Some(g),
        Err(std::sync::TryLockError::Poisoned(e)) => Some(e.into_inner()),
        Err(std::sync::TryLockError::WouldBlock) => None,
    }
}

fn msg(text: &str) -> String {
    format!("{P}{text}")
}

fn save(st: &State) -> bool {
    let ok = c::save_json(FILE, &st.book);
    if !ok { c::log_info("could not write market.json"); }
    ok
}

fn stack_of(item: &str, count: u8) -> Option<ItemStack> {
    c::make_stack(&c::items::decode(item), count)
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
        Some(l) => format!("&7Licenca de &f{} &7anuncios, vale mais &f{}", l.listings, left(l.until - now)),
        None => format!("&7Sem licenca: &f{} &7anuncios", st.cfg.free_listings),
    }
}

// ---- windows ------------------------------------------------------------------------

fn open_window(title: &str, rows6: bool) -> (Gui, Inventory) {
    let gui = Gui::new(if rows6 { Screen::Generic9x6 } else { Screen::Generic9x3 }, c::color(title));
    gui.set_allow_grab_items(false);
    gui.set_allow_put_items(false);
    let inv = gui.get_inventory();
    (gui, inv)
}

/// The bottom row every list shows: pages, my listings, my box, my license.
fn bottom(st: &State, inv: &Inventory, me: &str, page: usize, pages: usize) {
    if page > 0 {
        inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eVoltar", &[])));
    }
    if page + 1 < pages {
        inv.set_item(SLOT_NEXT, Some(c::game::button("minecraft:arrow", "&eProxima pagina", &[])));
    }
    inv.set_item(SLOT_SHOP, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[])));
    inv.set_item(SLOT_BACK, Some(c::game::button("minecraft:arrow", "&eVoltar", &[])));
    let mine = st.book.listings.iter().filter(|l| l.seller == me).count();
    let limit = st.book.limit(&st.cfg, me, c::now_secs());
    inv.set_item(SLOT_MINE, Some(c::game::button("minecraft:writable_book", &format!("&fMeus anuncios &7({mine}/{limit})"), &["&7Para vender: segure o item e use".into(), "&f/market vender <preco por unidade> [quantidade]".into()])));
    let boxed = st.book.boxes.get(me).map_or(0, Vec::len);
    inv.set_item(SLOT_BOX, Some(c::game::button("minecraft:chest", &format!("&fDevolvidos &7({boxed})"), &["&7Anuncios que venceram sem vender".into()])));
    inv.set_item(SLOT_LICENSE, Some(c::game::button("minecraft:name_tag", "&fLicenca", &[license_line(st, me)])));
}

fn kinds(st: &mut State, p: &Player, page: usize) {
    let kinds = st.book.kinds();
    let pages = kinds.len().div_ceil(PER_PAGE).max(1);
    let page = page.min(pages - 1);
    let (gui, inv) = open_window(&format!("&8Mercado &7{}/{}", page + 1, pages), true);
    let mut names = Vec::new();
    for (slot, k) in kinds.iter().skip(page * PER_PAGE).take(PER_PAGE).enumerate() {
        let Some(stack) = stack_of(&k.name, 1) else { continue };
        stack.add_lore(c::game::upright(&format!("&fA partir de &a{} &7a unidade", money(k.cheapest))));
        stack.add_lore(c::game::upright(&format!("&7{} anuncio(s), {} unidade(s)", k.listings, k.quantity)));
        stack.add_lore(c::game::upright("&eClique para ver, do mais barato"));
        inv.set_item(slot as u32, Some(stack));
        names.push(k.name.clone());
    }
    let me = c::game::key(p);
    bottom(st, &inv, &me, page, pages);
    st.wins.insert(me, Win { view: View::Kinds { page, names }, inv });
    p.open_gui(gui);
}

fn offers(st: &mut State, p: &Player, name: &str, page: usize) {
    let now = c::now_secs();
    let all: Vec<defs::Listing> = st.book.of_kind(name).into_iter().cloned().collect();
    if all.is_empty() {
        return kinds(st, p, 0);
    }
    let pages = all.len().div_ceil(PER_PAGE).max(1);
    let page = page.min(pages - 1);
    let title = c::color("&8Mercado: ").add_child(item_label(name)).add_child(c::color(&format!(" &7{}/{}", page + 1, pages)));
    let gui = Gui::new(Screen::Generic9x6, title);
    gui.set_allow_grab_items(false);
    gui.set_allow_put_items(false);
    let inv = gui.get_inventory();
    let mut ids = Vec::new();
    let me = c::game::key(p);
    for (slot, l) in all.iter().skip(page * PER_PAGE).take(PER_PAGE).enumerate() {
        let own = !l.may_buy(&me);
        let Some(stack) = (if own { stack_of("gray_stained_glass_pane", 1) } else { stack_of(&l.item, l.count) }) else { continue };
        if own {
            let label = c::game::upright(&format!("&7Seu anuncio: {}x ", l.count)).add_child(item_label(&l.item));
            stack.set_custom_name(Some(label));
        }
        stack.add_lore(c::game::upright("&8----------"));
        stack.add_lore(c::game::upright(&format!("&a{} &7a unidade", money(l.unit()))));
        stack.add_lore(c::game::upright(&format!("&f{} por {}", money(l.price), l.count)));
        stack.add_lore(c::game::upright(&format!("&7Vendedor: {}", l.seller_name)));
        stack.add_lore(c::game::upright(&format!("&7Termina em {}", left(l.ends.saturating_sub(now)))));
        stack.add_lore(c::game::upright(if own { "&7Seu anuncio: voce nao pode comprar" } else { "&eClique para comprar" }));
        if own { stack.add_lore(c::game::upright("&eClique para cancelar")); }
        inv.set_item(slot as u32, Some(stack));
        ids.push(l.id);
    }
    let me = c::game::key(p);
    bottom(st, &inv, &me, page, pages);
    // On the first page, "back" goes to the list of items
    if page == 0 {
        inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eVoltar aos itens", &[])));
    }
    st.wins.insert(me, Win { view: View::Offers { name: name.to_owned(), page, ids }, inv });
    p.open_gui(gui);
}

fn confirm(st: &mut State, p: &Player, listing: defs::Listing, quantity: u8, name: &str, page: usize) {
    let quantity = quantity.clamp(1, listing.count.max(1));
    let (gui, inv) = open_window("&8Confirmar a compra", false);
    if let Some(stack) = stack_of(&listing.item, quantity) { inv.set_item(SLOT_ITEM, Some(stack)); }
    let price = listing.quote(&listing, quantity, c::now_secs());
    let label = price.map_or("&cSomente o lote inteiro".to_owned(), |(price, _)| format!("&aComprar por {}", money(price)));
    inv.set_item(SLOT_YES, Some(c::game::button("minecraft:lime_concrete", &label, &[format!("&7{} unidade(s) de {}", quantity, listing.seller_name)])));
    for (slot, n) in [1u8, 8, 16, 32, listing.count].iter().enumerate() {
        inv.set_item(slot as u32, Some(c::game::button("minecraft:paper", &format!("&e{} unidade(s)", (*n).min(listing.count)), &[])));
    }
    inv.set_item(5, Some(c::game::button("minecraft:lime_dye", "&a+1 unidade", &[])));
    inv.set_item(6, Some(c::game::button("minecraft:gray_dye", "&7-1 unidade", &[])));
    inv.set_item(SLOT_NO, Some(c::game::button("minecraft:red_concrete", "&cCancelar", &[])));
    inv.set_item(18, Some(c::game::button("minecraft:arrow", "&eVoltar", &[])));
    inv.set_item(26, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[])));
    st.wins.insert(c::game::key(p), Win { view: View::Confirm { listing, quantity, name: name.to_owned(), page }, inv });
    p.open_gui(gui);
}

fn cancel_confirm(st: &mut State, p: &Player, id: u64, name: &str, page: usize) {
    let (gui, inv) = open_window("&8Cancelar seu anuncio?", false);
    inv.set_item(SLOT_YES, Some(c::game::button("minecraft:lime_concrete", "&aSim, cancelar", &[])));
    inv.set_item(SLOT_NO, Some(c::game::button("minecraft:red_concrete", "&cNao", &[])));
    inv.set_item(18, Some(c::game::button("minecraft:arrow", "&eVoltar", &[])));
    inv.set_item(26, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[])));
    st.wins.insert(c::game::key(p), Win { view: View::CancelConfirm { id, name: name.to_owned(), page }, inv });
    p.open_gui(gui);
}

fn mine(st: &mut State, p: &Player, back: View) {
    let me = c::game::key(p);
    let now = c::now_secs();
    let (gui, inv) = open_window("&8Meus anuncios", true);
    let mut ids = Vec::new();
    for (slot, l) in st.book.listings.iter().filter(|l| l.seller == me).take(PER_PAGE).enumerate() {
        let Some(stack) = stack_of(&l.item, l.count) else { continue };
        stack.add_lore(c::game::upright(&format!("&a{} &7a unidade, &f{} &7por {}", money(l.unit()), money(l.price), l.count)));
        stack.add_lore(c::game::upright(&format!("&7Termina em {}", left(l.ends.saturating_sub(now)))));
        stack.add_lore(c::game::upright("&cClique para cancelar e pegar de volta"));
        inv.set_item(slot as u32, Some(stack));
        ids.push(l.id);
    }
    inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eVoltar", &[])));
    inv.set_item(SLOT_SHOP, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[])));
    inv.set_item(SLOT_LICENSE, Some(c::game::button("minecraft:name_tag", "&fLicenca", &[license_line(st, &me)])));
    st.wins.insert(me, Win { view: View::Mine { ids, back: Box::new(back) }, inv });
    p.open_gui(gui);
}

fn boxed(st: &mut State, p: &Player, back: View) {
    let me = c::game::key(p);
    let (gui, inv) = open_window("&8Devolvidos", true);
    for (slot, b) in st.book.boxes.get(&me).map(Vec::as_slice).unwrap_or_default().iter().take(PER_PAGE).enumerate() {
        if let Some(stack) = stack_of(&b.item, b.count) {
            stack.add_lore(c::game::upright("&eClique para pegar"));
            inv.set_item(slot as u32, Some(stack));
        }
    }
    inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eVoltar", &[])));
    inv.set_item(SLOT_SHOP, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[])));
    st.wins.insert(me, Win { view: View::Box { back: Box::new(back) }, inv });
    p.open_gui(gui);
}

fn licenses(st: &mut State, p: &Player, back: View) {
    let me = c::game::key(p);
    let (gui, inv) = open_window("&8Licencas do mercado", true);
    for (slot, tier) in st.cfg.licenses.iter().take(3).enumerate() {
        inv.set_item((10 + slot * 2) as u32, Some(c::game::button("minecraft:paper", &format!("&f{} anuncios", tier.listings), &[format!("&a{} por {} dias", money(tier.price), st.cfg.license_days), license_line(st, &me), "&eClique para confirmar".into()])));
    }
    inv.set_item(SLOT_PREV, Some(c::game::button("minecraft:arrow", "&eVoltar", &[])));
    inv.set_item(SLOT_SHOP, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[])));
    st.wins.insert(me, Win { view: View::Licenses { back: Box::new(back) }, inv });
    p.open_gui(gui);
}

fn license_confirm(st: &mut State, p: &Player, tier: u32, back: View) {
    let Some(t) = st.cfg.tier(tier) else { return licenses(st, p, back) };
    let (gui, inv) = open_window("&8Confirmar licenca", false);
    inv.set_item(SLOT_YES, Some(c::game::button("minecraft:lime_concrete", &format!("&aConfirmar: {}", money(t.price)), &[format!("&f{} anuncios por {} dias", tier, st.cfg.license_days)])));
    inv.set_item(18, Some(c::game::button("minecraft:arrow", "&eVoltar", &[])));
    inv.set_item(26, Some(c::game::button("minecraft:emerald", "&aVoltar a loja", &[])));
    st.wins.insert(c::game::key(p), Win { view: View::LicenseConfirm { tier, back: Box::new(back) }, inv });
    p.open_gui(gui);
}

fn restore(st: &mut State, p: &Player, view: View) {
    match view {
        View::Kinds { page, .. } => kinds(st, p, page),
        View::Offers { name, page, .. } => offers(st, p, &name, page),
        View::Confirm { listing, quantity, name, page } => confirm(st, p, listing, quantity, &name, page),
        View::CancelConfirm { id, name, page } => cancel_confirm(st, p, id, &name, page),
        View::Mine { back, .. } => mine(st, p, *back),
        View::Box { back } => boxed(st, p, *back),
        View::Licenses { back } => licenses(st, p, *back),
        View::LicenseConfirm { tier, back } => license_confirm(st, p, tier, *back),
    }
}

// ---- deals ---------------------------------------------------------------------------

fn buy(st: &mut State, server: &Server, p: &Player, expected: &defs::Listing, quantity: u8) {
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
    if c::game::empty_slots(p) == 0 {
        c::tell(p, &msg("&cInventario cheio: abra espaco antes"));
        return;
    }
    let Some(stack) = stack_of(&l.item, quantity) else {
        c::tell(p, &msg("&cEsse item nao existe mais neste servidor"));
        return;
    };
    match c::game::money::withdraw(&p.get_name(), price) {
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
        if c::game::money::deposit(&p.get_name(), price).is_none() {
            st.book.owe(&me, &p.get_name(), price);
        }
        c::log_info(&format!("market reembolso pendente comprador={} id={} preco={}", p.get_name(), id, price));
        c::tell(p, &msg("&cCompra cancelada: erro ao salvar. Avise a staff se o saldo nao voltar"));
        return;
    }
    if !c::game::give_stack(p, stack) {
        st.book.take(id);
        st.book.listings.push(l.clone());
        save(st);
        if c::game::money::deposit(&p.get_name(), price).is_none() {
            st.book.owe(&me, &p.get_name(), price);
            save(st);
        }
        c::tell(p, &msg("&cInventario cheio: compra cancelada e valor devolvido"));
        return;
    }
    c::log_info(&format!("market compra id={} vendedor={} comprador={} item={} quantidade={} preco={}", l.id, l.seller_name, p.get_name(), defs::name(&l.item), quantity, price));
    if c::game::money::deposit(&l.seller_name, price).is_none() {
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

/// Put a listing or a boxed item back into the player's inventory.
fn take_back(p: &Player, item: &str, count: u8) -> bool {
    let Some(stack) = stack_of(item, count) else { return false };
    if !c::game::give_stack(p, stack) {
        c::tell(p, &msg("&cInventario cheio: abra espaco antes"));
        return false;
    }
    true
}

fn cancel_listing(st: &mut State, p: &Player, id: u64) {
    let me = c::game::key(p);
    let Some(l) = st.book.listings.iter().find(|l| l.id == id && l.seller == me).cloned() else { return };
    if c::game::empty_slots(p) == 0 { c::tell(p, &msg("&cInventario cheio: abra espaco antes")); return; }
    st.book.take(l.id);
    if !save(st) { st.book.listings.push(l); c::tell(p, &msg("&cNao foi possivel salvar; tente de novo")); return; }
    if !take_back(p, &l.item, l.count) {
        st.book.boxes.entry(me).or_default().push(Boxed { item: l.item.clone(), count: l.count });
        save(st);
    }
    c::log_info(&format!("market cancelamento id={} vendedor={} item={} quantidade={} preco={}", l.id, l.seller_name, defs::name(&l.item), l.count, l.price));
}

fn click(st: &mut State, server: &Server, p: &Player, slot: i16) {
    let me = c::game::key(p);
    let Some(view) = st.wins.get(&me).map(|w| w.view.clone()) else { return };
    let slot = u32::try_from(slot).unwrap_or(u32::MAX);
    let small = matches!(view, View::Confirm { .. } | View::CancelConfirm { .. } | View::LicenseConfirm { .. });
    if slot == (if small { 26 } else { SLOT_SHOP }) || (slot == SLOT_BACK && matches!(view, View::Kinds { .. })) {
        st.wins.remove(&me);
        server.execute_command(&format!("shop {}", p.get_name()), ServerSender::Console);
        return;
    }
    let previous = view.clone();
    match view {
        View::Kinds { page, names } => match slot {
            SLOT_PREV if page > 0 => kinds(st, p, page - 1),
            SLOT_NEXT => kinds(st, p, page + 1),
            SLOT_MINE => mine(st, p, previous),
            SLOT_BOX => boxed(st, p, previous),
            SLOT_LICENSE => licenses(st, p, previous),
            s if (s as usize) < names.len() => offers(st, p, &names[s as usize], 0),
            _ => {}
        },
        View::Offers { name, page, ids } => match slot {
            SLOT_PREV if page == 0 => { let parent = st.book.kinds().iter().position(|k| k.name == name).unwrap_or(0) / PER_PAGE; kinds(st, p, parent) },
            SLOT_PREV => offers(st, p, &name, page - 1),
            SLOT_NEXT => offers(st, p, &name, page + 1),
            SLOT_MINE => mine(st, p, previous),
            SLOT_BOX => boxed(st, p, previous),
            SLOT_LICENSE => licenses(st, p, previous),
            SLOT_BACK => { let parent = st.book.kinds().iter().position(|k| k.name == name).unwrap_or(0) / PER_PAGE; kinds(st, p, parent) },
            s if (s as usize) < ids.len() => {
                if let Some(l) = st.book.listings.iter().find(|l| l.id == ids[s as usize]).cloned() {
                    if l.may_buy(&me) { let count = l.count; confirm(st, p, l, count, &name, page); }
                    else { cancel_confirm(st, p, l.id, &name, page); }
                }
            },
            _ => {}
        },
        View::Confirm { listing, quantity, name, page } => match slot {
            SLOT_YES => { buy(st, server, p, &listing, quantity); offers(st, p, &name, page); }
            SLOT_NO | 18 => offers(st, p, &name, page),
            0..=4 => { let choices = [1, 8, 16, 32, listing.count]; let n = choices[slot as usize].min(listing.count); confirm(st, p, listing, n, &name, page); }
            5 => { let n = quantity.saturating_add(1).min(listing.count); confirm(st, p, listing, n, &name, page); }
            6 => { let n = quantity.saturating_sub(1).max(1); confirm(st, p, listing, n, &name, page); }
            _ => {}
        },
        View::CancelConfirm { id, name, page } => match slot {
            SLOT_YES => { cancel_listing(st, p, id); offers(st, p, &name, page); }
            SLOT_NO | 18 => offers(st, p, &name, page),
            _ => {}
        },
        View::Mine { ids, back } => match slot {
            SLOT_PREV => restore(st, p, *back),
            SLOT_LICENSE => licenses(st, p, previous),
            s if (s as usize) < ids.len() => { cancel_listing(st, p, ids[s as usize]); mine(st, p, *back); }
            _ => {}
        },
        View::Box { back } => match slot {
            SLOT_PREV => restore(st, p, *back),
            s if (s as usize) < PER_PAGE => {
                if let Some(b) = st.book.boxes.get(&me).and_then(|v| v.get(s as usize)).cloned() {
                    if c::game::empty_slots(p) == 0 {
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
                    if !take_back(p, &b.item, b.count) {
                        st.book.boxes.entry(me.clone()).or_default().push(b);
                        save(st);
                    }
                }
                boxed(st, p, *back);
            }
            _ => {}
        },
        View::Licenses { back } => match slot {
            SLOT_PREV => restore(st, p, *back),
            10 | 12 | 14 => {
                if let Some(t) = st.cfg.licenses.get(((slot - 10) / 2) as usize).copied() {
                    license_confirm(st, p, t.listings, *back);
                }
            }
            _ => {}
        },
        View::LicenseConfirm { tier, back } => match slot {
            18 => licenses(st, p, *back),
            SLOT_YES => { license(st, server, &p.get_name(), Some(tier), true); licenses(st, p, *back); }
            _ => {}
        },
    }
}

fn sell(st: &mut State, p: &Player, unit: f64, count: Option<u8>) -> String {
    let me = c::game::key(p);
    if (unit - defs::round2(unit)).abs() > 0.000_000_1 {
        return msg("&cUse no maximo duas casas decimais no preco por unidade");
    }
    let inv = p.get_inventory();
    let held = inv.get_item_in_hand(Hand::Right).filter(|s| !c::game::is_empty_stack(s));
    let text = held.as_ref().and_then(|s| c::item_text(s, MAX_ITEM));
    match defs::may_list(&st.cfg, &st.book, &me, text.as_deref(), unit, c::now_secs()) {
        Ok(()) => {}
        Err(Refusal::Price(r)) => return msg(&format!("&cO preco por unidade desse item vai de {} a {}", money(r.min), money(r.max))),
        Err(Refusal::NoItem) => return msg("&cSegure na mao o item que vai vender"),
        Err(Refusal::TooBig) => return msg("&cEsse item tem dados demais para o mercado"),
        Err(Refusal::TooMany(n)) => return msg(&format!("&cVoce ja tem {n} anuncio(s), o seu limite. Cancele um em &f/market meus &cou compre uma licenca na tela do &f/mercado")),
    }
    let (Some(stack), Some(text)) = (held, text) else { return String::new() };
    let have = stack.get_count();
    let n = count.unwrap_or(have).clamp(1, have);
    if n >= have {
        inv.set_item_in_hand(Hand::Right, None);
    } else {
        stack.set_count(have - n);
        inv.set_item_in_hand(Hand::Right, Some(stack));
    }
    let id = st.book.add(&st.cfg, &me, &p.get_name(), text.clone(), n, unit, c::now_secs());
    save(st);
    c::log_info(&format!("market venda id={} vendedor={} item={} quantidade={} preco={}", id, p.get_name(), defs::name(&text), n, unit * f64::from(n)));
    let total = st.book.listings.iter().find(|l| l.id == id).map_or(0.0, |l| l.price);
    msg(&format!("&aAnunciado (#{id}): {n} por {} ({} a unidade). Sem taxa: voce recebe tudo", money(total), money(unit)))
}

/// `/market licenca <jogador> <anuncios> [confirmar]`, from the console (the `/shop` runs it):
/// without `confirmar` it says what it costs, with it the player pays and gets it.
fn license(st: &mut State, server: &Server, name: &str, listings: Option<u32>, buy: bool) -> Vec<String> {
    let Some(p) = server.get_player_by_name(name) else { return vec![msg("&cJogador nao esta online")] };
    let Some(tier) = listings.and_then(|n| st.cfg.tier(n)) else {
        let on_sale: Vec<String> = st.cfg.licenses.iter().map(|t| format!("{} ({})", t.listings, money(t.price))).collect();
        return vec![msg(&format!("&f/market licenca <jogador> <anuncios> [confirmar] &7- a venda: {}", on_sale.join(", ")))];
    };
    let me = c::game::key(&p);
    let now = c::now_secs();
    let current = st.book.licenses.get(&me).filter(|l| l.until > now).copied();
    let what = match current {
        Some(l) if l.listings == tier.listings => format!("mais {} dias na sua licenca de {} anuncios", st.cfg.license_days, tier.listings),
        Some(l) => format!("licenca de {} anuncios por {} dias, no lugar da de {} (que vale mais {})", tier.listings, st.cfg.license_days, l.listings, left(l.until - now)),
        None => format!("licenca de {} anuncios no mercado por {} dias", tier.listings, st.cfg.license_days),
    };
    if !buy {
        c::tell(&p, &msg(&format!("&f{what}: &a{}&f. &6Shift+clique &fpara comprar", money(tier.price))));
        return Vec::new();
    }
    match c::game::money::withdraw(&p.get_name(), tier.price) {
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
        if c::game::money::deposit(&p.get_name(), tier.price).is_none() {
            st.book.owe(&me, &p.get_name(), tier.price);
        }
        c::log_info(&format!("market licenca erro ao salvar jogador={} anuncios={} preco={}", p.get_name(), tier.listings, tier.price));
        c::tell(&p, &msg("&cLicenca cancelada: erro ao salvar. Avise a staff se o saldo nao voltar"));
        return Vec::new();
    }
    c::tell(&p, &msg(&format!("&aComprado: {what}. Vale ate daqui a {}", left(lic.until - now))));
    c::log_info(&format!("license {} for {} until {}", tier.listings, p.get_name(), lic.until));
    Vec::new()
}

fn on_tick(server: Server) {
    let Some(mut guard) = try_lock() else { return };
    let Some(st) = guard.as_mut() else { return };
    st.tick += 1;
    for a in std::mem::take(&mut st.acts) {
        let Some(p) = c::game::online(&server, a.player()) else { continue };
        match a {
            Act::Click { slot, .. } => click(st, &server, &p, slot),
            Act::Open { .. } => kinds(st, &p, 0),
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
            save(st);
        }
        let owed: Vec<(String, String, f64)> = st.book.owed.iter().map(|(k, (n, a))| (k.clone(), n.clone(), *a)).collect();
        for (k, name, amount) in owed {
            if c::game::money::deposit(&name, amount).is_some() {
                st.book.owed.remove(&k);
                save(st);
            }
        }
    }
}

// ---- events ------------------------------------------------------------------------

type Data<E> = <E as FromIntoEvent>::Data;

struct OnClick;
impl EventHandler<InventoryClickEvent> for OnClick {
    fn handle(&self, _server: Server, mut e: Data<InventoryClickEvent>) -> Data<InventoryClickEvent> {
        if e.window_type.is_none() {
            return e;
        }
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            let me = c::game::key(&e.player);
            if st.wins.contains_key(&me) {
                e.cancelled = true;
                // Next tick: opening the next window from inside the click would close it again
                if !st.acts.iter().any(|a| a.player() == me) {
                    st.acts.push(Act::Click { player: me, slot: e.raw_slot });
                }
            }
        }
        e
    }
}

struct OnClose;
impl EventHandler<InventoryCloseEvent> for OnClose {
    fn handle(&self, _server: Server, e: Data<InventoryCloseEvent>) -> Data<InventoryCloseEvent> {
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            let me = c::game::key(&e.player);
            // A window we just opened in its place is not closed by the close of the old one
            if !st.acts.iter().any(|a| a.player() == me)
                && let Some(w) = st.wins.remove(&me)
            {
                w.inv.clear();
            }
        }
        e
    }
}

struct OnJoin;
impl EventHandler<PlayerJoinEvent> for OnJoin {
    fn handle(&self, _server: Server, e: Data<PlayerJoinEvent>) -> Data<PlayerJoinEvent> {
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            let me = c::game::key(&e.player);
            if let Some(lines) = st.book.notices.remove(&me) {
                if save(st) { for line in lines { c::tell(&e.player, &msg(&line)); } }
                else { st.book.notices.insert(me, lines); }
            }
        }
        e
    }
}

struct OnLeave;
impl EventHandler<PlayerLeaveEvent> for OnLeave {
    fn handle(&self, _server: Server, e: Data<PlayerLeaveEvent>) -> Data<PlayerLeaveEvent> {
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            st.wins.remove(&c::game::key(&e.player));
        }
        e
    }
}

// ---- commands ----------------------------------------------------------------------

fn run(st: &mut State, server: &Server, sender: &CommandSender, w: &[String]) -> Vec<String> {
    let me = c::sender_player(sender);
    let admin = c::has_perm(sender, &format!("{NS}:admin"));
    let in_game = || vec![msg("&cSo dentro do jogo")];
    match w.first().map(|s| s.to_ascii_lowercase()).as_deref() {
        None => {
            let Some(p) = me else { return in_game() };
            kinds(st, &p, 0);
            Vec::new()
        }
        Some("vender" | "sell") => {
            let Some(p) = me else { return in_game() };
            let Some(unit) = w.get(1).and_then(|x| x.replace(',', ".").parse::<f64>().ok()) else { return vec![msg("&f/market vender <preco por unidade> [quantidade] &7- com o item na mao")] };
            let count = w.get(2).and_then(|n| n.parse::<u8>().ok());
            vec![sell(st, &p, unit, count)]
        }
        Some("meus" | "mine") => {
            let Some(p) = me else { return in_game() };
            mine(st, &p, View::Kinds { page: 0, names: Vec::new() });
            Vec::new()
        }
        Some("caixa" | "box") => {
            let Some(p) = me else { return in_game() };
            boxed(st, &p, View::Kinds { page: 0, names: Vec::new() });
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
            let Some(name) = w.get(1) else { return license(st, server, "", None, false) };
            let buy = w.iter().any(|x| x.eq_ignore_ascii_case("confirmar"));
            license(st, server, name, w.get(2).and_then(|n| n.parse().ok()), buy)
        }
        Some("abrir") if admin => {
            let Some(p) = w.get(1).and_then(|n| server.get_player_by_name(n)) else { return vec![msg("&cJogador nao esta online")] };
            st.acts.push(Act::Open { player: c::game::key(&p) });
            Vec::new()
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
    fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let w = c::words(&args, "args");
        let lines = {
            let Some(mut guard) = try_lock() else { return Ok(0) };
            let Some(st) = guard.as_mut() else { return Ok(0) };
            run(st, &server, &sender, &w)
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

    fn on_load(&self, context: Context) -> Result<(), String> {
        c::init_data_dir(context.get_data_folder());
        let _ = context.register_permission(&Permission { node: format!("{NS}:use"), description: "Buy and sell on the market".into(), default: PermissionDefault::Allow, children: vec![] });
        let _ = context.register_permission(&Permission { node: format!("{NS}:admin"), description: "Take listings down, sell licenses".into(), default: PermissionDefault::Op(PermissionLevel::Two), children: vec![] });
        let cfg = c::load_config::<Config>("config.toml").cleaned();
        let book: Book = c::load_json(FILE).unwrap_or_default();
        c::log_info(&format!("{} listing(s), {} sale(s) so far", book.listings.len(), book.sales));
        *STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(State { cfg, book, wins: HashMap::new(), acts: Vec::new(), tick: 0 });
        let cmd = Command::new(&[NS.to_owned(), "mercado".to_owned()], "Mercado").execute(Cmd).then(CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(Cmd));
        context.register_command(cmd, &format!("{NS}:use"));
        context.register_event_handler(OnClick, EventPriority::Normal, true)?;
        context.register_event_handler(OnClose, EventPriority::Normal, false)?;
        context.register_event_handler(OnJoin, EventPriority::Normal, false)?;
        context.register_event_handler(OnLeave, EventPriority::Normal, false)?;
        context.schedule_repeating_task(1, 1, on_tick);
        c::mark_running(VERSION);
        Ok(())
    }

    fn on_unload(&self, _context: Context) -> Result<(), String> {
        c::mark_stopped();
        if let Ok(mut guard) = STATE.lock()
            && let Some(st) = guard.as_mut()
        {
            for (_, w) in st.wins.drain() {
                w.inv.clear();
            }
            save(st);
        }
        Ok(())
    }
}

register_plugin!(Market);
