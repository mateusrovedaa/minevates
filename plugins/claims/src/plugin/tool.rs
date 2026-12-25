//! Claim shovel item, hand checks and corner-click demarcation. MINEVATES PATCH: new file.
use mcsv_common as c;
use pumpkin_plugin_api::common::Hand;
use pumpkin_plugin_api::data_components::DataComponent;
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::ItemStack;

use crate::land;

use super::visual::clear_center_marks;
use super::{NS, PREFIX, State, free, key, problem, regions_allow, tr};

const TOOL_KEY: &str = "tool";

pub(super) fn held(p: &Player) -> String {
    p.get_inventory_item(p.get_selected_slot())
        .filter(|s| s.get_count() > 0)
        .map(|s| land::short(&s.get_registry_key()).to_lowercase())
        .unwrap_or_default()
}

/// MINEVATES PATCH: the item in the other hand. Pumpkin fires one `PlayerInteractEvent` per hand and does not
/// say which, so a rule that reads only the main hand lets a bucket or a hoe in the off hand through.
pub(super) fn held_off(p: &Player) -> String {
    p.get_inventory()
        .get_item_in_hand(Hand::Left)
        .filter(|s| s.get_count() > 0)
        .map(|s| land::short(&s.get_registry_key()).to_lowercase())
        .unwrap_or_default()
}

/// MINEVATES PATCH: dedicated unbreakable golden shovel for land claims.
pub(super) fn claim_shovel() -> ItemStack {
    let stack = ItemStack::new("minecraft:golden_shovel", 1);
    stack.set_custom_name(Some(c::color("&6&lPa de Terreno")));
    stack.set_lore(vec![
        c::color("&7Ferramenta exclusiva de terrenos"),
        c::color("&eBotao direito: &fmarcar cantos / redimensionar"),
        c::color("&7Indestrutivel · nao quebra blocos nem causa dano"),
    ]);
    stack.set_component(DataComponent::Unbreakable, &[]);
    stack.set_component(DataComponent::EnchantmentGlintOverride, &[1]);
    stack.set_custom_data(NS, TOOL_KEY, &c::game::string_tree("claim_shovel"));
    stack
}

pub(super) fn is_exclusive_shovel(stack: &ItemStack) -> bool {
    stack.get_count() > 0 && land::short(&stack.get_registry_key()).eq_ignore_ascii_case("golden_shovel") && stack.has_custom_data(NS, TOOL_KEY)
}

/// MINEVATES PATCH: the only item that marks corners and shows the lines. No option lets another one do it.
pub(super) fn holding_exclusive_shovel(p: &Player) -> bool {
    p.get_inventory_item(p.get_selected_slot()).as_ref().is_some_and(is_exclusive_shovel)
}

/// MINEVATES PATCH: block vanilla off-hand shovel actions as well.
pub(super) fn offhand_exclusive_shovel(p: &Player) -> bool {
    p.get_inventory().get_item_in_hand(Hand::Left).as_ref().is_some_and(is_exclusive_shovel)
}

pub(super) fn has_exclusive_shovel(p: &Player) -> bool {
    (0u8..36).any(|s| p.get_inventory_item(s).as_ref().is_some_and(is_exclusive_shovel)) || offhand_exclusive_shovel(p)
}

/// MINEVATES PATCH: remove any exclusive claim shovel from inventory/offhand (used on death).
pub(super) fn strip_exclusive_shovel(p: &Player) {
    for slot in 0u8..36 {
        if p.get_inventory_item(slot).as_ref().is_some_and(is_exclusive_shovel) {
            p.set_inventory_item(slot, None);
        }
    }
    let inv = p.get_inventory();
    if inv.get_off_hand().as_ref().is_some_and(is_exclusive_shovel) {
        inv.set_off_hand(None);
    }
}

