//! O menu `/spawners` e a compra.
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use mcsv_common as c;
use pumpkin_plugin_api::common::ClickType;
use pumpkin_plugin_api::gui::Gui;
use pumpkin_plugin_api::inventory::Inventory;
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::{ItemStack, Screen};

use crate::book::{Issued, Pending};
use crate::defs::{AGAIN, BACK, Config, MINUTES, TIMES, needs};
use crate::plugin::{NS, State, code_of, key, kills, say};

const SCREEN: Screen = Screen::Generic9x6;
/// Segundos entre dois pedidos de receber de novo.
const AGAIN_EVERY: u64 = 30;

pub(crate) struct Win {
    pub inv: Inventory,
    /// O mob escolhido; `None` na lista.
    mob: Option<String>,
}

fn upright(text: &str) -> TextComponent {
    TextComponent::text("").italic(false).add_child(c::color(text))
}

fn named(id: &str, name: &str, lore: &[String]) -> ItemStack {
    let mut s = ItemStack::new(id, 1);
    if s.get_count() == 0 || s.get_registry_key().ends_with("air") {
        s = ItemStack::new("minecraft:paper", 1);
    }
    s.set_custom_name(Some(upright(name)));
    if !lore.is_empty() {
        s.set_lore(lore.iter().map(|l| upright(l)).collect::<Vec<_>>());
    }
    s
}

fn pilas(v: f64) -> String {
    if v.fract() == 0.0 { format!("{v:.0} pilas") } else { format!("{v:.2} pilas") }
}

fn draw(st: &State, p: &Player, win: &Win) {
    win.inv.clear();
    let cfg = &st.cfg;
    let Some((mob, class)) = win.mob.as_ref().and_then(|id| cfg.mob(id)) else {
        for (slot, i) in cfg.layout() {
            let Some((mob, class)) = cfg.mob(&cfg.mobs[i].id) else { continue };
            let have = kills(p, &mob.id);
            let mut lore = vec![format!("&7Classe: {}{}", class.color, class.name)];
            lore.extend(MINUTES.iter().zip(class.prices).map(|(m, v)| format!("&7{m} min: &a{}", pilas(v))));
            lore.extend(needs(&mob.id).map(|n| format!("&b{n}")));
            lore.push(if have >= class.kills { "&aLiberado! &eClique para escolher o tempo".into() } else { format!("&cAbates: {have}/{}", class.kills) });
            win.inv.set_item(slot, Some(named(&format!("minecraft:{}_spawn_egg", mob.id), &format!("{}Spawner de {}", class.color, mob.name), &lore)));
        }
        let lore = ["&7Mate o mob para liberar e pague em pilas.", "&7O tempo começa quando você coloca o bloco", "&7e não para. No fim, o spawner some."];
        win.inv.set_item(BACK, Some(named("minecraft:book", "&eComo funciona", &lore.map(String::from))));
        let mine = key(&p.get_id());
        if st.book.issued.values().any(|i| i.owner == mine) {
            let lore = ["&7Perdeu um spawner que ainda não usou?", "&eClique para receber de novo"];
            win.inv.set_item(AGAIN, Some(named("minecraft:chest", "&bSpawners já pagos", &lore.map(String::from))));
        }
        return;
    };
    for ((slot, minutes), price) in TIMES.into_iter().zip(MINUTES).zip(class.prices) {
        let lore = [format!("&7Preço: &a{}", pilas(price)), "&eClique para comprar".to_owned()];
        win.inv.set_item(slot, Some(named("minecraft:clock", &format!("{}{} &7por &f{minutes} minutos", class.color, mob.name), &lore)));
    }
    win.inv.set_item(BACK, Some(named("minecraft:arrow", "&eVoltar", &[])));
}

pub(crate) fn finish(st: &mut State, k: &str) {
    if let Some(win) = st.wins.remove(k) {
        win.inv.clear();
    }
}

/// Abre o menu. Devolve o que dizer ao jogador quando não abre.
pub(crate) fn open(st: &mut State, p: &Player) -> Vec<String> {
    if !st.cfg.enabled || st.cfg.mobs.is_empty() {
        return vec!["&cOs spawners não estão à venda no momento.".into()];
    }
    let k = key(&p.get_id());
    finish(st, &k);
    let gui = Gui::new(SCREEN, c::color("Spawners temporários"));
    gui.set_allow_grab_items(false);
    gui.set_allow_put_items(false);
    let win = Win { inv: gui.get_inventory(), mob: None };
    draw(st, p, &win);
    st.wins.insert(k, win);
    p.open_gui(gui);
    if st.book.pending.iter().any(|x| x.item.owner == key(&p.get_id())) {
        return vec!["&eUma compra sua foi interrompida por uma queda do servidor. Fale com a administração.".into()];
    }
    vec![]
}

/// Devolve true quando o servidor deve desfazer o clique.
pub(crate) fn on_click(st: &mut State, p: &Player, window: Option<Screen>, raw_slot: i16, click: &ClickType) -> bool {
    let k = key(&p.get_id());
    if window != Some(SCREEN) {
        return false;
    }
    let Some(mut win) = st.wins.remove(&k) else { return false };
    if let (Ok(slot @ 0..54), ClickType::Left | ClickType::ShiftLeft) = (u32::try_from(raw_slot), click) {
        match win.mob.clone() {
            None if slot == AGAIN => again(st, p, &k),
            None => {
                let picked = st.cfg.layout().into_iter().find(|(s, _)| *s == slot).map(|(_, i)| st.cfg.mobs[i].id.clone());
                if let Some((mob, class)) = picked.as_ref().and_then(|id| st.cfg.mob(id)) {
                    let have = kills(p, &mob.id);
                    if have >= class.kills {
                        win.mob = picked.clone();
                    } else {
                        say(p, &format!("&cMate mais {} para liberar o spawner de &f{}&c. Abates: {have}/{}.", class.kills - have, mob.name, class.kills));
                    }
                }
            }
            Some(_) if slot == BACK => win.mob = None,
            Some(id) => {
                if let Some(at) = TIMES.iter().position(|s| *s == slot) {
                    buy(st, p, &k, &id, MINUTES[at]);
                }
            }
        }
        draw(st, p, &win);
    }
    st.wins.insert(k, win);
    true
}

