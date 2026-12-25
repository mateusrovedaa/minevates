//! Pumpkin WASM glue for Claims. MINEVATES PATCH: split out of `plugin.rs`.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;

use mcsv_common as c;
use pumpkin_plugin_api::command::CommandSender;
use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
use pumpkin_plugin_api::permissions::{FS_READ_DATA, FS_WRITE_DATA};
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::scheduler::SchedulerExt;
use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, register_plugin};

use crate::land::{self, Book, Claim, Config, Ledger, Problem};

mod commands;
mod events;
mod tool;
mod visual;

pub(super) const VERSION: &str = env!("CARGO_PKG_VERSION");
pub(super) const NS: &str = "claims";
pub(super) const PREFIX: &str = "&8[&bClaims&8]&r ";
pub(super) const ADMIN_VERBS: &[&str] = &["deleteclaim", "ignoreclaims", "adjustclaimblocks", "transferclaim"];

/// MINEVATES PATCH: the claim `/claim max` is showing on the ground, waiting for `/claim confirmar`.
pub(super) struct Pending {
    pub(super) dim: String,
    /// x1, z1, x2, z2
    pub(super) rect: (i32, i32, i32, i32),
    pub(super) until: u64,
}

/// What a player is doing with the claim tool, and the marker blocks they are being shown.
#[derive(Default)]
pub(super) struct Session {
    pub(super) first: Option<(String, i32, i32)>,
    /// Claim being resized and the corner that stays.
    pub(super) resize: Option<(u64, (i32, i32))>,
    pub(super) pending: Option<Pending>,
    /// MINEVATES PATCH: the claim `/claim apagar` asked about, and until when the answer counts.
    /// With the corners it had then: a claim made bigger since is not the one the player agreed to delete.
    pub(super) deleting: Option<(u64, (i32, i32, i32, i32), u64)>,
    /// MINEVATES PATCH: claim IDs pinned for 20 s after explicit actions (`/claim`, `/claiminfo`), never by the shovel.
    pub(super) pinned: HashMap<u64, u64>,
    /// MINEVATES PATCH: optional client-side center marker blocks (only populated when `center-markers = true`).
    pub(super) center_marks: HashMap<(i32, i32, i32), u16>,
    /// MINEVATES PATCH: suppress re-sending a broken/clicked center block for a few seconds.
    pub(super) suppressed_centers: HashMap<(i32, i32, i32), u64>,
    /// MINEVATES PATCH: manual `/claim ver` toggle to keep nearby claim radar active without holding the shovel.
    /// `None` = the player never chose, `border-always` decides.
    pub(super) radar_on: Option<bool>,
    /// MINEVATES PATCH: where the player was on the last tick, and when to send every border block again: after
    /// joining or a teleport the client drops blocks of chunks it does not have yet.
    pub(super) last_pos: Option<(String, i32, i32)>,
    pub(super) resend_at: u64,
    /// MINEVATES PATCH: last claim id the player stood in, for enter/leave action bar notices.
    pub(super) last_claim: Option<u64>,
    pub(super) last_click: Option<((i32, i32, i32), u64)>,
    /// MINEVATES PATCH: global tool/stick click cooldown (ms), `/claim max` cooldown, and action-bar dedup.
    pub(super) last_click_ms: u64,
    pub(super) last_max_at: u64,
    pub(super) last_bar: (String, u64),
    pub(super) last_deny_at: u64,
    /// MINEVATES PATCH: when the player was last told that the old shovel no longer marks corners.
    pub(super) last_hint_at: u64,
    /// MINEVATES PATCH: what the debug log last said: claim stood in, claims drawn, glass on.
    pub(super) debug_seen: (Option<u64>, usize, bool),
    /// MINEVATES PATCH: cached `max_square_radius` per `(dim, x, z, free, book_version)` to skip scans when standing still.
    pub(super) last_max_sq: Option<(String, i32, i32, i64, u64, Result<land::MaxSquare, Problem>)>,
    /// MINEVATES PATCH: what the lines on screen were drawn from (`visual::on_tick`). While it stays the same the
    /// player is not drawn again, until `redraw_at`. `None` = draw again on the next tick.
    pub(super) drawn: Option<u64>,
    pub(super) redraw_at: u64,
    /// MINEVATES PATCH: whose claims were drawn (a number per mix of relations), the ground under the lines, column by column, and the
    /// next one to look at again (`visual::check_ground`).
    pub(super) relations: u32,
    pub(super) cols: Vec<(i32, i32, visual::Column)>,
    pub(super) col_at: usize,
}

