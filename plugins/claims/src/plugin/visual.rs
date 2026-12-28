//! Claim lines on the ground (glass only the player sees), live preview and action-bar HUD. MINEVATES PATCH: new file.
use std::collections::HashMap;

use mcsv_common as c;
use pumpkin_plugin_api::common::BlockPos;
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::scheduler::SchedulerExt;
use pumpkin_plugin_api::world::World;
use pumpkin_plugin_api::Server;

use crate::land::{self, Claim, Ground, Problem};

use super::tool::holding_exclusive_shovel;
use super::{ClanFor, Session, State, clan_tag, free, key, save, short_problem, tr, try_lock};

/// MINEVATES PATCH: how far the line of a neighbor, of a pinned claim and of a preview is drawn.
const NEAR_DIST: i32 = 32;

#[derive(Copy, Clone, PartialEq, Eq)]
pub(super) enum Relation {
    Mine,
    Clan,
    Trusted,
    Other,
}

/// MINEVATES PATCH: single-pass relation, owner clan tag, and access check without duplicate IPC calls.
fn inspect_claim_fields(
    st: &mut State,
    k: &str,
    owner: &str,
    direct_level: u8,
    clan_level: u8,
    public_level: u8,
) -> (Relation, Option<String>, bool) {
    let owner_tag = clan_tag(st, owner, ClanFor::Show);
    if owner == k {
        return (Relation::Mine, owner_tag, true);
    }
    let same = owner_tag.is_some() && owner_tag == clan_tag(st, k, ClanFor::Show);
    if same {
        return (Relation::Clan, owner_tag, direct_level > 0 || clan_level > 0 || public_level > 0);
    }
    if direct_level > 0 {
        return (Relation::Trusted, owner_tag, true);
    }
    (Relation::Other, owner_tag, public_level > 0)
}

/// MINEVATES PATCH: format action bar with explicit role label, owner name, clan tag, and colorblind-safe palette.
fn format_claim_bar(
    th: bool,
    rel: Relation,
    owner_name: &str,
    owner_tag: Option<&str>,
    has_access: bool,
    dims: Option<(i32, i32)>,
    balance: Option<i64>,
    ignoring: bool,
) -> String {
    let tag_suffix = owner_tag
        .filter(|t| !t.is_empty())
        .map_or_else(String::new, |t| format!(" &7[{t}&7]"));
    let dim_suffix = dims.map_or_else(String::new, |(w, d)| format!(" &7({w}x{d})"));
    let access_suffix = if has_access { " &7(acesso)" } else { "" };
    let admin_suffix = if ignoring && rel != Relation::Mine { " &c[Admin]" } else { "" };
    match rel {
        Relation::Mine => {
            let bal = balance.map_or_else(String::new, |left| format!(" &7| Saldo: &f{}", land::thousands(left)));
            format!("&b[Seu] &f{}{tag_suffix}{dim_suffix}{bal}", tr(th, "ที่ดินของคุณ", "Seu terreno"))
        }
        Relation::Clan => {
            let prefix = match owner_tag.filter(|t| !t.is_empty()) {
                Some(t) => format!("&9[Cla {t}&9] &f"),
                None => "&9[Cla] &f".to_owned(),
            };
            format!("{prefix}{} {owner_name}{access_suffix}{dim_suffix}{admin_suffix}", tr(th, "ที่ดินของ", "Terreno de"))
        }
        Relation::Trusted => {
            format!("&e[Amigo] &f{} {owner_name}{tag_suffix}{dim_suffix}{admin_suffix}", tr(th, "ที่ดินของ", "Terreno de"))
        }
        Relation::Other => {
            format!("&6[Outro] &f{} {owner_name}{tag_suffix}{access_suffix}{dim_suffix}{admin_suffix}", tr(th, "ที่ดินของ", "Terreno de"))
        }
    }
}

/// MINEVATES PATCH: optional relation-specific center marker block state ID.
fn center_block_for_rel(st: &State, rel: Relation) -> u16 {
    match rel {
        Relation::Mine => st.mark_mine,
        Relation::Clan | Relation::Trusted => st.mark_clan,
        Relation::Other => st.mark_other,
    }
}

/// MINEVATES PATCH: 10-second cache of `get_top_block_y` per `dim -> (x, z)` (only used when `center_markers = true`).
fn cached_top_y(st: &mut State, world: &World, dim: &str, x: i32, z: i32, now: u64) -> i32 {
    if let Some(&(y, until)) = st.top_y_cache.get(dim).and_then(|m| m.get(&(x, z))) {
        if until > now {
            return y;
        }
    }
    let dim_map = st.top_y_cache.entry(dim.to_owned()).or_default();
    if dim_map.len() >= 4096 {
        dim_map.clear();
    }
    let y = world.get_top_block_y(x, z);
    dim_map.insert((x, z), (y, now + 10));
    y
}

/// MINEVATES PATCH: only place the fake center marker where a full block stands, by the same rule as the lines: never in
/// place of a plant, snow or something usable.
fn safe_for_center_mark(st: &mut State, world: &World, pos: BlockPos) -> bool {
    matches!(ground_of(st, world.get_block_state_id(pos)), Ground::Safe | Ground::Log)
}