/// A right click with the claim tool. It pins no line (`visual::show`): the shovel in the hand already shows them, and
/// they have to go away with it.
pub(super) fn tool_click(st: &mut State, p: &Player, x: i32, z: i32) {
    let th = st.cfg.thai();
    let k = key(p);
    let name = p.get_name();
    let dim = p.get_world().get_dimension();
    let left = free(st, &k);
    let session = st.sessions.entry(k.clone()).or_default();
    let line = if let Some((id, fixed)) = session.resize.take() {
        // MINEVATES PATCH: verify claim still exists, is in the same world, and is still owned by the player.
        match st.book.claims.iter().find(|cl| cl.id == id) {
            None => {
                clear_center_marks(p, session);
                tr(th, "&eยกเลิกการปรับขนาดแล้ว", "&eRedimensionamento cancelado (terreno nao existe mais)").to_owned()
            }
            Some(cl) if cl.dim != dim => {
                clear_center_marks(p, session);
                tr(th, "&eยกเลิกการปรับขนาดแล้ว", "&eRedimensionamento cancelado (voce mudou de mundo)").to_owned()
            }
            Some(cl) if cl.owner != k && !st.ignoring.contains(&k) => {
                clear_center_marks(p, session);
                tr(th, "&cคุณไม่ใช่เจ้าของที่ดินนี้แล้ว", "&cVoce nao e mais o dono deste Terreno").to_owned()
            }
            Some(_) => match regions_allow(&k, &dim, fixed, (x, z)).and_then(|()| st.book.resize(&st.cfg, id, fixed, (x, z), left)) {
                Ok(()) => {
                    st.dirty = true;
                    format!("&a{} &7· {} &f{}", tr(th, "ปรับขนาดที่ดินแล้ว", "Terreno redimensionado"), tr(th, "บล็อกจองเหลือ", "blocos de Terreno restantes"), free(st, &k))
                }
                Err(e) => problem(th, &e),
            },
        }
    } else if session.first.as_ref().is_some_and(|(d, fx, fz)| d == &dim && *fx == x && *fz == z) {
        // MINEVATES PATCH: clicking the same first corner again cancels demarcation.
        session.first = None;
        clear_center_marks(p, session);
        tr(th, "&eยกเลิกการเลือกมุมแล้ว", "&eMarcacao cancelada").to_owned()
    } else if let Some((first_dim, fx, fz)) = session.first.take().filter(|f| f.0 == dim) {
        debug_assert_eq!(first_dim, dim);
        match regions_allow(&k, &dim, (fx, fz), (x, z)).and_then(|()| st.book.create(&st.cfg, &k, &name, &dim, (fx, fz), (x, z), left, c::now_secs())) {
            Ok(id) => {
                st.dirty = true;
                st.ledgers.entry(k.clone()).or_default().name = name;
                let made = st.book.claims.iter().find(|cl| cl.id == id).cloned();
                // MINEVATES PATCH: the same lines as a claim made by command
                match made {
                    Some(cl) if !th => land::created_text(cl.x2 - cl.x1 + 1, cl.z2 - cl.z1 + 1, free(st, &k)),
                    _ => format!(
                        "&a{} &7· {} &f{} &7· {}",
                        tr(th, "จองที่ดินแล้ว", "Terreno criado"), tr(th, "บล็อกจองเหลือ", "blocos de Terreno restantes"), free(st, &k),
                        tr(th, "ให้เพื่อนสร้างได้ด้วย /trust <ชื่อ>", "deixe um amigo construir com /claim amigo <nome>")
                    ),
                }
            }
            Err(e) => problem(th, &e),
        }
    } else {
        let here = st.book.at(&dim, x, z).cloned();
        match here {
            Some(cl) if (cl.owner == k || st.ignoring.contains(&k)) && cl.is_corner(x, z) => {
                let fixed = (if x == cl.x1 { cl.x2 } else { cl.x1 }, if z == cl.z1 { cl.z2 } else { cl.z1 });
                st.sessions.entry(k).or_default().resize = Some((cl.id, fixed));
                format!("&e{} &7· {}", tr(th, "คลิกตำแหน่งใหม่ของมุมนี้เพื่อปรับขนาด", "Clique onde este canto deve ficar (ande para ver a previa)"), tr(th, "พิมพ์ /claim cancelar เพื่อยกเลิก", "/claim cancelar para desistir"))
            }
            Some(cl) => {
                format!("&e{} {}", tr(th, "ตรงนี้เป็นที่ดินของ", "Este e o Terreno de"), super::describe(th, &cl))
            }
            None => {
                st.sessions.entry(k).or_default().first = Some((dim, x, z));
                format!("&e{} {x}, {z} &7· {}", tr(th, "มุมแรก", "Primeiro canto"), tr(th, "คลิกอีกมุมหนึ่งเพื่อจอง", "ande para ver a previa e clique no canto oposto (/claim cancelar desfaz)"))
            }
        }
    };
    super::debug(&format!("{} clicou com a pa em {x},{z}: {}", p.get_name(), c::plain(&land::unmark(&line)).replace('\n', " |")));
    // MINEVATES PATCH: through `rich`, so the button of a new claim can be clicked
    p.send_system_message(super::commands::rich(&format!("{PREFIX}{line}")), false);
}