impl Session {
    /// MINEVATES PATCH: a line of this player goes over this column.
    pub(super) fn has_column(&self, x: i32, z: i32) -> bool {
        self.cols.iter().any(|c| (c.0, c.1) == (x, z))
    }
}

pub(super) struct State {
    pub(super) cfg: Config,
    pub(super) book: Book,
    pub(super) ledgers: BTreeMap<String, Ledger>,
    pub(super) sessions: HashMap<String, Session>,
    /// Admins who switched protection off for themselves.
    pub(super) ignoring: HashSet<String>,
    /// Arrows in flight: arrow entity id to (shooter entity id, forget after this second).
    pub(super) arrows: HashMap<i32, (i32, u64)>,
    pub(super) dirty: bool,
    pub(super) secs: u64,
    /// MINEVATES PATCH: half-second tick counter for smooth time-sliced particle emission.
    pub(super) ticks: u64,
    /// MINEVATES PATCH: optional relation-specific center marker block state IDs.
    pub(super) mark_mine: u16,
    pub(super) mark_clan: u16,
    pub(super) mark_other: u16,
    pub(super) mark_preview: u16,
    /// MINEVATES PATCH: `(edge, corner, carpet)` block states of the borders: mine, clan, trusted, other, valid and
    /// invalid preview. The carpet is the line where one layer of snow covers the ground.
    pub(super) border_ids: [(u16, u16, u16); 6],
    /// MINEVATES PATCH: 10-second cache of the ground a border finds in a column and what it may draw there.
    pub(super) border_y_cache: HashMap<String, HashMap<(i32, i32), (visual::Column, u64)>>,
    pub(super) draw: DrawStats,
    /// MINEVATES PATCH: columns where a player broke or placed a block, and the millisecond to look again from.
    pub(super) ground_recheck: Vec<(String, i32, i32, u64)>,
    /// MINEVATES PATCH: the player the next drawing starts with, when the last one ran out of time: their key, and the
    /// place they had in the list.
    pub(super) draw_from: Option<(String, usize)>,
    /// MINEVATES PATCH: of the drawing of the player at hand, whether a chunk under it was not loaded and the columns it
    /// looked at.
    pub(super) draw_missing: bool,
    pub(super) draw_cols: Vec<(i32, i32, visual::Column)>,
    /// MINEVATES PATCH: what each block state means to a border looking for the ground, asked of the server once.
    pub(super) ground_kinds: HashMap<u16, land::Ground>,
    /// MINEVATES PATCH: light shown under the glass: over bare dirt its colour looks muddy, and at night it is lost.
    pub(super) border_base: u16,
    /// MINEVATES PATCH: the dark half of a zebra line.
    pub(super) border_black: u16,
    /// MINEVATES PATCH: short-lived cache of `get_top_block_y` per `dim -> (x, z)` when `center_markers = true`.
    pub(super) top_y_cache: HashMap<String, HashMap<(i32, i32), (i32, u64)>>,
    /// Player key to (clan tag, asked at this second, asked for the permission to build), from the Clans plugin.
    pub(super) clans: HashMap<String, (Option<String>, u64, bool)>,
    /// MINEVATES PATCH: peaceful clans (issue #103), asked of the Clans plugin every 10 s.
    pub(super) pacificos: Vec<land::Pacifico>,
    /// Player key to the peaceful clan whose land they stand on (for the warning on entering).
    pub(super) vistos: HashMap<String, Option<String>>,
    /// Griefing tries on peaceful land, for the staff: (player key, text). Sent from the tick.
    pub(super) alertas: Vec<(String, String)>,
    /// Player key to the second of their last alert (one per 30 s).
    pub(super) alertado: HashMap<String, u64>,
}

pub(super) static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Never blocks: WASM has one thread and Pumpkin calls handlers from inside host calls.
pub(super) fn try_lock() -> Option<std::sync::MutexGuard<'static, Option<State>>> {
    match STATE.try_lock() {
        Ok(g) => Some(g),
        Err(std::sync::TryLockError::Poisoned(e)) => Some(e.into_inner()),
        Err(std::sync::TryLockError::WouldBlock) => None,
    }
}

/// MINEVATES PATCH: why the plugin did something, for a server started with `RUST_LOG=debug`.
/// Only on actions and changes, never on every tick (the cost of the lines is one line every 10 s).
pub(super) fn debug(message: &str) {
    c::log_debug(&format!("claims: {message}"));
}