/// MINEVATES PATCH: most border blocks (glass and the light under it) shown to one player at a time.
const MAX_BORDER_BLOCKS: usize = 2048;
const BORDER_PREVIEW_OK: usize = 4;
const BORDER_PREVIEW_BAD: usize = 5;
/// MINEVATES PATCH: a drawing per `border_ids` entry, so nobody has to tell the colours apart: whole = yours,
/// with gaps = someone close, zebra = somebody else's.
const BORDER_LINES: [land::Line; 6] =
    [land::Line::Solid, land::Line::Dashed, land::Line::Dotted, land::Line::Zebra, land::Line::Solid, land::Line::Dotted];

fn border_index(rel: Relation) -> usize {
    match rel {
        Relation::Mine => 0,
        Relation::Clan => 1,
        Relation::Trusted => 2,
        Relation::Other => 3,
    }
}

/// MINEVATES PATCH: add the outline of a rectangle to `out` as glass (edges) and concrete (corners, black parts) in place of
/// the ground, over a light so the colour stays clean and shows at night. Only full blocks are replaced, so what the player
/// walks on keeps its shape.
#[allow(clippy::too_many_arguments)]
fn border_rect(st: &mut State, world: &World, dim: &str, rect: (i32, i32, i32, i32), at: (i32, i32), dist: i32, now: u64, kind: usize, out: &mut HashMap<(i32, i32, i32), u16>) {
    let (edge, corner, carpet) = st.border_ids[kind];
    if edge == 0 || corner == 0 {
        return;
    }
    let black_carpet = st.border_ids[BORDER_PREVIEW_BAD].2;
    let floor = world.get_min_y();
    for (x, z, is_corner) in land::outline_rect(rect.0, rect.1, rect.2, rect.3, 1, Some(at), dist, MAX_BORDER_BLOCKS / 2) {
        if out.len() >= MAX_BORDER_BLOCKS {
            return;
        }
        let cell = land::line_cell(BORDER_LINES[kind], rect, x, z);
        if cell == land::Cell::Gap {
            continue;
        }
        let ground = column(st, world, dim, x, z, floor, now);
        st.draw_missing |= ground.is_none();
        st.draw_cols.push((x, z, ground));
        let Some((y, surface)) = ground else { continue };
        let block = match (surface, cell) {
            (Surface::None, _) => continue,
            (Surface::Carpet, land::Cell::Black) => black_carpet,
            (Surface::Carpet, _) => carpet,
            (_, land::Cell::Black) => st.border_black,
            // Black glass over a light would be grey
            _ if kind == BORDER_PREVIEW_BAD || is_corner => corner,
            _ => edge,
        };
        if block == 0 {
            continue;
        }
        // The preview was drawn first and stays on top of the claims
        if kind >= BORDER_PREVIEW_OK {
            out.insert((x, y, z), block);
        } else {
            out.entry((x, y, z)).or_insert(block);
        }
        if surface == Surface::LitBlock && block == edge && st.border_base != 0 && out.len() < MAX_BORDER_BLOCKS {
            out.entry((x, y - 1, z)).or_insert(st.border_base);
        }
    }
}

/// MINEVATES PATCH: what a border may draw in a column, once the ground is found.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Surface {
    /// Water, a slab, a chest: nothing is drawn, but this is where the ground is.
    None,
    /// A full block that glass stands in for.
    Block,
    /// The same, with another full block under it for the light.
    LitBlock,
    /// One layer of snow: a carpet takes its place.
    Carpet,
}

/// The height of the ground in a column and what a border may draw there; `None` = no ground was found (the
/// chunk is not loaded yet, or there is only void).
pub(crate) type Column = Option<(i32, Surface)>;

/// MINEVATES PATCH: blocks a border looks through, from the top of a column, before it gives up.
const COVER_DEPTH: usize = 48;
/// MINEVATES PATCH: the time one tick may spend on the lines before the players left wait for the next one. A fuse, for
/// when nobody's ground is known yet, right after a restart.
const TICK_BUDGET_US: u64 = 8_000;
/// MINEVATES PATCH: columns under the lines on screen that one tick looks at again, for all players together and for one:
/// a piston, water or an explosion moves the ground and no event says so. A border of 800 blocks is gone through in 7 s,
/// and with 100 players in 20 s.
const TICK_CHECKS: usize = 2048;
const PLAYER_CHECKS: usize = 64;
const GROUND_COLUMNS: usize = 131_072;
const GROUND_RECHECK_MS: u64 = 400;

/// MINEVATES PATCH: what a block state means to a border. Asked of the server once per state: the answer never changes.
fn ground_of(st: &mut State, id: u16) -> Ground {
    if let Some(&kind) = st.ground_kinds.get(&id) {
        return kind;
    }
    let name = pumpkin_plugin_api::world::get_block_from_state_id(id).map(|b| b.name).unwrap_or_default();
    let kind = pumpkin_plugin_api::world::get_block_state_by_id(id)
        .map_or(Ground::Other, |s| land::ground_kind(&name, s.is_air, s.is_liquid, s.collision_shapes.is_empty()));
    st.ground_kinds.insert(id, kind);
    kind
}