fn free_slot(p: &Player) -> Option<u8> {
    (0u8..36).find(|slot| p.get_inventory_item(*slot).is_none_or(|s| s.get_count() == 0 || s.get_registry_key().ends_with("air")))
}

fn item(cfg: &Config, code: &str, sold: &Issued) -> ItemStack {
    let (name, color) = cfg.mob(&sold.mob).map_or((sold.mob.clone(), "&f".to_owned()), |(m, class)| (m.name.clone(), class.color.clone()));
    let mut lore = vec!["&7O tempo começa quando você colocar.".to_owned(), "&7Só você pode colocar, e só uma vez.".to_owned()];
    lore.extend(needs(&sold.mob).map(|n| format!("&b{n}")));
    let s = named("minecraft:spawner", &format!("{color}Spawner de {name} &7({} min)", sold.minutes), &lore);
    s.set_custom_data(NS, "code", &c::game::string_tree(code));
    s
}

fn buy(st: &mut State, p: &Player, k: &str, mob: &str, minutes: u32) {
    // Um clique duplo não pode comprar dois, e quem insiste sem poder pagar não pesa no servidor
    if st.last_buy.get(k).is_some_and(|t| t.elapsed().as_millis() < 1500) {
        return;
    }
    st.last_buy.insert(k.to_owned(), Instant::now());
    let (Some((def, class)), Some(price)) = (st.cfg.mob(mob), st.cfg.price(mob, minutes)) else { return };
    let (name, need) = (def.name.clone(), class.kills);
    if !st.cfg.enabled || kills(p, mob) < need {
        return say(p, "&cEste spawner não está liberado para você.");
    }
    let Some(slot) = free_slot(p) else { return say(p, "&cSeu inventário está cheio. Nada foi cobrado.") };
    let player = p.get_name();
    let Some(before) = c::game::money::balance(&player) else { return say(p, "&cA loja não respondeu. Nada foi cobrado, tente de novo.") };
    let poor = |have: f64| format!("&cVocê precisa de {} e tem {}.", pilas(price), pilas(have));
    if before < price {
        return say(p, &poor(before)); // sem gravar nada
    }
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let mut code = format!("{nanos:x}");
    while st.book.issued.contains_key(&code) {
        code.push('x');
    }
    let sold = Issued { owner: k.to_owned(), mob: mob.to_owned(), minutes };
    // A compra vai para o disco antes da cobrança: numa queda no meio, a administração decide
    st.book.pending.push(Pending { code: code.clone(), item: sold.clone(), player: player.clone(), before, price });
    if !st.save() {
        st.book.pending.retain(|x| x.code != code);
        return say(p, "&cNão consegui registrar a compra. Nada foi cobrado, tente de novo.");
    }
    let paid = c::game::money::withdraw(&player, price);
    st.book.pending.retain(|x| x.code != code);
    if !matches!(paid, Some(Ok(_))) {
        st.save();
        return match paid {
            Some(Err(have)) => say(p, &poor(have)),
            _ => say(p, "&cA loja não respondeu. Nada foi cobrado, tente de novo."),
        };
    }
    let stack = item(&st.cfg, &code, &sold);
    st.book.issued.insert(code, sold);
    // Se esta gravação falhar, o disco ainda tem a compra pendente, e o relógio tenta de novo
    st.save();
    p.set_inventory_item(slot, Some(stack));
    c::log_info(&format!("{player} comprou spawner de {mob} por {minutes} min ({})", pilas(price)));
    say(p, &format!("&aVocê comprou um spawner de &f{name}&a por {minutes} minutos (&f{}&a).", pilas(price)));
}

/// Entrega de novo os itens pagos e não usados que não estão com o jogador. Uma cópia não vale nada:
/// o código de cada item só serve uma vez.
fn again(st: &mut State, p: &Player, k: &str) {
    let wait = format!("{k}/de-novo");
    if st.last_buy.get(&wait).is_some_and(|t| t.elapsed().as_secs() < AGAIN_EVERY) {
        return say(p, "&cEspere alguns segundos para pedir de novo.");
    }
    let with_me: Vec<String> = (0u8..36).filter_map(|s| p.get_inventory_item(s)).chain(p.get_inventory().get_off_hand()).filter_map(|s| code_of(&s)).collect();
    let mut given = 0;
    for (code, sold) in st.book.issued.iter().filter(|(code, i)| i.owner == k && !with_me.contains(code)) {
        let Some(slot) = free_slot(p) else { break };
        p.set_inventory_item(slot, Some(item(&st.cfg, code, sold)));
        given += 1;
    }
    if given == 0 {
        return say(p, "&7Seus spawners pagos já estão com você, ou falta espaço no inventário.");
    }
    st.last_buy.insert(wait, Instant::now());
    say(p, &format!("&a{given} spawner(s) entregue(s) de novo."));
}