pub(super) fn key(p: &Player) -> String {
    let id = p.get_id();
    format!("{:016x}{:016x}", id.high, id.low)
}

pub(super) fn now_us() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_micros() as u64)
}

/// MINEVATES PATCH: what drawing the lines cost since the last debug line about it (one every 10 s).
#[derive(Default)]
pub(super) struct DrawStats {
    pub(super) runs: u32,
    pub(super) total_us: u64,
    pub(super) worst_us: u64,
    /// Columns of ground looked up in the world, and how often the memory of them was emptied.
    pub(super) scans: u32,
    pub(super) wipes: u32,
    /// Block changes sent to players.
    pub(super) sent: u32,
    /// Times a player's lines were made again, and times a player was left for the next tick (`TICK_BUDGET_US`).
    pub(super) drawn: u32,
    pub(super) late: u32,
}

pub(super) fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

pub(super) fn load() -> Config {
    c::load_config::<Config>("config.toml").cleaned()
}

/// MINEVATES PATCH: a file that could not be written leaves the state dirty, so the next turn tries again (it was
/// taken as saved).
pub(super) fn save(st: &mut State) -> Result<(), String> {
    let written = [("claims.json", c::save_json("claims.json", &st.book)), ("players.json", c::save_json("players.json", &st.ledgers))];
    let failed: Vec<&str> = written.iter().filter(|(_, ok)| !ok).map(|(file, _)| *file).collect();
    st.dirty = !failed.is_empty();
    if failed.is_empty() {
        return Ok(());
    }
    let message = format!("could not write {}", failed.join(" and "));
    c::log_info(&message);
    Err(message)
}

pub(super) fn tr<'a>(th: bool, thai: &'a str, english: &'a str) -> &'a str {
    if th { thai } else { english }
}

pub(super) fn free(st: &State, k: &str) -> i64 {
    land::free_blocks(&st.cfg, st.ledgers.get(k), st.book.used(k))
}

pub(super) fn problem(th: bool, p: &Problem) -> String {
    match p {
        Problem::World => tr(th, "&cโลกนี้จองที่ดินไม่ได้", "&cNao e possivel criar Terreno neste mundo").to_owned(),
        Problem::TooNarrow(n) => format!("&c{} {n} {}", tr(th, "ที่ดินต้องกว้างอย่างน้อย", "O Terreno precisa ter pelo menos"), tr(th, "บล็อก", "blocos de largura")),
        Problem::TooSmall(n) => format!("&c{} {n} {}", tr(th, "ที่ดินต้องมีพื้นที่อย่างน้อย", "O Terreno precisa cobrir pelo menos"), tr(th, "บล็อก", "blocos")),
        Problem::TooBig => tr(th, "&cที่ดินใหญ่เกินไป", "&cEsse Terreno e grande demais").to_owned(),
        Problem::Overlaps(who) => format!("&c{} {who}", tr(th, "ทับที่ดินของ", "Isso invade o Terreno de")),
        Problem::NeedBlocks(n) => format!("&c{} {n} {}", tr(th, "บล็อกจองไม่พอ ขาดอีก", "Blocos de Terreno insuficientes, faltam"), tr(th, "บล็อก", "blocos")),
        Problem::Protected(id) => format!("&c{} &f{id}", tr(th, "ทับพื้นที่ของเซิร์ฟเวอร์:", "Isso invade uma area protegida do servidor:")),
        Problem::TooMany(n) => format!("&c{} {n} {}", tr(th, "จองได้ไม่เกิน", "No maximo"), tr(th, "ที่", "Terrenos por jogador")),
    }
}

/// MINEVATES PATCH: concise error text for the live action bar.
pub(super) fn short_problem(th: bool, p: &Problem) -> String {
    match p {
        Problem::World => tr(th, "โลกนี้จองไม่ได้", "Mundo bloqueado").to_owned(),
        Problem::TooNarrow(n) => format!("{} {n}", tr(th, "กว้างอย่างน้อย", "Minimo de largura:")),
        Problem::TooSmall(n) => format!("{} {n}", tr(th, "พื้นที่อย่างน้อย", "Area minima:")),
        Problem::TooBig => tr(th, "ใหญ่เกินไป", "Grande demais").to_owned(),
        Problem::Overlaps(who) => format!("{} {who}", tr(th, "ทับของ", "Invade")),
        Problem::Protected(id) => format!("{} {id}", tr(th, "ทับพื้นที่ของเซิร์ฟเวอร์:", "Area protegida:")),
        Problem::NeedBlocks(n) => format!("{} {n} {}", tr(th, "ขาดอีก", "Faltam"), tr(th, "บล็อก", "blocos")),
        Problem::TooMany(n) => format!("{} {n} {}", tr(th, "ได้สูงสุด", "Limite de"), tr(th, "ที่", "terrenos")),
    }
}