/// MINEVATES PATCH: the ground of a column. `get_top_block_y` is the highest block that is not air, and that
/// is grass, a flower, a layer of snow or the leaves of a tree as often as the ground.
fn scan_column(st: &mut State, world: &World, x: i32, z: i32, floor: i32) -> Column {
    let mut y = world.get_top_block_y(x, z);
    let mut covered = false;
    for _ in 0..COVER_DEPTH {
        if y < floor {
            return None;
        }
        let kind = ground_of(st, world.get_block_state_id(BlockPos { x, y, z }));
        let below = |st: &mut State| if y > floor { ground_of(st, world.get_block_state_id(BlockPos { x, y: y - 1, z })) } else { Ground::Other };
        match kind {
            Ground::Cover => {}
            // Snow that fell on a tree is cover like the leaves under it
            Ground::Snow if below(st) == Ground::Cover => {}
            Ground::Snow => return Some((y, Surface::Carpet)),
            // The top of a trunk, inside its leaves
            Ground::Log if covered => return Some((y, Surface::None)),
            Ground::Log | Ground::Safe => {
                let lit = matches!(below(st), Ground::Safe | Ground::Log);
                return Some((y, if lit { Surface::LitBlock } else { Surface::Block }));
            }
            Ground::Other => return Some((y, Surface::None)),
        }
        covered = true;
        y -= 1;
    }
    None
}

/// MINEVATES PATCH: `scan_column` behind the 10-second cache.
fn column(st: &mut State, world: &World, dim: &str, x: i32, z: i32, floor: i32, now: u64) -> Column {
    if let Some(&(found, until)) = st.border_y_cache.get(dim).and_then(|m| m.get(&(x, z)))
        && until > now
    {
        return found;
    }
    st.draw.scans += 1;
    let found = scan_column(st, world, x, z, floor);
    remember(st, dim, x, z, found, now);
    found
}

fn remember(st: &mut State, dim: &str, x: i32, z: i32, found: Column, now: u64) {
    let columns = st.border_y_cache.entry(dim.to_owned()).or_default();
    if columns.len() >= GROUND_COLUMNS {
        // MINEVATES PATCH: what is out of date goes. If that is not enough, every other one, never all: everybody would
        // look at their ground again on one tick
        columns.retain(|_, (_, until)| *until > now);
        if columns.len() >= GROUND_COLUMNS {
            let mut stays = false;
            columns.retain(|_, _| {
                stays = !stays;
                stays
            });
            st.draw.wipes += 1;
        }
    }
    // Spread the expiry, so a long border is not looked up again all in one tick. A chunk that was still
    // loading is looked at again soon, or the line would wait after a teleport.
    let keep = if found.is_some() { 10 + ((x ^ z) & 15) as u64 } else { 2 };
    columns.insert((x, z), (found, now + keep));
}

fn is_carpet(st: &State, id: u16) -> bool {
    id != 0 && st.border_ids.iter().any(|&(_, _, carpet)| id == carpet)
}

fn is_border_block(st: &State, id: u16) -> bool {
    id == st.border_base || id == st.border_black || st.border_ids.iter().any(|&(edge, corner, carpet)| id == edge || id == corner || id == carpet)
}

/// MINEVATES PATCH: did the player click a border block they are being shown? The server answers such a click
/// with the real block, so the glass is sent again right after.
pub(super) fn touch_border(server: &Server, p: &Player, pos: (i32, i32, i32)) -> bool {
    let k = key(p);
    let shown = try_lock().as_ref().and_then(|g| g.as_ref()).is_some_and(|st| {
        st.sessions.get(&k).and_then(|s| s.center_marks.get(&pos)).is_some_and(|&id| is_border_block(st, id))
    });
    if shown {
        server.schedule_delayed_task(2, move |server| resend_border(&server, &k, pos));
    }
    shown
}

fn resend_border(server: &Server, k: &str, pos: (i32, i32, i32)) {
    let Some(p) = server.get_all_players().into_iter().find(|p| key(p) == k) else { return };
    let Some(mut guard) = try_lock() else { return };
    let Some(st) = guard.as_mut() else { return };
    let Some(id) = st.sessions.get(k).and_then(|s| s.center_marks.get(&pos)).copied().filter(|id| *id != 0) else { return };
    let world = p.get_world();
    // The carpet stands in for a layer of snow, everything else for a full block
    let still_there = match ground_of(st, world.get_block_state_id(BlockPos { x: pos.0, y: pos.1, z: pos.2 })) {
        Ground::Snow => is_carpet(st, id),
        Ground::Safe | Ground::Log => !is_carpet(st, id),
        _ => false,
    };
    if still_there {
        p.send_block_change(BlockPos { x: pos.0, y: pos.1, z: pos.2 }, id);
        return;
    }
    // The click really changed the ground (a hoe, for one): look at this column again on the next tick
    if let Some(session) = st.sessions.get_mut(k) {
        session.center_marks.remove(&pos);
        session.drawn = None;
    }
    if let Some(columns) = st.border_y_cache.get_mut(&world.get_dimension()) {
        columns.remove(&(pos.0, pos.2));
    }
}

