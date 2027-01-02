//! MINEVATES PATCH: new file. Leads a player to their last grave (#194): an arrow over the hotbar and, when close
//! enough, a beam of light. The beam is a fake beacon only the owner is sent: no block of the world changes.
use std::collections::HashMap;

use mcsv_common as c;
use pumpkin_plugin_api::Server;
use pumpkin_plugin_api::common::BlockPos;
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::world::{World, get_block_by_name, get_block_state_by_id};

use crate::defs::{self, Bloco, Grave};
use crate::plugin::State;

/// Ticks between two looks at each player who has a grave to find.
pub(crate) const PASSO: u64 = 5;
/// The same text is sent again after this long (the game shows it for 3 s), and a new distance waits as long. A new
/// direction only waits `VIRA`. The bar has one line for all plugins, and nothing tells this one that another just wrote
/// on it: such a warning stays for up to this long, not always long enough to read.
const REPETE: u64 = 40;
const VIRA: u64 = 10;
/// No ground for the beam (deep water, steep rock): it is looked for again after this long, for it means many columns.
const SEM_LUGAR: u64 = 200;
/// With the eyes closer than this to a fake block the beam goes away, for a player reaches 4.5; it comes back farther.
const PERTO: f64 = 5.5;
const VOLTA: f64 = 9.0;
/// This close to the grave the distance is told twice as often.
const CHEGANDO: f64 = 24.0;

/// What one player is being shown.
pub(crate) struct Guia {
    grave: u64,
    /// The way last shown and the tick it was sent.
    barra: Option<(usize, u64)>,
    /// Where the beam goes, and whether the player is seeing it.
    lugar: Option<(i32, i32, i32)>,
    aceso: bool,
    /// The next tick to look at the beam's ground.
    olhar: u64,
}

pub(crate) fn on_tick(st: &mut State, server: &Server) {
    if !st.cfg.guia || (st.yard.graves.is_empty() && st.guias.is_empty()) {
        if !st.guias.is_empty() {
            fim(st, server);
        }
        return;
    }
    let mut antes = std::mem::take(&mut st.guias);
    let State { yard, guias, blocos, tick, .. } = st;
    for p in server.get_all_players() {
        let k = c::game::key(&p);
        let velho = antes.remove(&k);
        let Some(g) = defs::a_guiar(&yard.graves, &k) else {
            if let Some(mut s) = velho {
                apagar(&mut s, &p);
            }
            continue;
        };
        // Dead or not logged in: nothing on the screen yet
        if p.get_health() <= 0.0 || c::awaiting_login(&p) {
            if let Some(mut s) = velho {
                limpar_feixe(&mut s, &p);
                // Kept: the same grave is not announced again after a death that made no new one
                guias.insert(k, s);
            }
            continue;
        }
        let mut s = match velho {
            Some(s) if s.grave == g.id => s,
            outro => {
                if let Some(mut s) = outro {
                    limpar_feixe(&mut s, &p);
                }
                avisar(&p);
                Guia { grave: g.id, barra: None, lugar: None, aceso: false, olhar: 0 }
            }
        };
        guiar(blocos, *tick, server, &p, g, &mut s);
        guias.insert(k, s);
    }
}

/// Everything shown goes away: switched off, or the plugin is unloaded.
pub(crate) fn fim(st: &mut State, server: &Server) {
    let mut guias = std::mem::take(&mut st.guias);
    for p in server.get_all_players() {
        if let Some(s) = guias.get_mut(&c::game::key(&p)) {
            apagar(s, &p);
        }
    }
}

fn avisar(p: &Player) {
    let botao = c::color("&e[Esconder]").click_run_command("/tumulo esconder").hover_show_text(c::color("&7Tira a seta e o feixe"));
    p.send_system_message(c::color("&8[&7Graves&8]&r &fA barra acima dos itens leva ate o seu tumulo. ").add_child(botao), false);
}

/// Another line of this plugin is on the bar: leave it there for a while.
pub(crate) fn esperar(st: &mut State, p: &Player) {
    let depois = st.tick + REPETE;
    if let Some((_, quando)) = st.guias.get_mut(&c::game::key(p)).and_then(|s| s.barra.as_mut()) {
        *quando = depois;
    }
}

fn guiar(blocos: &mut HashMap<u16, Bloco>, tick: u64, server: &Server, p: &Player, g: &Grave, s: &mut Guia) {
    let world = p.get_world();
    let aqui = world.get_dimension() == g.world;
    if !aqui {
        // The client forgot the blocks of the world it left
        s.aceso = false;
        s.olhar = 0;
    }
    // The claim shovel has the bar for itself, and a block sent or taken back here could make a hole in the lines it shows
    if com_pa_de_terreno(p) {
        s.barra = None;
        return;
    }
    let pos = p.get_position();
    let (jeito, texto) = if aqui { defs::seta(g, pos, p.get_yaw(), world.get_min_y(), s.barra.map(|(j, _)| j)) } else { (12, defs::outro_mundo(&g.world)) };
    let repete = if aqui && c::game::dist2(pos, (g.x, g.y, g.z)) < CHEGANDO * CHEGANDO { REPETE / 2 } else { REPETE };
    if s.barra.is_none_or(|(j, quando)| tick >= quando + if j == jeito { repete } else { VIRA }) {
        c::action_bar(p, &texto);
        s.barra = Some((jeito, tick));
    }
    // Nether: its roof would stop the light
    if aqui && g.world != "minecraft:the_nether" {
        iluminar(blocos, tick, server, p, &world, g, pos, s);
    }
}

