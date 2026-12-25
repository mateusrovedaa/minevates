//! Command handlers and native Brigadier registration for Claims. MINEVATES PATCH: split out of `plugin.rs`.
use mcsv_common as c;
use pumpkin_plugin_api::command::{ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::{Context, Server};

use crate::land::{self, Claim};

use super::tool::{claim_shovel, has_exclusive_shovel, holding_exclusive_shovel};
use super::visual::{clear_center_marks, show};
use super::{ADMIN_VERBS, NS, PREFIX, Pending, State, VERSION, describe, free, is_admin, key, load, problem, regions_allow, tr, try_lock};

fn valid_target(name: &str) -> bool {
    name == land::PUBLIC || name == land::CLAN || ((1..=32).contains(&name.len()) && name.chars().all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.'))
}

/// MINEVATES PATCH: seconds the `/claim max` preview waits for `/claim confirmar`, and the question of `/claim apagar` for
/// its answer.
const PENDING_SECS: u64 = 60;

/// MINEVATES PATCH: seconds between two `/claim pa`. Short: the shovel is disposable, and nobody can pile them up.
const TOOL_SECS: u64 = 5;

/// MINEVATES PATCH: a chat line with its `[[label|/command|what it does]]` parts as buttons. A command ending in a space
/// still needs a word from the player, so it goes to the chat box instead of running.
pub(super) fn rich(text: &str) -> TextComponent {
    let mut parts = text.split("[[");
    let mut out = TextComponent::text("").add_child(c::color(parts.next().unwrap_or_default()));
    for part in parts {
        let Some((button, rest)) = part.split_once("]]") else { continue };
        let (label, cmd) = button.split_once('|').unwrap_or((button, ""));
        let (cmd, what) = cmd.split_once('|').unwrap_or((cmd, ""));
        let label = c::color(label);
        let button = if cmd.ends_with(' ') { label.click_suggest_command(cmd) } else { label.click_run_command(cmd) };
        out = out.add_child(button.hover_show_text(c::color(&if what.is_empty() { format!("&7Clique: &f{cmd}") } else { format!("&f{cmd}\n&7{what}") })));
        if !rest.is_empty() {
            out = out.add_child(c::color(rest));
        }
    }
    out
}

/// MINEVATES PATCH: create a claim between two corners and say what it cost and what comes next.
fn create(st: &mut State, p: &Player, k: &str, dim: &str, a: (i32, i32), b: (i32, i32)) -> Vec<String> {
    let th = st.cfg.thai();
    let left = free(st, k);
    match regions_allow(k, dim, a, b).and_then(|()| st.book.create(&st.cfg, k, &p.get_name(), dim, a, b, left, c::now_secs())) {
        Ok(id) => {
            st.dirty = true;
            st.ledgers.entry(k.to_owned()).or_default().name = p.get_name();
            let Some(cl) = st.book.claims.iter().find(|cl| cl.id == id).cloned() else { return Vec::new() };
            show(st, p, &cl);
            let (w, d) = (cl.x2 - cl.x1 + 1, cl.z2 - cl.z1 + 1);
            vec![if th {
                format!("&aจองที่ดินแล้ว {w}x{d} &7· บล็อกจองเหลือ &f{}", free(st, k))
            } else {
                land::created_text(w, d, free(st, k))
            }]
        }
        Err(e) => vec![problem(th, &e)],
    }
}

/// MINEVATES PATCH: remove a claim and everything the player still has on the screen about it.
fn remove(st: &mut State, player: Option<&Player>, id: u64) -> Option<String> {
    let cl = st.book.remove(id)?;
    st.dirty = true;
    if let Some(p) = player
        && let Some(session) = st.sessions.get_mut(&key(p))
    {
        session.pinned.remove(&cl.id);
        clear_center_marks(p, session);
    }
    let th = st.cfg.thai();
    Some(format!("&a{} {}", tr(th, "ยกเลิกที่ดินแล้ว:", "Terreno removido:"), describe(th, &cl)))
}

/// MINEVATES PATCH: Portuguese words for the special `/trust` targets.
fn target_word(word: &str) -> String {
    match word.to_lowercase().as_str() {
        "cla" | "clã" => land::CLAN.to_owned(),
        "publico" | "público" => land::PUBLIC.to_owned(),
        _ => word.to_owned(),
    }
}

fn run(st: &mut State, server: &Server, sender: &CommandSender, verb: &str, w: &[String]) -> Vec<String> {
    let th = st.cfg.thai();
    let arg = w.first().map_or("", String::as_str);
    let ingame = || vec![tr(th, "&cคำสั่งนี้ใช้ได้เฉพาะในเกม", "&cEste comando so funciona dentro do jogo").to_owned()];
    let no_claim = || vec![tr(th, "&cยืนในที่ดินของคุณก่อน", "&cFique dentro do seu Terreno primeiro").to_owned()];
    let player = c::sender_player(sender);
    // Where the sender stands, and the claim there if it is theirs to manage
    let spot = player.as_ref().map(|p| {
        let (pos, dim) = (p.get_position(), p.get_world().get_dimension());
        (key(p), dim, pos.0.floor() as i32, pos.2.floor() as i32)
    });
    let mine = |st: &State| -> Option<u64> {
        let (k, dim, x, z) = spot.as_ref()?;
        st.book.at(dim, *x, *z).filter(|cl| &cl.owner == k || st.ignoring.contains(k)).map(|cl| cl.id)
    };
    match verb {
        "claim" => {
            let (Some(p), Some((k, dim, x, z))) = (&player, &spot) else { return ingame() };
            // MINEVATES PATCH: everything a player does with claims is a word after /claim; the old commands still work.
            let rest = w.get(1..).unwrap_or_default();
            match arg.to_lowercase().as_str() {
                "ajuda" | "help" => return vec![land::help_text()],
                "" => return vec![land::menu_text(free(st, k), mine(st).is_some())],
                "info" => return run(st, server, sender, "claiminfo", &[]),
                "lista" => return run(st, server, sender, "claimslist", &[]),
                "explosoes" => return run(st, server, sender, "claimexplosions", &[]),
                "amigo" => {
                    let level = rest.get(1).map(|s| s.to_lowercase());
                    let verb = match level.as_deref() {
                        None | Some("construir") => "trust",
                        Some("bau" | "baus") => "containertrust",
                        Some("porta" | "portas" | "acesso") => "accesstrust",
                        Some(_) => "",
                    };
                    let Some(who) = rest.first().filter(|_| !verb.is_empty()) else {
                        return vec!["&eComo usar: &f/claim amigo <nome>\n &7So baus: &f/claim amigo <nome> bau\n &7So portas e botoes: &f/claim amigo <nome> porta\n &7Seu cla inteiro: &f/claim amigo cla".to_owned()];
                    };
                    return run(st, server, sender, verb, &[target_word(who)]);
                }
                "remover" => {
                    let Some(who) = rest.first() else {
                        return vec!["&eComo usar: &f/claim remover <nome>\n &7Tirar todo mundo: &f/claim remover todos".to_owned()];
                    };
                    let who = if who.eq_ignore_ascii_case("todos") { "all".to_owned() } else { target_word(who) };
                    return run(st, server, sender, "untrust", &[who]);
                }
                "apagar" if rest.first().is_some_and(|s| s.eq_ignore_ascii_case("todos")) => {
                    if rest.get(1).is_some_and(|s| s.eq_ignore_ascii_case("confirmar")) {
                        return run(st, server, sender, "abandonallclaims", &["confirm".to_owned()]);
                    }
                    let n = st.book.claims.iter().filter(|cl| &cl.owner == k).count();
                    if n == 0 {
                        return vec!["&eVoce nao tem nenhum terreno.".to_owned()];
                    }
                    return vec![format!(
                        "&c&lApagar todos os seus terrenos ({n})?\n &7Nao da para desfazer. Para confirmar, digite:\n [[&b/claim apagar todos confirmar|/claim apagar todos confirmar |Escreve no chat; voce aperta Enter]]"
                    )];
                }
                "apagar" => {
                    let now = c::now_secs();
                    let here = mine(st);
                    if rest.first().is_some_and(|s| s.eq_ignore_ascii_case("confirmar")) {
                        // The answer counts only for the claim of the question, and only while standing in it
                        let asked = st.sessions.get(k).and_then(|s| s.deleting).filter(|(_, _, until)| *until > now).map(|(id, rect, _)| (id, rect));
                        let Some((id, rect)) = asked.filter(|(id, _)| rest.get(1).is_none_or(|said| *said == id.to_string())) else {
                            return vec!["&eNada foi apagado: esta pergunta nao vale mais.\n &7Pergunte de novo: [[&b/claim apagar|/claim apagar]]".to_owned()];
                        };
                        if here != Some(id) {
                            return vec!["&eNada foi apagado: voce saiu do terreno da pergunta.\n &7Volte para ele, ou use [[&b/claim apagar|/claim apagar]] &7no terreno certo.".to_owned()];
                        }
                        if let Some(session) = st.sessions.get_mut(k) {
                            session.deleting = None;
                        }
                        if st.book.claims.iter().any(|cl| cl.id == id && (cl.x1, cl.z1, cl.x2, cl.z2) != rect) {
                            return vec!["&eNada foi apagado: o terreno mudou de tamanho depois da pergunta.\n &7Pergunte de novo: [[&b/claim apagar|/claim apagar]]".to_owned()];
                        }
                        return remove(st, Some(p), id).map_or_else(no_claim, |line| vec![line]);
                    }
                    let Some(cl) = here.and_then(|id| st.book.claims.iter().find(|cl| cl.id == id)) else { return no_claim() };
                    st.sessions.entry(k.clone()).or_default().deleting = Some((cl.id, (cl.x1, cl.z1, cl.x2, cl.z2), now + PENDING_SECS));
                    return vec![land::delete_text(cl)];
                }
                "confirmar" => {
                    let now = c::now_secs();
                    let shown = st.sessions.get(k).and_then(|s| s.pending.as_ref()).filter(|q| q.until > now && &q.dim == dim).map(|q| q.rect);
                    let Some(rect) = shown else {
                        return vec!["&eNada para confirmar. &7Use [[&b/claim max|/claim max]] &7para ver a previa.".to_owned()];
                    };
                    if rest.first().is_some_and(|said| *said != land::preview_code(dim, rect)) {
                        return vec!["&eNada foi criado: este botao e de uma previa antiga.\n &7Use o botao da ultima mensagem, ou [[&b/claim max|/claim max]] &7de novo.".to_owned()];
                    }
                    if let Some(session) = st.sessions.get_mut(k) {
                        session.pending = None;
                    }
                    return create(st, p, k, dim, (rect.0, rect.1), (rect.2, rect.3));
                }
                _ => {}
            }
            // MINEVATES PATCH: /claim pa gives the dedicated unbreakable claim shovel into an empty main hand with a short cooldown.
            if arg.eq_ignore_ascii_case("pa") || arg.eq_ignore_ascii_case("ferramenta") || arg.eq_ignore_ascii_case("tool") {
                if has_exclusive_shovel(p) {
                    return vec![tr(th, "&eคุณมีพลั่วจองที่ดินอยู่แล้ว", "&eVoce ja tem a Pa de Terreno no inventario").to_owned()];
                }
                let slot = p.get_selected_slot();
                if slot >= 9 || !c::game::is_empty(&p.get_inventory_item(slot)) {
                    return vec![tr(th, "&cกรุณาปล่อยมือหลักให้ว่างก่อนรับพลั่วจองที่ดิน", "&cDeixe a mao principal vazia para receber a Pa de Terreno").to_owned()];
                }
                let now = c::now_secs();
                let last = st.ledgers.get(k).map_or(0, |l| l.last_tool);
                if now < last + TOOL_SECS {
                    let rem = last + TOOL_SECS - now;
                    return vec![format!("&eAguarde {rem}s para pegar outra Pa de Terreno")];
                }
                p.set_inventory_item(slot, Some(claim_shovel()));
                let ledger = st.ledgers.entry(k.clone()).or_default();
                ledger.name = p.get_name();
                ledger.last_tool = now;
                st.dirty = true;
                return vec![tr(th, "&aได้รับพลั่วจองที่ดินแล้ว", "&aVoce recebeu a Pa de Terreno &7(nao precisa guardar: jogou fora, ela some)").to_owned()];
            }
            // MINEVATES PATCH: /claim ver toggles manual nearby claim visualization without holding the shovel.
            if arg.eq_ignore_ascii_case("ver") || arg.eq_ignore_ascii_case("visualizar") || arg.eq_ignore_ascii_case("view") {
                if !st.cfg.claim_lines {
                    return vec!["&eAs linhas dos terrenos estao desligadas neste servidor".to_owned()];
                }
                let holding = holding_exclusive_shovel(p);
                let session = st.sessions.entry(k.clone()).or_default();
                let on = !session.radar_on.unwrap_or(st.cfg.border_always);
                session.radar_on = Some(on);
                if !on {
                    session.pinned.clear();
                    if !holding {
                        clear_center_marks(p, session);
                    }
                }
                return vec![if on {
                    tr(th, "&bเปิดการแสดงผลที่ดินแล้ว", "&aLinhas dos terrenos ligadas\n &bLinha inteira: &fseu\n &9Tracejada: &fdo seu cla\n &ePontilhada: &fde amigo\n &6Zebrada com preto: &fde outro jogador\n &7Para desligar: [[&b/claim ver|/claim ver]]").to_owned()
                } else {
                    tr(th, "&eปิดการแสดงผลที่ดินแล้ว", "&eLinhas dos terrenos desligadas &7(com a Pa de Terreno na mao elas continuam)").to_owned()
                }];
            }
            // MINEVATES PATCH: /claim cancelar clears active corner/resize selection; /claim max reports max square here.
            if arg.eq_ignore_ascii_case("cancelar") || arg.eq_ignore_ascii_case("cancel") {
                let had = if let Some(session) = st.sessions.get_mut(k) {
                    let a = session.first.take().is_some();
                    let b = session.resize.take().is_some();
                    let max = session.pending.take().is_some();
                    let delete = session.deleting.take().is_some();
                    clear_center_marks(p, session);
                    if delete && !(a || b || max) {
                        return vec!["&eCancelado: nada foi apagado.".to_owned()];
                    }
                    a || b || max
                } else {
                    false
                };
                return vec![if had {
                    tr(th, "&eยกเลิกการเลือกแล้ว", "&eMarcacao cancelada").to_owned()
                } else {
                    tr(th, "&7ไม่มีการเลือกที่ค้างอยู่", "&7Nenhuma marcacao ativa").to_owned()
                }];
            }
            // MINEVATES PATCH: /claim max draws the biggest claim that fits here and waits for /claim confirmar.
            if arg.eq_ignore_ascii_case("max") {
                let now = c::now_secs();
                let left = free(st, k);
                let session = st.sessions.entry(k.clone()).or_default();
                if now < session.last_max_at + 2 {
                    return vec!["&eEspere um instante e tente de novo".to_owned()];
                }
                session.last_max_at = now;
                session.pending = None;
                let me = p.get_name();
                // No preview of a claim that would be refused for touching the spawn or the arena
                let res = st.book.max_square_radius(&st.cfg, k, dim, *x, *z, left).and_then(|ms| {
                    let (a, b) = land::square_around(*x, *z, ms.side);
                    regions_allow(k, dim, a, b).map(|()| ms)
                });
                // Light up whoever is in the way, and up to 3 claims in all
                let mut near: Vec<Claim> = st.book.nearby(dim, *x, *z, st.cfg.view_radius).into_iter().take(3).cloned().collect();
                let blocker = res.as_ref().ok().and_then(|ms| ms.blocking_claim).and_then(|id| st.book.claims.iter().find(|cl| cl.id == id)).cloned();
                if let Some(cl) = &blocker
                    && !near.iter().any(|n| n.id == cl.id)
                {
                    near.truncate(2);
                    near.push(cl.clone());
                }
                for cl in &near {
                    show(st, p, cl);
                }
                return vec![match res {
                    Ok(ms) => {
                        let ((x1, z1), (x2, z2)) = land::square_around(*x, *z, ms.side);
                        let session = st.sessions.entry(k.clone()).or_default();
                        (session.first, session.resize) = (None, None);
                        session.pending = Some(Pending { dim: dim.clone(), rect: (x1, z1, x2, z2), until: now + PENDING_SECS });
                        land::max_fits_text(&ms, blocker.as_ref().map(|cl| cl.owner_name.as_str()), &me, left, &land::preview_code(dim, (x1, z1, x2, z2)))
                    }
                    Err(land::Problem::Overlaps(who)) => {
                        let own = who.eq_ignore_ascii_case(&me);
                        if st.book.at(dim, *x, *z).is_some() {
                            let whose = if own { "em um terreno seu".to_owned() } else { format!("no terreno de &e{who}") };
                            land::max_blocked_text(&format!("voce ja esta {whose}"), "va para uma area livre e use &b/claim max")
                        } else {
                            let whose = if own { "de outro terreno seu".to_owned() } else { format!("do terreno de &e{who}") };
                            land::max_blocked_text(&format!("muito perto {whose}"), "afaste-se alguns blocos e use &b/claim max")
                        }
                    }
                    Err(land::Problem::NeedBlocks(n)) => land::max_blocked_text(
                        &format!("faltam {} blocos no seu saldo", land::thousands(n)),
                        "jogue mais um pouco: voce ganha blocos por tempo online",
                    ),
                    Err(land::Problem::TooNarrow(_) | land::Problem::TooSmall(_)) => {
                        land::max_blocked_text("seu saldo nao chega ao tamanho minimo", "jogue mais um pouco: voce ganha blocos por tempo online")
                    }
                    Err(land::Problem::Protected(id)) => land::max_blocked_text(
                        &format!("o maior que voce pode fazer encosta em uma area protegida do servidor ({id})"),
                        "afaste-se ou crie um menor com &b/claim criar <tamanho>",
                    ),
                    Err(land::Problem::TooMany(n)) => {
                        land::max_blocked_text(&format!("voce ja tem o limite de {n} terrenos"), "apague um com &b/claim apagar &fou aumente um que ja tem")
                    }
                    Err(e) => problem(th, &e),
                }];
            }
            // MINEVATES PATCH: an unknown word used to create a claim of the default size
            let size = match (arg.eq_ignore_ascii_case("criar"), rest.first()) {
                (true, None) => Ok(st.cfg.claim_radius * 2 + 1),
                (true, Some(n)) => n.parse::<i32>(),
                (false, _) => arg.parse::<i32>(),
            };
            let Ok(size) = size else {
                return vec![format!("&cNao entendi &f/claim {}\n &7Veja as opcoes: [[&b/claim|/claim]]", w.join(" ").replace(['[', ']', '|', '&'], ""))];
            };
            // MINEVATES PATCH: it used to be cut down to the limit, and the player paid for a claim they did not ask for
            if size > land::MAX_SIDE {
                let max = land::thousands(i64::from(land::MAX_SIDE));
                return vec![format!("&cNada foi criado: o maior terreno e de &f{max} x {max}\n &7Veja o maior que cabe aqui: [[&b/claim max|/claim max]]")];
            }
            let (a, b) = land::square_around(*x, *z, size);
            create(st, p, k, dim, a, b)
        }
        "abandonclaim" | "deleteclaim" => {
            if verb == "deleteclaim" && !is_admin(sender) {
                return Vec::new();
            }
            let Some((_, dim, x, z)) = &spot else { return ingame() };
            let id = if verb == "deleteclaim" { st.book.at_id(dim, *x, *z) } else { mine(st) };
            // MINEVATES PATCH: the same removal as `/claim apagar`
            id.and_then(|id| remove(st, player.as_ref(), id)).map_or_else(no_claim, |line| vec![line])
        }
        "abandonallclaims" => {
            let Some((k, ..)) = &spot else { return ingame() };
            if arg != "confirm" {
                return vec![format!("&e{} &f/claim apagar todos confirmar", tr(th, "ยกเลิกที่ดินทั้งหมดของคุณ พิมพ์", "Isso remove todos os seus Terrenos. Digite"))];
            }
            let n = st.book.remove_all(k);
            st.dirty = true;
            if let Some(p) = &player {
                if let Some(session) = st.sessions.get_mut(k) {
                    session.pinned.clear();
                    clear_center_marks(p, session);
                }
            }
            vec![format!("&a{} {n} {}", tr(th, "ยกเลิกที่ดินแล้ว", "Removidos"), tr(th, "ที่", "Terrenos"))]
        }
        "trust" | "containertrust" | "accesstrust" | "untrust" => {
            if spot.is_none() {
                return ingame();
            }
            let Some(id) = mine(st) else { return no_claim() };
            let target = match arg.to_lowercase() {
                t if t == "clan" => land::CLAN.to_owned(),
                t => t,
            };
            if target.is_empty() || !(valid_target(&target) || (verb == "untrust" && target == "all")) {
                let new = if verb == "untrust" { "remover" } else { "amigo" };
                return vec![format!("&e{}: &f/claim {new} <{}|cla|publico>", tr(th, "วิธีใช้", "Uso"), tr(th, "ชื่อผู้เล่น", "nome"))];
            }
            let Some(cl) = st.book.get_mut(id) else { return no_claim() };
            let line = match verb {
                "untrust" if target == "all" => {
                    cl.trust.clear();
                    tr(th, "&aถอนสิทธิ์ทุกคนในที่ดินนี้แล้ว", "&aAgora ninguem mais tem permissao aqui").to_owned()
                }
                "untrust" => {
                    cl.trust.remove(&target);
                    format!("&a{} {target}", tr(th, "ถอนสิทธิ์แล้ว:", "Permissao removida:"))
                }
                _ => {
                    let (level, what) = match verb {
                        "trust" => (land::BUILD, tr(th, "สร้างและใช้ของได้", "pode construir e usar tudo")),
                        "containertrust" => (land::CONTAINER, tr(th, "เปิดหีบและใช้ของได้", "pode abrir baus")),
                        _ => (land::ACCESS, tr(th, "ใช้ประตู ปุ่ม และเตียงได้", "pode usar portas, botoes e camas")),
                    };
                    cl.trust.insert(target.clone(), level);
                    if target == land::CLAN {
                        format!("&a{} {what}", tr(th, "สมาชิกแคลนของคุณ", "Os membros do seu clan"))
                    } else {
                        format!("&a{target} {what}")
                    }
                }
            };
            st.dirty = true;
            vec![line]
        }
        "trustlist" | "claiminfo" => {
            let Some((_, dim, x, z)) = &spot else { return ingame() };
            let Some(cl) = st.book.at(dim, *x, *z).cloned() else {
                return vec![tr(th, "&7ตรงนี้ยังไม่มีใครจอง", "&7Ninguem criou Terreno aqui").to_owned()];
            };
            let names = |level: u8| cl.trust.iter().filter(|(_, l)| **l == level).map(|(n, _)| if n == land::CLAN { "clan" } else { n.as_str() }).collect::<Vec<_>>().join(", ");
            if !th {
                // MINEVATES PATCH: one labelled fact per line
                let mut text = format!(
                    "&a&lTerreno de {}\n &7Tamanho: &f{} x {} &7({} blocos)\n &7De &f{}, {} &7ate &f{}, {}",
                    cl.owner_name, cl.x2 - cl.x1 + 1, cl.z2 - cl.z1 + 1, land::thousands(cl.area()), cl.x1, cl.z1, cl.x2, cl.z2
                );
                for (level, label) in [(land::BUILD, "Podem construir"), (land::CONTAINER, "Podem abrir baus"), (land::ACCESS, "Podem usar portas")] {
                    let list = names(level);
                    if !list.is_empty() {
                        text.push_str(&format!("\n &7{label}: &f{list}"));
                    }
                }
                if cl.trust.is_empty() {
                    text.push_str("\n &7Ninguem alem do dono pode mexer aqui");
                }
                if cl.explosions {
                    text.push_str("\n &eExplosoes quebram blocos aqui");
                }
                if let Some(p) = &player {
                    show(st, p, &cl);
                }
                return vec![text];
            }
            let mut out = vec![format!("&e{} {}", tr(th, "ที่ดินของ", "Terreno de"), describe(th, &cl))];
            for (level, label) in [(land::BUILD, tr(th, "สร้างได้", "construir")), (land::CONTAINER, tr(th, "เปิดหีบได้", "baus")), (land::ACCESS, tr(th, "ใช้ประตูได้", "acesso"))] {
                let list = names(level);
                if !list.is_empty() {
                    out.push(format!("&7{label}: &f{list}"));
                }
            }
            if cl.explosions {
                out.push(format!("&7{}", tr(th, "เจ้าของเปิดให้ระเบิดทำลายได้", "o dono permite explosoes")));
            }
            if let Some(p) = &player {
                show(st, p, &cl);
            }
            out
        }
        "claimslist" | "claimlist" => {
            let Some((k, ..)) = &spot else { return ingame() };
            if !th {
                let own: Vec<&Claim> = st.book.claims.iter().filter(|cl| &cl.owner == k).collect();
                let mut text = format!("&a&lSeus terrenos: {}\n &7Saldo: &f{} &7blocos livres, &f{} &7em uso", own.len(), land::thousands(free(st, k)), land::thousands(st.book.used(k)));
                for cl in own {
                    let world = if land::short(&cl.dim) == "overworld" { String::new() } else { format!(" &7em {}", land::short(&cl.dim)) };
                    text.push_str(&format!("\n &b{} x {} &7perto de &f{}, {}{world}", cl.x2 - cl.x1 + 1, cl.z2 - cl.z1 + 1, (cl.x1 + cl.x2) / 2, (cl.z1 + cl.z2) / 2));
                }
                return vec![text];
            }
            let mut out = vec![format!(
                "&7{} &f{} &7· {} &f{}",
                tr(th, "บล็อกจองเหลือ", "blocos de Terreno restantes"), free(st, k), tr(th, "ใช้ไป", "usados"), st.book.used(k)
            )];
            out.extend(st.book.claims.iter().filter(|cl| &cl.owner == k).map(|cl| {
                format!("&7#{} {} &f{},{} &7{}x{}", cl.id, land::short(&cl.dim), (cl.x1 + cl.x2) / 2, (cl.z1 + cl.z2) / 2, cl.x2 - cl.x1 + 1, cl.z2 - cl.z1 + 1)
            }));
            out
        }
        "claimexplosions" => {
            if spot.is_none() {
                return ingame();
            }
            let Some(cl) = mine(st).and_then(|id| st.book.get_mut(id)) else { return no_claim() };
            cl.explosions = !cl.explosions;
            let on = cl.explosions;
            st.dirty = true;
            vec![format!("&a{} {}", tr(th, "ระเบิดในที่ดินนี้:", "Explosoes neste Terreno:"), if on { tr(th, "ทำลายได้", "permitidas") } else { tr(th, "กันไว้", "bloqueadas") })]
        }
        "ignoreclaims" => {
            if !is_admin(sender) {
                return Vec::new();
            }
            let Some((k, ..)) = &spot else { return ingame() };
            let on = if st.ignoring.remove(k) { false } else { st.ignoring.insert(k.clone()) };
            vec![format!("&e{} {}", tr(th, "ข้ามการป้องกันที่ดิน:", "Ignorando Terrenos:"), if on { tr(th, "เปิด", "ligado") } else { tr(th, "ปิด", "desligado") })]
        }
        "adjustclaimblocks" => {
            if !is_admin(sender) {
                return Vec::new();
            }
            let (Some(target), Some(amount)) = (w.first(), w.get(1).and_then(|s| s.parse::<i64>().ok())) else {
                return vec![format!("&e{}: &f/adjustclaimblocks <{}> <±{}>", tr(th, "วิธีใช้", "Uso"), tr(th, "ผู้เล่น", "jogador"), tr(th, "จำนวน", "quantidade"))];
            };
            let k = match server.get_player_by_name(target) {
                Some(p) => {
                    st.ledgers.entry(key(&p)).or_default().name = p.get_name();
                    Some(key(&p))
                }
                None => st.ledgers.iter().find(|(_, l)| l.name.eq_ignore_ascii_case(target)).map(|(k, _)| k.clone()),
            };
            let Some(k) = k else { return vec![format!("&c{} {target}", tr(th, "ไม่พบผู้เล่น", "Nenhum jogador chamado"))] };
            let ledger = st.ledgers.entry(k.clone()).or_default();
            ledger.bonus = (ledger.bonus + amount.clamp(-10_000_000, 10_000_000)).clamp(-10_000_000, 10_000_000);
            st.dirty = true;
            vec![format!("&a{target}: {} &f{}", tr(th, "บล็อกจองเหลือ", "blocos de Terreno restantes"), free(st, &k))]
        }
        "transferclaim" => {
            if !is_admin(sender) {
                return Vec::new();
            }
            let Some((_, dim, x, z)) = &spot else { return ingame() };
            let Some(to) = server.get_player_by_name(arg) else { return vec![format!("&c{} {arg}", tr(th, "ไม่พบผู้เล่นออนไลน์ชื่อ", "Nenhum jogador online chamado"))] };
            let Some(cl) = st.book.at_id(dim, *x, *z).and_then(|id| st.book.get_mut(id)) else { return no_claim() };
            cl.owner = key(&to);
            cl.owner_name = to.get_name();
            st.dirty = true;
            vec![format!("&a{} {}", tr(th, "โอนที่ดินให้", "O Terreno agora pertence a"), to.get_name())]
        }
        "reload" => {
            if !is_admin(sender) {
                return Vec::new();
            }
            st.cfg = load();
            // MINEVATES PATCH: the size in the shovel bar was worked out with the old file
            for session in st.sessions.values_mut() {
                session.last_max_sq = None;
            }
            vec![format!("&a{}", tr(st.cfg.thai(), "โหลดไฟล์ตั้งค่าใหม่แล้ว", "Configuracao recarregada"))]
        }
        "version" => vec![format!("&fClaims {VERSION}")],
        _ if !th => match &spot {
            Some((k, ..)) => vec![land::menu_text(free(st, k), mine(st).is_some())],
            None => ingame(),
        },
        _ => vec![
            format!("&eClaims: {}", tr(th, "คลิกขวาสองมุมด้วยพลั่วจองที่ดิน (/claim pa) เพื่อจองที่ดิน คลิกด้วยไม้ (stick) เพื่อดูเจ้าของ", "clique com o botao direito em dois cantos com a Pa de Terreno (/claim pa) para criar um Terreno, ou use um graveto para inspecionar")),
            "&f/claim [max|criar|pa|ver|cancelar|info|lista|amigo|remover|explosoes|apagar]".to_owned(),
        ],
    }
}

/// One of the commands; `"claims"` takes the verb from the first word.
/// MINEVATES PATCH: static Brigadier literals + named arguments give native in-game Tab
/// autocomplete without `.suggest()` (which panics Pumpkin 0.2.2 on TTY consoles).
struct Cmd {
    verb: &'static str,
    fixed: Option<&'static str>,
    arg_key: &'static str,
}

impl Cmd {
    const fn plain(verb: &'static str, arg_key: &'static str) -> Self {
        Self { verb, fixed: None, arg_key }
    }

    const fn fixed(verb: &'static str, fixed: &'static str) -> Self {
        Self { verb, fixed: Some(fixed), arg_key: "args" }
    }
}

impl CommandHandler for Cmd {
    fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let mut w = c::words(&args, self.arg_key);
        let verb = if self.verb == NS {
            if let Some(sub) = self.fixed {
                sub.to_owned()
            } else if w.is_empty() {
                String::new()
            } else {
                w.remove(0).to_lowercase()
            }
        } else {
            if let Some(arg) = self.fixed {
                w.insert(0, arg.to_owned());
            }
            self.verb.to_owned()
        };
        let lines = {
            let Some(mut guard) = try_lock() else { return Ok(0) };
            let Some(st) = guard.as_mut() else { return Ok(0) };
            run(st, &server, &sender, &verb, &w)
        };
        for line in lines {
            super::debug(&format!("resposta: {}", c::plain(&land::unmark(&line)).replace('\n', " |")));
            sender.send_message(rich(&format!("{PREFIX}{line}")));
        }
        Ok(1)
    }
}

pub(super) fn register(context: &Context) {
    // No `.suggest()`: Pumpkin 0.2.2 panics when a console that is a TTY asks a WASM plugin for suggestions.
    // MINEVATES PATCH: static Brigadier literals and named arguments give native Tab autocomplete safely.
    let greedy = |name: &str| CommandNode::argument(name, &ArgumentType::String(StringType::Greedy));
    let mut root = Command::new(&[NS.to_owned()], "Terrenos. Use /claim ajuda").execute(Cmd::plain(NS, "args"));
    // MINEVATES PATCH: Tab after `/claims` does not teach the old verbs; `/claims trust <name>` and the others still work
    // through the free text below, and players are shown `/claim`.
    root = root.then(CommandNode::literal("version").execute(Cmd::fixed(NS, "version")));
    root = root.then(greedy("args").execute(Cmd::plain(NS, "args")));
    context.register_command(root, &format!("{NS}:claim"));

    // MINEVATES PATCH: the one command players are shown; the old ones are caught by `OnOldCommand`
    let mut cmd = Command::new(&["claim".to_owned()], "Protege a sua base. Todos os comandos: /claim ajuda").execute(Cmd::plain("claim", "args"));
    for lit in ["ajuda", "max", "cancelar", "pa", "ver", "info", "lista", "explosoes"] {
        cmd = cmd.then(CommandNode::literal(lit).execute(Cmd::fixed("claim", lit)));
    }
    for (lit, arg_key) in [("criar", "tamanho"), ("amigo", "jogador"), ("remover", "jogador"), ("apagar", "confirmar"), ("confirmar", "previa")] {
        let with_arg = Cmd { verb: "claim", fixed: Some(lit), arg_key };
        cmd = cmd.then(CommandNode::literal(lit).execute(Cmd::fixed("claim", lit)).then(greedy(arg_key).execute(with_arg)));
    }
    cmd = cmd.then(greedy("tamanho").execute(Cmd::plain("claim", "tamanho")));
    context.register_command(cmd, &format!("{NS}:claim"));
    for verb in ADMIN_VERBS {
        let about = match *verb {
            "deleteclaim" => "Staff: apaga o terreno onde voce esta",
            "ignoreclaims" => "Staff: liga ou desliga mexer em qualquer terreno",
            "adjustclaimblocks" => "Staff: muda o saldo de blocos de um jogador",
            _ => "Staff: passa o terreno para outro jogador",
        };
        let cmd = Command::new(&[(*verb).to_owned()], about)
            .execute(Cmd::plain(verb, "args"))
            .then(greedy("args").execute(Cmd::plain(verb, "args")));
        context.register_command(cmd, &format!("{NS}:admin"));
    }
}