/// MINEVATES PATCH: update `session.center_marks` to match `desired`, sending only diffs to the client.
/// Returns how many block changes went to the client.
pub(super) fn sync_center_marks(p: &Player, session: &mut Session, desired: HashMap<(i32, i32, i32), u16>) -> u32 {
    let mut sent = 0;
    for (&pos, _) in &session.center_marks {
        if !desired.contains_key(&pos) {
            p.reset_block_change(BlockPos { x: pos.0, y: pos.1, z: pos.2 });
            sent += 1;
        }
    }
    for (&pos, &block) in &desired {
        if session.center_marks.get(&pos) != Some(&block) {
            p.send_block_change(BlockPos { x: pos.0, y: pos.1, z: pos.2 }, block);
            sent += 1;
        }
    }
    session.center_marks = desired;
    sent
}

/// MINEVATES PATCH: remove all client-side center marker blocks for a player.
pub(super) fn clear_center_marks(p: &Player, session: &mut Session) {
    session.drawn = None;
    if session.center_marks.is_empty() {
        return;
    }
    for (pos, _) in session.center_marks.drain() {
        p.reset_block_change(BlockPos { x: pos.0, y: pos.1, z: pos.2 });
    }
}

/// MINEVATES PATCH: anti-desync guard — restore real block and suppress re-send for 5 s.
pub(super) fn reset_center_at(p: &Player, pos: (i32, i32, i32)) {
    let Some(mut guard) = try_lock() else { return };
    let Some(st) = guard.as_mut() else { return };
    if let Some(session) = st.sessions.get_mut(&key(p)) {
        if session.center_marks.is_empty() {
            return;
        }
        if session.center_marks.remove(&pos).is_some() {
            session.drawn = None;
            session.suppressed_centers.insert(pos, c::now_secs() + 5);
            p.reset_block_change(BlockPos { x: pos.0, y: pos.1, z: pos.2 });
        }
    }
}

/// Light up the outline of a claim for one player: it is pinned for 20 seconds, and `on_tick` draws it.
pub(super) fn show(st: &mut State, p: &Player, cl: &Claim) {
    if p.get_world().get_dimension() != cl.dim {
        return;
    }
    st.sessions.entry(key(p)).or_default().pinned.insert(cl.id, c::now_secs() + 20);
}

fn send_hud(session: &mut Session, p: &Player, now: u64, text: String) {
    if now < session.last_deny_at + 2 {
        return;
    }
    if session.last_bar.0 != text || now >= session.last_bar.1 + 3 {
        c::action_bar(p, &text);
        session.last_bar = (text, now);
    }
}

/// MINEVATES PATCH: a player broke or placed a block at this column. If a line may be over it (the edge of a claim, or
/// somebody's preview), the ground is looked at again a moment later, when the world has the new block.
pub(super) fn ground_touched(p: &Player, x: i32, z: i32) {
    let Some(mut guard) = try_lock() else { return };
    let Some(st) = guard.as_mut() else { return };
    let dim = p.get_world().get_dimension();
    let edge = st.book.at_index(&dim, x, z).and_then(|i| st.book.claims.get(i)).is_some_and(|cl| x == cl.x1 || x == cl.x2 || z == cl.z1 || z == cl.z2);
    if !edge && !st.sessions.values().any(|s| (s.pending.is_some() || s.first.is_some() || s.resize.is_some()) && s.has_column(x, z)) {
        return;
    }
    if !st.ground_recheck.iter().any(|(d, rx, rz, _)| *rx == x && *rz == z && *d == dim) {
        st.ground_recheck.push((dim, x, z, super::now_ms() + GROUND_RECHECK_MS));
    }
}

/// MINEVATES PATCH: forget the ground of the columns that are due, and take back the line blocks on them from the
/// players near: the server showed them the real block, and the client would keep a hole in the line.
fn ground_recheck(st: &mut State) {
    if st.ground_recheck.is_empty() {
        return;
    }
    let now = super::now_ms();
    let mut due = Vec::new();
    st.ground_recheck.retain(|(dim, x, z, at)| {
        if *at <= now {
            due.push((dim.clone(), *x, *z));
        }
        *at > now
    });
    for (dim, x, z) in due {
        if let Some(columns) = st.border_y_cache.get_mut(&dim) {
            columns.remove(&(x, z));
        }
        // Only who has a line over this column is drawn again. The server showed them the real block
        for session in st.sessions.values_mut() {
            if session.last_pos.as_ref().is_some_and(|(d, lx, lz)| *d == dim && (lx - x).abs().max((lz - z).abs()) <= 160) && session.has_column(x, z) {
                redraw_column(session, x, z);
            }
        }
    }
}

/// MINEVATES PATCH: draw this player again on the next tick, and send the line blocks of this column even if they are the
/// same: 0 is no line block, so `sync_center_marks` sends the right one, or takes it back.
fn redraw_column(session: &mut Session, x: i32, z: i32) {
    session.drawn = None;
    session.center_marks.iter_mut().filter(|(pos, _)| pos.0 == x && pos.2 == z).for_each(|(_, id)| *id = 0);
}