fn com_pa_de_terreno(p: &Player) -> bool {
    p.get_inventory_item(p.get_selected_slot()).is_some_and(|i| i.has_custom_data("claims", "tool"))
}

#[allow(clippy::too_many_arguments)]
fn iluminar(blocos: &mut HashMap<u16, Bloco>, tick: u64, server: &Server, p: &Player, world: &World, g: &Grave, pos: (f64, f64, f64), s: &mut Guia) {
    let (gx, gz) = (g.x.floor() as i32, g.z.floor() as i32);
    // Only where the client has the chunks, or the fake blocks would be lost
    let chunks = p.as_java().map_or(2, |j| j.get_settings().view_distance).min(server.get_view_distance());
    let alcance = f64::from((i32::from(chunks) - 1) * 16);
    if (g.x - pos.0).hypot(g.z - pos.2) > alcance {
        limpar_feixe(s, p);
        return;
    }
    // From the eyes, swimming (0.4 up) or standing (1.62), to the closest of the fake blocks, the 3x3 base included
    let ate = |(x, y, z): (i32, i32, i32)| {
        let fora = |a: f64, b: f64, de: i32, ate: i32| (f64::from(de) - b).max(a - f64::from(ate)).max(0.0);
        c::game::dist2((fora(pos.0, pos.0, x - 1, x + 2), fora(pos.1 + 0.4, pos.1 + 1.62, y - 1, y + 1), fora(pos.2, pos.2, z - 1, z + 2)), (0.0, 0.0, 0.0))
    };
    let perto = |s: &Guia, f| ate(f) < if s.aceso { PERTO * PERTO } else { VOLTA * VOLTA };
    if s.lugar.is_some_and(|f| perto(s, f)) {
        limpar_feixe(s, p);
        return;
    }
    if tick < s.olhar {
        return;
    }
    // Checked again each time: the ground may have changed, and the client may have dropped the chunk. The same block
    // sent twice changes nothing on the screen.
    let lugar = achar_lugar(blocos, world, gx, gz, s.lugar);
    // A chunk still loading (back by /home or a portal) is not "no ground": look again soon
    let carregando = || [(-5, -5), (-5, 5), (5, -5), (5, 5)].iter().any(|(a, b)| world.get_chunk((gx + a) >> 4, (gz + b) >> 4).is_none());
    s.olhar = tick + if lugar.is_some() || carregando() { REPETE } else { SEM_LUGAR };
    if lugar != s.lugar {
        limpar_feixe(s, p);
        s.lugar = lugar;
    }
    let Some(f) = lugar.filter(|f| !perto(s, *f)) else { return };
    let id = |nome: &str| get_block_by_name(nome).map(|b| b.default_state_id);
    let (Some(farol), Some(base)) = (id("beacon"), id("iron_block")) else { return };
    for b in blocos_da_base(f) {
        p.send_block_change(b, base);
    }
    p.send_block_change(BlockPos { x: f.0, y: f.1, z: f.2 }, farol);
    s.aceso = true;
}

/// Where the beam goes: where it is (`atual`) while the ground there is the same, or the closest flat ground, so that only
/// the beacon is seen, or else the closest place the base fits.
fn achar_lugar(blocos: &mut HashMap<u16, Bloco>, world: &World, gx: i32, gz: i32, atual: Option<(i32, i32, i32)>) -> Option<(i32, i32, i32)> {
    let min_y = world.get_min_y();
    let mut na_coluna = |x: i32, z: i32| {
        defs::lugar_do_feixe(x, z, world.get_top_block_y(x, z), min_y, &mut |x, y, z| {
            let id = world.get_block_state_id(BlockPos { x, y, z });
            *blocos.entry(id).or_insert_with(|| tipo(id))
        })
    };
    if atual.is_some_and(|(x, y, z)| na_coluna(x, z).is_some_and(|(novo, _)| novo == y)) {
        return atual;
    }
    let mut torto = None;
    for (x, z) in defs::colunas(gx, gz) {
        match na_coluna(x, z) {
            Some((y, true)) => return Some((x, y, z)),
            Some((y, false)) => torto = torto.or(Some((x, y, z))),
            None => {}
        }
    }
    torto
}

fn tipo(id: u16) -> Bloco {
    match get_block_state_by_id(id) {
        Some(b) if b.opacity < 15 => Bloco::Passa,
        // Not `is_full_cube`: mud and soul sand are a little lower, and a swamp would have no beam.
        // u16::MAX: no block entity
        Some(b) if b.block_entity_type == u16::MAX => Bloco::Cheio,
        _ => Bloco::Outro,
    }
}

fn blocos_da_base((x, y, z): (i32, i32, i32)) -> impl Iterator<Item = BlockPos> {
    (-1..=1).flat_map(move |a| (-1..=1).map(move |b| BlockPos { x: x + a, y: y - 1, z: z + b }))
}

/// Bar and beam off.
fn apagar(s: &mut Guia, p: &Player) {
    if s.barra.take().is_some() {
        c::action_bar(p, "");
    }
    limpar_feixe(s, p);
}

fn limpar_feixe(s: &mut Guia, p: &Player) {
    if std::mem::take(&mut s.aceso)
        && let Some(f) = s.lugar
    {
        p.reset_block_change(BlockPos { x: f.0, y: f.1, z: f.2 });
        for b in blocos_da_base(f) {
            p.reset_block_change(b);
        }
    }
}