pub(super) fn describe(th: bool, cl: &Claim) -> String {
    format!(
        "&f{} &7{} {}x{} ({} {}) &7x {}..{} z {}..{}",
        cl.owner_name,
        tr(th, "· ขนาด", "· tamanho"),
        cl.x2 - cl.x1 + 1,
        cl.z2 - cl.z1 + 1,
        cl.area(),
        tr(th, "บล็อก", "blocos"),
        cl.x1, cl.x2, cl.z1, cl.z2
    )
}

/// MINEVATES PATCH: how old a clan answer may be, in seconds. 30 s, as on `main`: every question is a call to the `clans`
/// plugin made while this one holds its lock.
const CLAN_SECS: u64 = 30;

/// What a clan answer is for.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum ClanFor {
    /// The drawing and the action bar.
    Show,
    /// The permission to build.
    Build,
}

/// MINEVATES PATCH: clan tag of a player, asked to the Clans plugin at most every [`CLAN_SECS`] for each use. An answer
/// asked for the drawing does not decide the permission: the bar asks as soon as somebody steps on a claim, and who
/// joined the clan standing there was refused for up to 30 s, which did not happen on `main`.
pub(super) fn clan_tag(st: &mut State, k: &str, for_: ClanFor) -> Option<String> {
    let now = c::now_secs();
    if let Some((t, at, build)) = st.clans.get(k)
        && now < at + CLAN_SECS
        && (*build || for_ == ClanFor::Show)
    {
        return t.clone();
    }
    let t = c::ipc("clans", &serde_json::json!({ "kind": "clan", "player": k })).and_then(|v| v.get("tag")?.as_str().map(str::to_owned));
    st.clans.insert(k.to_owned(), (t.clone(), now, for_ == ClanFor::Build));
    t
}

/// Both players are in the same clan, for the permission to build.
pub(super) fn same_clan(st: &mut State, a: &str, b: &str) -> bool {
    let ta = clan_tag(st, a, ClanFor::Build);
    ta.is_some() && ta == clan_tag(st, b, ClanFor::Build)
}

/// MINEVATES PATCH: no claim on a region of the server where building is refused (a /claim had made one inside the
/// spawn: it blocked a Christmas present and the spawn's doors and buttons for everybody). Asked of the regions plugin.
/// ponytail: no answer (regions not installed, or busy that instant) lets the claim through; refuse then if it matters.
pub(super) fn regions_allow(k: &str, dim: &str, a: (i32, i32), b: (i32, i32)) -> Result<(), Problem> {
    let ask = serde_json::json!({ "kind": "area", "flag": "build", "world": dim, "x1": a.0, "z1": a.1, "x2": b.0, "z2": b.1, "player": k });
    let answer = c::ipc("regions", &ask);
    match answer.as_ref().and_then(|a| a.get("regions")?.as_array()?.first()) {
        Some(id) => Err(Problem::Protected(id.as_str().unwrap_or_default().to_owned())),
        None => Ok(()),
    }
}

pub(super) fn is_admin(sender: &CommandSender) -> bool {
    c::has_perm(sender, &format!("{NS}:admin"))
}

struct Claims;