/// MINEVATES PATCH: look again at the next columns under the lines of a player who needs no drawing, and compare them with
/// the ground these lines were drawn on. `true` = something changed, draw now.
fn check_ground(st: &mut State, world: &World, dim: &str, k: &str, now: u64, count: usize) -> bool {
    let Some(session) = st.sessions.get_mut(k).filter(|s| !s.cols.is_empty()) else { return false };
    let len = session.cols.len();
    let next: Vec<_> = (0..count.min(len)).map(|i| session.cols[(session.col_at + i) % len]).collect();
    session.col_at = (session.col_at + next.len()) % len;
    let floor = world.get_min_y();
    let mut changed = false;
    for (x, z, drawn) in next {
        let found = scan_column(st, world, x, z, floor);
        st.draw.scans += 1;
        if found != drawn {
            changed = true;
            remember(st, dim, x, z, found, now);
            if let Some(session) = st.sessions.get_mut(k) {
                redraw_column(session, x, z);
            }
        }
    }
    changed
}

/// Every 0.5 s (10 ticks): draw the lines of the claim stood in and of the ones near, for who has them on,
/// update action bar HUD, and every full second run block accrual and save.
pub(super) fn on_tick(server: Server) {
    let Some(mut guard) = try_lock() else { return };
    let Some(st) = guard.as_mut() else { return };
    st.ticks += 1;
    let full_second = st.ticks % 2 == 0;
    if full_second {
        st.secs += 1;
    }
    let players = server.get_all_players();
    if full_second {
        super::events::pacificos_tick(st, &players);
    }
    let now = c::now_secs();
    let th = st.cfg.thai();
    let view_radius = st.cfg.view_radius;
    let adjacent_margin = st.cfg.adjacent_margin;
    // MINEVATES PATCH: `claim-lines = false` switches every drawing off, the centre marks too
    let center_markers = st.cfg.center_markers && st.cfg.claim_lines;
    let started = super::now_us();
    let mut sent = 0u32;
    ground_recheck(st);
    // MINEVATES PATCH: one allowance of time for everybody: who does not fit waits for the next tick, which starts with them
    let lines = st.sessions.values().filter(|s| !s.cols.is_empty()).count();
    let checks = (TICK_CHECKS / lines.max(1)).clamp(1, PLAYER_CHECKS);
    // By key: the list changes when somebody joins, leaves or goes to another world
    let from = land::start_turn(st.draw_from.take(), players.len(), |next| players.iter().position(|p| key(p) == next));
    // MINEVATES PATCH: the claim underfoot and the `/claim max` preview are shown whole, as far as chunks are loaded
    let whole_dist = ((i32::from(server.get_view_distance()) - 1) * 16).clamp(NEAR_DIST, 128);

    for done in 0..players.len() {
        let turn = (from + done) % players.len();
        if done > 0 && super::now_us().saturating_sub(started) > TICK_BUDGET_US {
            st.draw_from = Some((key(&players[turn]), turn));
            st.draw.late += (players.len() - done) as u32;
            break;
        }
        let p = &players[turn];
        let k = key(p);
        let lower_name = p.get_name().to_lowercase();
        let world = p.get_world();
        let dim = world.get_dimension();
        let pos = p.get_position();
        let (x, y, z) = (pos.0.floor() as i32, pos.1.floor() as i32, pos.2.floor() as i32);
        let holding_tool = holding_exclusive_shovel(p);
        let ignoring = st.ignoring.contains(&k);
        let radar_on = st.sessions.get(&k).and_then(|s| s.radar_on).unwrap_or(st.cfg.border_always);
        {
            let session = st.sessions.entry(k.clone()).or_default();
            if !session.last_pos.as_ref().is_some_and(|(d, lx, lz)| d == &dim && (lx - x).abs().max((lz - z).abs()) < 24) {
                session.resend_at = now + 2;
            }
            session.last_pos = Some((dim.clone(), x, z));
        }
        let show_radar = st.cfg.claim_lines && (holding_tool || radar_on);

        // 1. Expire pinned claims and suppressed centers, and drop deleted claims
        let pinned_ids: Vec<u64> = if let Some(session) = st.sessions.get_mut(&k) {
            session.pinned.retain(|id, until| *until > now && st.book.claims.iter().any(|c| c.id == *id));
            if !session.suppressed_centers.is_empty() {
                session.suppressed_centers.retain(|_, until| *until > now);
            }
            // MINEVATES PATCH: the newest first: they take the places of the neighbors
            let mut ids: Vec<(u64, u64)> = session.pinned.iter().map(|(id, until)| (*until, *id)).collect();
            ids.sort_unstable_by(|a, b| b.cmp(a));
            ids.into_iter().map(|(_, id)| id).collect()
        } else {
            Vec::new()
        };

        let current_idx = st.book.at_index(&dim, x, z);
        let current_id = current_idx.and_then(|i| st.book.claims.get(i)).map(|c| c.id);

        // 2. MINEVATES PATCH: the claim stood in, then the pinned ones, then the neighbors: at most MAX_DRAWN claims in all
        let radar = if show_radar { st.book.visible_claim_indices(&dim, x, z, view_radius, adjacent_margin, land::MAX_DRAWN - 1) } else { Vec::new() };
        let pins: Vec<usize> = pinned_ids.iter().filter_map(|id| st.book.claims.iter().position(|c| c.id == *id && c.dim == dim)).collect();
        let to_draw = land::drawing_order(current_idx.filter(|_| show_radar), &pins, &radar);

        let mut desired_centers: HashMap<(i32, i32, i32), u16> = HashMap::new();
        // MINEVATES PATCH: the lines are glass on the ground; deep underground they could not be seen.
        let mut border: HashMap<(i32, i32, i32), u16> = HashMap::new();
        let pending = st.sessions.get_mut(&k).and_then(|s| {
            if s.pending.as_ref().is_some_and(|q| q.until <= now) {
                s.pending = None;
            }
            s.pending.as_ref().filter(|q| q.dim == dim).map(|q| q.rect)
        });
        st.draw_missing = false;
        st.draw_cols.clear();
        // MINEVATES PATCH: measured from the ground, not from the leaves of the tree the player stands under
        let glass = st.cfg.claim_lines && (holding_tool || pending.is_some() || !to_draw.is_empty()) && {
            let floor = world.get_min_y();
            let ground = match column(st, &world, &dim, x, z, floor, now) {
                Some((ground, _)) => ground,
                None => cached_top_y(st, &world, &dim, x, z, now),
            };
            y >= ground - 8
        };
        // MINEVATES PATCH: everything the lines of this player are drawn from. While none of it changes, what is on
        // the screen is right, and the player costs nothing.
        let following = holding_tool && st.sessions.get(&k).is_some_and(|s| s.first.is_some() || s.resize.is_some());
        // MINEVATES PATCH: a claim in sight as a whole looks the same from anywhere in it: only where the distance cuts a
        // line off does it matter where the player stands
        let cut = |(x1, z1, x2, z2): (i32, i32, i32, i32), dist: i32| (x - x1).max(x2 - x).max(z - z1).max(z2 - z) > dist;
        let moves = following
            || center_markers
            || pending.is_some_and(|rect| cut(rect, whole_dist))
            || to_draw.iter().filter_map(|&i| st.book.claims.get(i)).any(|cl| cut((cl.x1, cl.z1, cl.x2, cl.z2), if Some(cl.id) == current_id { whole_dist } else { NEAR_DIST }));
        // The preview is black while there are not enough blocks left
        let left = if following { free(st, &k) } else { 0 };
        // Only the claims this player sees: one made or changed elsewhere draws nothing again here
        let shapes: Vec<_> = to_draw.iter().filter_map(|&i| st.book.claims.get(i)).map(|cl| (cl.id, cl.x1, cl.z1, cl.x2, cl.z2)).collect();
        let drawn_from = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            (&dim, moves.then_some((x, z)), glass, holding_tool, radar_on, ignoring, center_markers).hash(&mut h);
            (following.then_some(st.book.version), left, pending, &pinned_ids, current_id, shapes).hash(&mut h);
            if let Some(s) = st.sessions.get(&k) {
                (&s.first, &s.resize, s.suppressed_centers.len()).hash(&mut h);
            }
            h.finish()
        };
        let fresh = st.sessions.get(&k).is_some_and(|s| s.drawn == Some(drawn_from) && now < s.redraw_at && (s.resend_at == 0 || now < s.resend_at));
        let draw = !fresh || check_ground(st, &world, &dim, &k, now, checks);
        let mut relations = 0u32;
        st.draw.drawn += u32::from(draw);
        if let Some(rect) = pending {
            if glass && draw {
                border_rect(st, &world, &dim, rect, (x, z), whole_dist, now, BORDER_PREVIEW_OK, &mut border);
            }
        }
        let mut hud_text: Option<String> = None;

        if holding_tool {
            let left = free(st, &k);
            let (first_pt, resize_pt) = st
                .sessions
                .get(&k)
                .map(|s| (s.first.as_ref().filter(|(d, _, _)| d == &dim).map(|(_, fx, fz)| (*fx, *fz)), s.resize))
                .unwrap_or((None, None));

            let preview = if let Some((id, fixed)) = resize_pt.filter(|(id, _)| st.book.claims.iter().any(|c| c.id == *id && c.dim == dim && (c.owner == k || ignoring))) {
                st.book.preview_resize(&st.cfg, id, fixed, (x, z), left)
            } else if let Some(first) = first_pt {
                Some(st.book.preview_create(&st.cfg, &k, &dim, first, (x, z), left))
            } else {
                None
            };

            if let Some(pv) = preview {
                if glass && draw {
                    let kind = if pv.problem.is_none() { BORDER_PREVIEW_OK } else { BORDER_PREVIEW_BAD };
                    border_rect(st, &world, &dim, (pv.x1, pv.z1, pv.x2, pv.z2), (x, z), NEAR_DIST, now, kind, &mut border);
                }
                if center_markers && draw {
                    let floor = world.get_min_y();
                    let (cx, cz) = ((pv.x1 + pv.x2) / 2, (pv.z1 + pv.z2) / 2);
                    let cy = cached_top_y(st, &world, &dim, cx, cz, now);
                    let pv_mark = if pv.problem.is_none() { st.mark_preview } else { st.mark_other };
                    if pv_mark != 0
                        && cy > floor
                        && (cx - x).abs().max((cz - z).abs()) <= view_radius
                        && safe_for_center_mark(st, &world, BlockPos { x: cx, y: cy, z: cz })
                    {
                        desired_centers.insert((cx, cy, cz), pv_mark);
                    }
                }
                let status = match &pv.problem {
                    None => format!("&bOK &7| {} &f{}", tr(th, "เหลือ", "Restam"), left - pv.cost),
                    Some(err) => format!("&6{}", short_problem(th, err)),
                };
                hud_text = Some(format!("&ePrevia: &f{}x{} &7({} {}) | {status} &7| /claim cancelar", pv.width, pv.depth, pv.area, tr(th, "บล็อก", "blocos")));
            } else if let Some((owner, owner_name, w, d, direct_lvl, clan_lvl, public_lvl)) = current_idx.and_then(|i| st.book.claims.get(i)).map(|cl| {
                (
                    cl.owner.clone(),
                    cl.owner_name.clone(),
                    cl.x2 - cl.x1 + 1,
                    cl.z2 - cl.z1 + 1,
                    cl.direct_level_of(&k, &lower_name),
                    cl.trust.get(land::CLAN).copied().unwrap_or(0),
                    cl.public_level(),
                )
            }) {
                let (rel, owner_tag, has_access) = inspect_claim_fields(st, &k, &owner, direct_lvl, clan_lvl, public_lvl);
                hud_text = Some(format_claim_bar(
                    th,
                    rel,
                    &owner_name,
                    owner_tag.as_deref(),
                    has_access,
                    Some((w, d)),
                    (rel == Relation::Mine).then_some(left),
                    ignoring,
                ));
            } else {
                let book_ver = st.book.version;
                let cached = st
                    .sessions
                    .get(&k)
                    .and_then(|s| s.last_max_sq.as_ref())
                    .filter(|(d, cx, cz, f, v, _)| {
                        d == &dim && *f == left && *v == book_ver && ((!full_second) || (*cx == x && *cz == z))
                    })
                    .map(|(_, _, _, _, _, res)| res.clone());
                let res = cached.unwrap_or_else(|| {
                    let r = st.book.max_square_radius(&st.cfg, &k, &dim, x, z, left);
                    st.sessions.entry(k.clone()).or_default().last_max_sq = Some((dim.clone(), x, z, left, book_ver, r.clone()));
                    r
                });
                hud_text = Some(match res {
                    Ok(ms) => format!("&bArea livre &7| &eCabe um terreno de &f{0}x{0} &7(/claim max) | Saldo: &f{1}", ms.side, land::thousands(left)),
                    Err(Problem::Overlaps(who)) => format!("&eArea livre &7| &6Vizinho ({who}) impede terreno aqui"),
                    Err(e) => format!("&eArea livre &7| &6{}", short_problem(th, &e)),
                });
            }
        } else {
            let mut changed_from = None;
            let changed = {
                let session = st.sessions.entry(k.clone()).or_default();
                let allow_bar = now >= session.last_deny_at + 2;
                if allow_bar && session.last_claim != current_id {
                    changed_from = session.last_claim;
                    session.last_claim = current_id;
                    true
                } else {
                    false
                }
            };
            if changed {
                if let Some((owner, owner_name, direct_lvl, clan_lvl, public_lvl)) = current_idx.and_then(|i| st.book.claims.get(i)).map(|cl| {
                    (
                        cl.owner.clone(),
                        cl.owner_name.clone(),
                        cl.direct_level_of(&k, &lower_name),
                        cl.trust.get(land::CLAN).copied().unwrap_or(0),
                        cl.public_level(),
                    )
                }) {
                    let (rel, owner_tag, has_access) = inspect_claim_fields(st, &k, &owner, direct_lvl, clan_lvl, public_lvl);
                    let bar = format_claim_bar(th, rel, &owner_name, owner_tag.as_deref(), has_access, None, None, ignoring);
                    c::action_bar(p, &bar);
                } else if changed_from.is_some() {
                    c::action_bar(p, tr(th, "&7ออกจากที่ดินแล้ว", "&7Saiu do terreno (area livre)"));
                }
            }
        }

        let total_draw = to_draw.len();
        for &claim_idx in &to_draw {
            let Some((cl_id, cl_owner, cl_x1, cl_z1, cl_x2, cl_z2, direct_lvl, clan_lvl, public_lvl)) = st.book.claims.get(claim_idx).map(|cl| {
                (
                    cl.id,
                    cl.owner.clone(),
                    cl.x1,
                    cl.z1,
                    cl.x2,
                    cl.z2,
                    cl.direct_level_of(&k, &lower_name),
                    cl.trust.get(land::CLAN).copied().unwrap_or(0),
                    cl.public_level(),
                )
            }) else {
                continue;
            };
            let (rel, _, _) = inspect_claim_fields(st, &k, &cl_owner, direct_lvl, clan_lvl, public_lvl);
            relations = relations * 5 + border_index(rel) as u32 + 1;
            if glass && draw {
                let dist = if Some(cl_id) == current_id { whole_dist } else { NEAR_DIST };
                border_rect(st, &world, &dim, (cl_x1, cl_z1, cl_x2, cl_z2), (x, z), dist, now, border_index(rel), &mut border);
            }
            if draw && center_markers && desired_centers.len() < 6 {
                let mark_block = center_block_for_rel(st, rel);
                if mark_block != 0 {
                    let floor = world.get_min_y();
                    let (cx, cz) = ((cl_x1 + cl_x2) / 2, (cl_z1 + cl_z2) / 2);
                    if (cx - x).abs().max((cz - z).abs()) <= view_radius {
                        let cy = cached_top_y(st, &world, &dim, cx, cz, now);
                        if cy > floor {
                            let cp = (cx, cy, cz);
                            let already_marked = st.sessions.get(&k).and_then(|s| s.center_marks.get(&cp)) == Some(&mark_block);
                            if (already_marked && !full_second)
                                || safe_for_center_mark(st, &world, BlockPos { x: cx, y: cy, z: cz })
                            {
                                desired_centers.insert(cp, mark_block);
                            }
                        }
                    }
                }
            }
        }

        // MINEVATES PATCH: one debug line when the claim underfoot, or what is drawn, changes
        let seen = if draw { (current_id, total_draw, !border.is_empty()) } else { st.sessions.get(&k).map_or((None, 0, false), |s| s.debug_seen) };
        if st.sessions.get(&k).map_or((None, 0, false), |s| s.debug_seen) != seen {
            let here = match current_idx.and_then(|i| st.book.claims.get(i)) {
                Some(cl) => format!("no terreno #{} de {}", cl.id, cl.owner_name),
                None => "em area livre".to_owned(),
            };
            super::debug(&format!(
                "{} em {x},{y},{z} {here}; mostrando {total_draw} terreno(s), {} blocos de vidro (pa na mao: {}, /claim ver: {})",
                p.get_name(),
                border.values().filter(|&&id| id != st.border_base).count(),
                if holding_tool { "sim" } else { "nao" },
                if radar_on { "ligado" } else { "desligado" }
            ));
            st.sessions.entry(k.clone()).or_default().debug_seen = seen;
        }
        let session = st.sessions.entry(k).or_default();
        if !draw {
            // Up to date: what the player sees stays. Another drawing for a claim whose
            // owner is now a friend, or no longer in the clan
            if session.relations != relations {
                session.drawn = None;
            }
        } else if st.cfg.claim_lines {
            session.drawn = Some(drawn_from);
            session.relations = relations;
            session.cols = std::mem::take(&mut st.draw_cols);
            // A chunk that was not loaded is asked for again soon; the ground under a centre mark is in no line
            session.redraw_at = if st.draw_missing {
                now + 2
            } else if center_markers {
                now + 10
            } else {
                u64::MAX
            };
            desired_centers.extend(border);
            desired_centers.retain(|cp, _| !session.suppressed_centers.get(cp).is_some_and(|&u| u > now));
            if session.resend_at != 0 && now >= session.resend_at {
                session.resend_at = 0;
                for (pos, &id) in desired_centers.iter().filter(|(pos, id)| session.center_marks.get(pos) == Some(id)) {
                    p.send_block_change(BlockPos { x: pos.0, y: pos.1, z: pos.2 }, id);
                    sent += 1;
                }
            }
            sent += sync_center_marks(p, session, desired_centers);
        } else if !session.center_marks.is_empty() {
            clear_center_marks(p, session);
        }
        if holding_tool {
            session.last_claim = current_id;
            if let Some(text) = hud_text {
                send_hud(session, p, now, text);
            }
        }
    }
    let took = super::now_us().saturating_sub(started);
    if took >= 15_000 {
        super::debug(&format!("desenhar as linhas levou {} ms para {} jogador(es)", took / 1000, players.len()));
    }
    // MINEVATES PATCH: the cost of the lines, one debug line every 10 s (`tests/bots/claims-carga.sh` reads it)
    st.draw.runs += 1;
    st.draw.total_us += took;
    st.draw.worst_us = st.draw.worst_us.max(took);
    st.draw.sent += sent;
    if st.ticks % 20 == 0 {
        let d = std::mem::take(&mut st.draw);
        // From the sessions, not the loop above: who was left for the next tick has a line too
        let lined = st.sessions.values().filter(|s| s.debug_seen.2).count();
        // `atrasados` above 0 = the 8 ms were used up: said even when there is nothing else to say
        if lined > 0 || d.scans > 0 || d.sent > 0 || d.late > 0 {
            super::debug(&format!(
                "linhas em 10 s: jogadores={} com_linha={lined} media_us={} pior_us={} colunas={} enviados={} memoria_apagada={} desenhados={} atrasados={}",
                players.len(),
                d.total_us / u64::from(d.runs.max(1)),
                d.worst_us,
                d.scans,
                d.sent,
                d.wipes,
                d.drawn,
                d.late
            ));
        }
    }
    if full_second {
        if !st.arrows.is_empty() {
            st.arrows.retain(|_, (_, until)| *until > now);
        }
        if st.secs % 60 == 0 {
            for p in &players {
                let ledger = st.ledgers.entry(key(p)).or_default();
                ledger.name = p.get_name();
                land::accrue(&st.cfg, ledger);
            }
            st.dirty |= !players.is_empty();
        }
        if st.secs % 30 == 0 && st.dirty {
            // MINEVATES PATCH: a failure is in the log, and the state stays dirty for the next turn
            let _ = save(st);
        }
    }
}