impl Plugin for Claims {
    fn new() -> Self {
        Claims
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: NS.into(),
            version: VERSION.into(),
            authors: vec!["MCSV".into()],
            description: "Land claims by MCSV".into(),
            dependencies: vec![],
            permissions: vec![FS_READ_DATA.into(), FS_WRITE_DATA.into()],
        }
    }

    fn on_load(&self, context: Context) -> Result<(), String> {
        c::init_data_dir(context.get_data_folder());
        for (node, default) in [("claim", PermissionDefault::Allow), ("admin", PermissionDefault::Op(PermissionLevel::Three))] {
            let _ = context.register_permission(&Permission { node: format!("{NS}:{node}"), description: "Claims".into(), default, children: vec![] });
        }
        let mut book: Book = c::load_json("claims.json").unwrap_or_default();
        book.reindex();
        let ledgers: BTreeMap<String, Ledger> = c::load_json("players.json").unwrap_or_default();
        // `send_block_change` takes a block STATE id, not a block id
        let id_of = |name: &str| pumpkin_plugin_api::world::get_block_by_name(name).map_or(0, |b| b.default_state_id);
        c::log_info(&format!("{} claims", book.claims.len()));
        *STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(State {
            cfg: load(),
            book,
            ledgers,
            sessions: HashMap::new(),
            ignoring: HashSet::new(),
            arrows: HashMap::new(),
            dirty: false,
            secs: 0,
            ticks: 0,
            mark_mine: id_of("light_blue_concrete"),
            mark_clan: id_of("blue_concrete"),
            mark_other: id_of("orange_concrete"),
            mark_preview: id_of("yellow_concrete"),
            border_ids: ["light_blue", "blue", "yellow", "orange", "white", "black"]
                .map(|color| (id_of(&format!("{color}_stained_glass")), id_of(&format!("{color}_concrete")), id_of(&format!("{color}_carpet")))),
            border_y_cache: HashMap::new(),
            draw: DrawStats::default(),
            ground_recheck: Vec::new(),
            draw_from: None,
            draw_missing: false,
            draw_cols: Vec::new(),
            ground_kinds: HashMap::new(),
            border_base: id_of("sea_lantern"),
            border_black: id_of("black_concrete"),
            top_y_cache: HashMap::new(),
            clans: HashMap::new(),
            pacificos: Vec::new(),
            vistos: HashMap::new(),
            alertas: Vec::new(),
            alertado: HashMap::new(),
        });
        c::save_json("status.json", &serde_json::json!({ "version": VERSION, "loaded_at": c::now_secs() }));

        commands::register(&context);
        events::register(&context)?;
        // MINEVATES PATCH: every 10 ticks (0.5 s), so a line follows who walks.
        context.schedule_repeating_task(10, 10, visual::on_tick);
        Ok(())
    }

    /// Other plugins ask before they change the world for a player (furniture, graves):
    /// `{"kind":"may","player":<uuid hex>,"name":<name>,"world":<dimension>,"x","z","need":
    /// "build"|"container"|"access"}` answers `{"ok":true,"allowed":bool,"owner":<name or null>}`.
    /// Nothing is said to the player; the asker does that.
    fn handle_ipc_message(&self, _sender: String, message: Vec<u8>) -> Result<Vec<u8>, String> {
        let v: serde_json::Value = serde_json::from_slice(&message).map_err(|e| e.to_string())?;
        let text = |k: &str| v.get(k).and_then(serde_json::Value::as_str).unwrap_or_default();
        if text("kind") != "may" {
            return Err(format!("unknown kind {}", text("kind")));
        }
        let need = match text("need") {
            "access" => land::ACCESS,
            "container" => land::CONTAINER,
            _ => land::BUILD,
        };
        let (Some(x), Some(z)) = (v.get("x").and_then(serde_json::Value::as_f64), v.get("z").and_then(serde_json::Value::as_f64)) else { return Err("x and z are missing".into()) };
        let mut guard = try_lock().ok_or("busy")?;
        let st = guard.as_mut().ok_or("not loaded")?;
        let player = text("player").replace('-', "").to_ascii_lowercase();
        let answer = match st.book.at(text("world"), x.floor() as i32, z.floor() as i32).cloned() {
            None => serde_json::json!({ "ok": true, "allowed": true, "owner": null }),
            Some(cl) => {
                let allowed = st.ignoring.contains(&player)
                    || cl.level_of(&player, &text("name").to_lowercase()) >= need
                    || (!player.is_empty() && cl.trust.get(land::CLAN).copied().unwrap_or(0) >= need && same_clan(st, &player, &cl.owner));
                serde_json::json!({ "ok": true, "allowed": allowed, "owner": cl.owner_name })
            }
        };
        serde_json::to_vec(&answer).map_err(|e| e.to_string())
    }

    fn on_unload(&self, context: Context) -> Result<(), String> {
        let players = context.get_server().get_all_players();
        // MINEVATES PATCH: the server is told when the last save fails
        let mut saved = Ok(());
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            // MINEVATES PATCH: a reloaded plugin does not know these blocks, they would stay on the screen
            for p in &players {
                if let Some(session) = st.sessions.get_mut(&key(p)) {
                    visual::clear_center_marks(p, session);
                }
            }
            saved = save(st);
        }
        c::remove_file("status.json");
        saved
    }
}

register_plugin!(Claims);
