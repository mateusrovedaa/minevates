//! Claims, trust and claim blocks. Plain Rust: the plugin asks, this answers.
use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

/// Longest side of one claim.
pub const MAX_SIDE: i32 = 1024;

pub const ACCESS: u8 = 1;
pub const CONTAINER: u8 = 2;
pub const BUILD: u8 = 3;
pub const OWNER: u8 = 4;
pub const PUBLIC: &str = "public";
/// Trust key for the owner's clan members (`/trust clan`); `#` keeps it apart from player names.
pub const CLAN: &str = "#clan";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "kebab-case")]
pub struct Config {
    pub language: String,
    /// Claim blocks every player starts with.
    pub initial_blocks: u32,
    /// Claim blocks earned per hour online.
    pub blocks_per_hour: u32,
    /// Most blocks a player can earn by playing (bonus blocks from admins come on top).
    pub max_accrued: u32,
    pub min_width: i32,
    pub min_area: i64,
    /// Most claims one player may hold (0 = no limit).
    pub max_claims: u32,
    /// Half the side of the square `/claim` makes without a number.
    pub claim_radius: i32,
    /// MINEVATES PATCH: the item that used to mark corners. Only the shovel of `/claim pa` does it now; a click with this
    /// one just says so.
    pub claim_tool: String,
    /// Item that shows whose land a block is on.
    pub inspect_tool: String,
    /// Dimensions where land can be claimed (empty = everywhere).
    pub worlds: Vec<String>,
    pub protect_explosions: bool,
    pub protect_fire: bool,
    pub protect_fluids: bool,
    pub protect_pistons: bool,
    /// Animals, villagers' pets, boats, item frames and armor stands on claimed land.
    pub protect_entities: bool,
    /// Players may hurt each other on claimed land.
    pub claim_pvp: bool,
    /// MINEVATES PATCH: no calf when the pen is full, so animal farms stop growing (lag).
    pub breed_limit: bool,
    /// Most animals of the parents' kind within `breed-radius` blocks.
    pub breed_max_same: u32,
    /// Most animals of any kind within `breed-radius` blocks (0 = no limit).
    pub breed_max_total: u32,
    pub breed_radius: f64,
    /// MINEVATES PATCH: proximity radius in blocks for nearby claim visualization in wilderness (when holding a claim tool or `/claim ver`).
    #[serde(default = "default_view_radius")]
    pub view_radius: i32,
    /// MINEVATES PATCH: max edge-to-edge distance from current claim for adjacent claims to render.
    #[serde(default = "default_adjacent_margin")]
    pub adjacent_margin: i32,
    /// MINEVATES PATCH: optional client-side center marker blocks (off by default for FPS and zero desync).
    #[serde(default)]
    pub center_markers: bool,
    /// MINEVATES PATCH: the claim lines, glass on the ground that only the player sees. `false` is the emergency
    /// switch: no line, preview or centre mark is drawn for anybody, and the server is as it was before the lines.
    /// On by default, so a config written before this option shows them too.
    #[serde(default = "default_claim_lines")]
    pub claim_lines: bool,
    /// MINEVATES PATCH: claim lines start switched on for everybody; `/claim ver` switches them off.
    #[serde(default)]
    pub border_always: bool,
    /// MINEVATES PATCH: blocks around a peaceful clan's land that outsiders may not touch either.
    pub pacifico_faixa: i32,
}

// MINEVATES PATCH: defaults of the options marked above
fn default_view_radius() -> i32 {
    16
}

fn default_claim_lines() -> bool {
    true
}

fn default_adjacent_margin() -> i32 {
    4
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            initial_blocks: 400,
            blocks_per_hour: 100,
            max_accrued: 50_000,
            min_width: 5,
            min_area: 100,
            max_claims: 0,
            claim_radius: 5,
            claim_tool: "golden_shovel".into(),
            inspect_tool: "stick".into(),
            worlds: Vec::new(),
            protect_explosions: true,
            protect_fire: true,
            protect_fluids: true,
            protect_pistons: true,
            protect_entities: true,
            claim_pvp: false,
            breed_limit: true,
            breed_max_same: 40,
            breed_max_total: 80,
            breed_radius: 32.0,
            view_radius: default_view_radius(), // MINEVATES PATCH: from here on, the options of the claim lines and shovel
            adjacent_margin: default_adjacent_margin(),
            center_markers: false,
            claim_lines: default_claim_lines(),
            border_always: false,
            pacifico_faixa: 16,
        }
    }
}

/// MINEVATES PATCH: which slot of the player's inventory (0 to 8 is the hotbar) is slot `raw` of an open window, whose
/// first `own` slots are not the player's: 27 in a chest, 9 in the player's own screen (craft grid and armour).
pub fn inventory_slot(own: i16, raw: i16) -> Option<u8> {
    match raw - own {
        n @ 0..27 => u8::try_from(n + 9).ok(),
        n @ 27..36 => u8::try_from(n - 27).ok(),
        _ => None,
    }
}

pub fn short(name: &str) -> &str {
    name.trim().strip_prefix("minecraft:").unwrap_or(name.trim())
}

impl Config {
    pub fn cleaned(mut self) -> Self {
        self.min_width = self.min_width.clamp(1, 64);
        self.min_area = self.min_area.clamp(1, 10_000);
        self.claim_radius = self.claim_radius.clamp(1, 100);
        self.breed_radius = self.breed_radius.clamp(4.0, 64.0);
        // MINEVATES PATCH: clamp proximity radius and adjacency margin.
        self.view_radius = self.view_radius.clamp(8, 48);
        self.adjacent_margin = self.adjacent_margin.clamp(1, 48);
        self.pacifico_faixa = self.pacifico_faixa.clamp(0, 64);
        self.claim_tool = short(&self.claim_tool).to_lowercase();
        self.inspect_tool = short(&self.inspect_tool).to_lowercase();
        self.worlds = self.worlds.iter().map(|w| short(w).to_lowercase()).filter(|w| !w.is_empty()).collect();
        self
    }

    pub fn thai(&self) -> bool {
        self.language != "en"
    }

    pub fn world_ok(&self, dim: &str) -> bool {
        self.worlds.is_empty() || self.worlds.iter().any(|w| w == short(dim))
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Claim {
    pub id: u64,
    /// Owner's player key (uuid as hex).
    pub owner: String,
    pub owner_name: String,
    pub dim: String,
    pub x1: i32,
    pub z1: i32,
    pub x2: i32,
    pub z2: i32,
    /// Lowercase player name (or `public`) to trust level.
    #[serde(default)]
    pub trust: BTreeMap<String, u8>,
    /// The owner allows explosions here.
    #[serde(default)]
    pub explosions: bool,
    #[serde(default)]
    pub created: u64,
}

impl Claim {
    pub fn contains(&self, dim: &str, x: i32, z: i32) -> bool {
        self.dim == dim && self.covers(x, z)
    }

    pub fn covers(&self, x: i32, z: i32) -> bool {
        (self.x1..=self.x2).contains(&x) && (self.z1..=self.z2).contains(&z)
    }

    pub fn width(&self) -> i32 {
        (self.x2 - self.x1 + 1).min(self.z2 - self.z1 + 1)
    }

    pub fn area(&self) -> i64 {
        i64::from(self.x2 - self.x1 + 1) * i64::from(self.z2 - self.z1 + 1)
    }

    /// What this player may do here.
    pub fn level_of(&self, key: &str, lower_name: &str) -> u8 {
        if self.owner == key {
            return OWNER;
        }
        let own = self.trust.get(lower_name).copied().unwrap_or(0);
        own.max(self.trust.get(PUBLIC).copied().unwrap_or(0))
    }

    /// MINEVATES PATCH: direct trust level for this player (excluding `public` and `#clan`).
    pub fn direct_level_of(&self, player_key: &str, lower_name: &str) -> u8 {
        if self.owner == player_key {
            return OWNER;
        }
        self.trust.get(lower_name).copied().unwrap_or(0)
    }

    /// MINEVATES PATCH: trust level granted to `public`.
    pub fn public_level(&self) -> u8 {
        self.trust.get(PUBLIC).copied().unwrap_or(0)
    }

    /// Blocks between this claim and a point, 0 inside.
    pub fn distance(&self, x: i32, z: i32) -> i32 {
        let dx = (self.x1 - x).max(x - self.x2).max(0);
        let dz = (self.z1 - z).max(z - self.z2).max(0);
        dx.max(dz)
    }

    /// MINEVATES PATCH: Chebyshev edge-to-edge distance between two claims (1 if touching, 0 if overlapping).
    pub fn rect_distance(&self, other: &Claim) -> i32 {
        let dx = (self.x1 - other.x2).max(other.x1 - self.x2).max(0);
        let dz = (self.z1 - other.z2).max(other.z1 - self.z2).max(0);
        dx.max(dz)
    }

    pub fn is_corner(&self, x: i32, z: i32) -> bool {
        (x == self.x1 || x == self.x2) && (z == self.z1 || z == self.z2)
    }
}

#[derive(Debug, Clone, PartialEq)] // MINEVATES PATCH: Clone, for the live preview to keep the answer
pub enum Problem {
    World,
    TooNarrow(i32),
    TooSmall(i64),
    TooBig,
    Overlaps(String),
    NeedBlocks(i64),
    TooMany(u32),
    /// MINEVATES PATCH: touches a region of the server (spawn, arena) where building is refused
    Protected(String),
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Ledger {
    pub name: String,
    /// Earned by playing.
    #[serde(default)]
    pub accrued: f64,
    /// Given or taken by admins.
    #[serde(default)]
    pub bonus: i64,
    /// MINEVATES PATCH: unix timestamp of last `/claim pa` grant (persistent cooldown).
    #[serde(default)]
    pub last_tool: u64,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Book {
    #[serde(default)]
    pub next_id: u64,
    #[serde(default)]
    pub claims: Vec<Claim>,
    /// Chunk to the claims touching it. Rebuilt after every change.
    #[serde(skip)]
    index: HashMap<String, HashMap<(i32, i32), Vec<usize>>>,
    /// MINEVATES PATCH: incremented on every `reindex()` so per-player caches can invalidate in O(1).
    #[serde(skip)]
    pub version: u64,
}

fn order(a: i32, b: i32) -> (i32, i32) {
    if a <= b { (a, b) } else { (b, a) }
}

impl Book {
    pub fn reindex(&mut self) {
        self.index.clear();
        self.version = self.version.wrapping_add(1); // MINEVATES PATCH: tells the caches that the claims changed
        for (i, c) in self.claims.iter().enumerate() {
            let dim_map = self.index.entry(c.dim.clone()).or_default(); // MINEVATES PATCH: one map per world, so a search allocates no key
            for cx in (c.x1 >> 4)..=(c.x2 >> 4) {
                for cz in (c.z1 >> 4)..=(c.z2 >> 4) {
                    dim_map.entry((cx, cz)).or_default().push(i);
                }
            }
        }
    }

    pub fn at(&self, dim: &str, x: i32, z: i32) -> Option<&Claim> {
        if self.claims.is_empty() {
            return None;
        }
        self.index
            .get(dim)?
            .get(&(x >> 4, z >> 4))?
            .iter()
            .filter_map(|&i| self.claims.get(i))
            .find(|c| c.covers(x, z))
    }

    // MINEVATES PATCH: `at`, as an index
    pub fn at_index(&self, dim: &str, x: i32, z: i32) -> Option<usize> {
        if self.claims.is_empty() {
            return None;
        }
        self.index
            .get(dim)?
            .get(&(x >> 4, z >> 4))?
            .iter()
            .copied()
            .find(|&i| self.claims.get(i).is_some_and(|c| c.covers(x, z)))
    }

    pub fn at_id(&self, dim: &str, x: i32, z: i32) -> Option<u64> {
        self.at(dim, x, z).map(|c| c.id)
    }

    /// Any claim, in any dimension, within `margin` blocks of this column.
    pub fn near_any(&self, x: i32, z: i32, margin: i32) -> Option<&Claim> {
        self.claims.iter().find(|c| c.distance(x, z) <= margin)
    }

    /// MINEVATES PATCH: the claims in `dim`, for events that say their world (Pumpkin patch
    /// 0066); every claim when the event does not say (older Pumpkin), as before.
    pub fn in_dim<'a>(&'a self, dim: Option<&'a str>) -> impl Iterator<Item = &'a Claim> {
        self.claims.iter().filter(move |c| dim.is_none_or(|d| c.dim == d))
    }

    /// A piston outside every claim of its world but within 13 blocks of one could push blocks
    /// into it.
    pub fn piston_risk(&self, dim: Option<&str>, x: i32, z: i32) -> bool {
        !self.in_dim(dim).any(|c| c.covers(x, z)) && self.in_dim(dim).any(|c| c.distance(x, z) <= 13)
    }

    pub fn used(&self, owner: &str) -> i64 {
        self.claims.iter().filter(|c| c.owner == owner).map(Claim::area).sum()
    }

    pub fn count(&self, owner: &str) -> usize {
        self.claims.iter().filter(|c| c.owner == owner).count()
    }

    fn check(&self, cfg: &Config, dim: &str, rect: (i32, i32, i32, i32), skip: Option<u64>) -> Result<(), Problem> {
        let (x1, z1, x2, z2) = rect;
        if !cfg.world_ok(dim) {
            return Err(Problem::World);
        }
        let (w, d) = (x2 - x1 + 1, z2 - z1 + 1);
        if w > MAX_SIDE || d > MAX_SIDE {
            return Err(Problem::TooBig);
        }
        if w.min(d) < cfg.min_width {
            return Err(Problem::TooNarrow(cfg.min_width));
        }
        if i64::from(w) * i64::from(d) < cfg.min_area {
            return Err(Problem::TooSmall(cfg.min_area));
        }
        if let Some(other) = self.claims.iter().find(|c| Some(c.id) != skip && c.dim == dim && c.x1 <= x2 && c.x2 >= x1 && c.z1 <= z2 && c.z2 >= z1) {
            return Err(Problem::Overlaps(other.owner_name.clone()));
        }
        Ok(())
    }

    /// Make a claim from two corners. `free` = claim blocks the owner has left.
    #[allow(clippy::too_many_arguments)]
    pub fn create(&mut self, cfg: &Config, owner: &str, owner_name: &str, dim: &str, a: (i32, i32), b: (i32, i32), free: i64, now: u64) -> Result<u64, Problem> {
        let ((x1, x2), (z1, z2)) = (order(a.0, b.0), order(a.1, b.1));
        self.check(cfg, dim, (x1, z1, x2, z2), None)?;
        if cfg.max_claims > 0 && self.count(owner) >= cfg.max_claims as usize {
            return Err(Problem::TooMany(cfg.max_claims));
        }
        let area = i64::from(x2 - x1 + 1) * i64::from(z2 - z1 + 1);
        if area > free {
            return Err(Problem::NeedBlocks(area - free));
        }
        self.next_id += 1;
        let id = self.next_id;
        self.claims.push(Claim { id, owner: owner.into(), owner_name: owner_name.into(), dim: dim.into(), x1, z1, x2, z2, trust: BTreeMap::new(), explosions: false, created: now });
        self.reindex();
        Ok(id)
    }

    /// Move one corner of a claim: `fixed` is the opposite corner, `to` the new one.
    pub fn resize(&mut self, cfg: &Config, id: u64, fixed: (i32, i32), to: (i32, i32), free: i64) -> Result<(), Problem> {
        let Some(i) = self.claims.iter().position(|c| c.id == id) else { return Err(Problem::TooBig) };
        let ((x1, x2), (z1, z2)) = (order(fixed.0, to.0), order(fixed.1, to.1));
        let dim = self.claims[i].dim.clone();
        self.check(cfg, &dim, (x1, z1, x2, z2), Some(id))?;
        let grow = i64::from(x2 - x1 + 1) * i64::from(z2 - z1 + 1) - self.claims[i].area();
        if grow > free {
            return Err(Problem::NeedBlocks(grow - free));
        }
        let c = &mut self.claims[i];
        (c.x1, c.z1, c.x2, c.z2) = (x1, z1, x2, z2);
        self.reindex();
        Ok(())
    }

    pub fn remove(&mut self, id: u64) -> Option<Claim> {
        let i = self.claims.iter().position(|c| c.id == id)?;
        let gone = self.claims.remove(i);
        self.reindex();
        Some(gone)
    }

    pub fn remove_all(&mut self, owner: &str) -> usize {
        let before = self.claims.len();
        self.claims.retain(|c| c.owner != owner);
        self.reindex();
        before - self.claims.len()
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Claim> {
        self.claims.iter_mut().find(|c| c.id == id)
    }

    /// MINEVATES PATCH: dry-run of creating a claim between two corners, for live preview.
    pub fn preview_create(&self, cfg: &Config, owner: &str, dim: &str, a: (i32, i32), b: (i32, i32), free: i64) -> Preview {
        let ((x1, x2), (z1, z2)) = (order(a.0, b.0), order(a.1, b.1));
        let (width, depth) = (x2 - x1 + 1, z2 - z1 + 1);
        let area = i64::from(width) * i64::from(depth);
        let mut problem = self.check(cfg, dim, (x1, z1, x2, z2), None).err();
        if problem.is_none() && cfg.max_claims > 0 && self.count(owner) >= cfg.max_claims as usize {
            problem = Some(Problem::TooMany(cfg.max_claims));
        }
        if problem.is_none() && area > free {
            problem = Some(Problem::NeedBlocks(area - free));
        }
        Preview { x1, z1, x2, z2, width, depth, area, cost: area, problem }
    }

    /// MINEVATES PATCH: dry-run of resizing claim `id`, for live preview.
    pub fn preview_resize(&self, cfg: &Config, id: u64, fixed: (i32, i32), to: (i32, i32), free: i64) -> Option<Preview> {
        let cl = self.claims.iter().find(|c| c.id == id)?;
        let ((x1, x2), (z1, z2)) = (order(fixed.0, to.0), order(fixed.1, to.1));
        let (width, depth) = (x2 - x1 + 1, z2 - z1 + 1);
        let area = i64::from(width) * i64::from(depth);
        let cost = area - cl.area();
        let mut problem = self.check(cfg, &cl.dim, (x1, z1, x2, z2), Some(id)).err();
        if problem.is_none() && cost > free {
            problem = Some(Problem::NeedBlocks(cost - free));
        }
        Some(Preview { x1, z1, x2, z2, width, depth, area, cost, problem })
    }

    /// MINEVATES PATCH: largest square (see `square_around`) with `(x, z)` in the middle that fits both free blocks and neighbors.
    pub fn max_square_radius(&self, cfg: &Config, owner: &str, dim: &str, x: i32, z: i32, free: i64) -> Result<MaxSquare, Problem> {
        if !cfg.world_ok(dim) {
            return Err(Problem::World);
        }
        if cfg.max_claims > 0 && self.count(owner) >= cfg.max_claims as usize {
            return Err(Problem::TooMany(cfg.max_claims));
        }
        if let Some(cl) = self.at(dim, x, z) {
            return Err(Problem::Overlaps(cl.owner_name.clone()));
        }
        if free < cfg.min_area {
            return Err(Problem::NeedBlocks(cfg.min_area - free));
        }
        let r_max = (MAX_SIDE - 1) / 2;
        let max_side_by_blocks = (free as f64).sqrt().floor() as i32;
        let mut r_blocks = ((max_side_by_blocks - 1) / 2).max(0).min(r_max);
        while r_blocks > 0 {
            let s = i64::from(r_blocks * 2 + 1);
            if s * s <= free {
                break;
            }
            r_blocks -= 1;
        }
        let mut min_neighbor_r = r_max;
        let mut blocking_owner: Option<String> = None;
        let mut blocking_id: Option<u64> = None;
        for c in self.claims.iter().filter(|c| c.dim == dim) {
            let cap = (c.distance(x, z) - 1).max(0);
            if cap < min_neighbor_r {
                min_neighbor_r = cap;
                blocking_owner = Some(c.owner_name.clone());
                blocking_id = Some(c.id);
            }
        }
        let r = r_max.min(r_blocks).min(min_neighbor_r);
        let mut side = r * 2 + 1;
        let pays = |side: i32| side <= MAX_SIDE && i64::from(side) * i64::from(side) <= free;
        // One more block makes an even side, which grows to the west and north only
        if pays(side + 1) {
            let ((x1, z1), (x2, z2)) = square_around(x, z, side + 1);
            match self.claims.iter().find(|c| c.dim == dim && c.x1 <= x2 && c.x2 >= x1 && c.z1 <= z2 && c.z2 >= z1) {
                Some(c) => (blocking_owner, blocking_id) = (Some(c.owner_name.clone()), Some(c.id)),
                None => side += 1,
            }
        }
        // Whatever the balance still pays for is stopped by a claim
        let limited_by_neighbor = blocking_id.is_some() && pays(side + 1);
        let area = i64::from(side) * i64::from(side);
        if side < cfg.min_width || area < cfg.min_area {
            if limited_by_neighbor {
                if let Some(who) = blocking_owner {
                    return Err(Problem::Overlaps(who));
                }
            }
            return Err(if side < cfg.min_width {
                Problem::TooNarrow(cfg.min_width)
            } else {
                Problem::TooSmall(cfg.min_area)
            });
        }
        Ok(MaxSquare {
            side,
            area,
            limited_by_neighbor,
            blocking_claim: limited_by_neighbor.then_some(blocking_id).flatten(),
        })
    }

    /// MINEVATES PATCH: indices of claims in `dim` within `radius` blocks of `(x, z)`, using chunk spatial index.
    pub fn nearby_indices(&self, dim: &str, x: i32, z: i32, radius: i32) -> Vec<usize> {
        if self.claims.is_empty() || radius < 0 {
            return Vec::new();
        }
        let Some(chunks) = self.index.get(dim) else {
            return Vec::new();
        };
        let mut indices: Vec<usize> = Vec::new();
        for cx in ((x - radius) >> 4)..=((x + radius) >> 4) {
            for cz in ((z - radius) >> 4)..=((z + radius) >> 4) {
                if let Some(bucket) = chunks.get(&(cx, cz)) {
                    indices.extend_from_slice(bucket);
                }
            }
        }
        indices.sort_unstable();
        indices.dedup();
        let mut list: Vec<(usize, i32, u64)> = indices
            .into_iter()
            .filter_map(|i| {
                let c = self.claims.get(i)?;
                let d = c.distance(x, z);
                (d <= radius).then_some((i, d, c.id))
            })
            .collect();
        list.sort_by_key(|&(_, d, id)| (d, id));
        list.into_iter().map(|(i, _, _)| i).collect()
    }

    /// MINEVATES PATCH: claims in `dim` within `radius` blocks of `(x, z)`, using chunk spatial index, sorted closest first.
    pub fn nearby(&self, dim: &str, x: i32, z: i32, radius: i32) -> Vec<&Claim> {
        self.nearby_indices(dim, x, z, radius)
            .into_iter()
            .filter_map(|i| self.claims.get(i))
            .collect()
    }

    /// MINEVATES PATCH: indices of current claim + directly adjacent claims (via perimeter chunk strips),
    /// or closest claims in wilderness within `view_radius`.
    pub fn visible_claim_indices(&self, dim: &str, x: i32, z: i32, view_radius: i32, adjacent_margin: i32, max_adjacent: usize) -> Vec<usize> {
        if let Some(cur_idx) = self.at_index(dim, x, z) {
            let Some(cur) = self.claims.get(cur_idx) else {
                return Vec::new();
            };
            let mut out = Vec::with_capacity(1 + max_adjacent);
            out.push(cur_idx);
            let Some(chunks) = self.index.get(dim) else {
                return out;
            };
            let m = adjacent_margin.max(0);
            let min_cx = cur.x1.saturating_sub(m) >> 4;
            let max_cx = cur.x2.saturating_add(m) >> 4;
            let cur_min_cx = cur.x1 >> 4;
            let cur_max_cx = cur.x2 >> 4;
            let min_cz = cur.z1.saturating_sub(m) >> 4;
            let max_cz = cur.z2.saturating_add(m) >> 4;
            let cur_min_cz = cur.z1 >> 4;
            let cur_max_cz = cur.z2 >> 4;

            let mut candidates: Vec<usize> = Vec::new();
            let mut push_strip = |cx_from: i32, cx_to: i32, cz_from: i32, cz_to: i32| {
                for cx in cx_from..=cx_to {
                    for cz in cz_from..=cz_to {
                        if let Some(bucket) = chunks.get(&(cx, cz)) {
                            candidates.extend_from_slice(bucket);
                        }
                    }
                }
            };
            push_strip(min_cx, cur_min_cx, min_cz, max_cz);
            push_strip(cur_max_cx, max_cx, min_cz, max_cz);
            push_strip(min_cx, max_cx, min_cz, cur_min_cz);
            push_strip(min_cx, max_cx, cur_max_cz, max_cz);

            candidates.sort_unstable();
            candidates.dedup();
            let mut adj: Vec<(i32, u64, usize)> = candidates
                .into_iter()
                .filter(|&idx| idx != cur_idx)
                .filter_map(|idx| {
                    let cl = self.claims.get(idx)?;
                    (cur.rect_distance(cl) <= m).then(|| (cl.distance(x, z), cl.id, idx))
                })
                .collect();
            adj.sort_unstable();
            out.extend(adj.into_iter().take(max_adjacent).map(|(_, _, idx)| idx));
            out
        } else {
            self.nearby_indices(dim, x, z, view_radius).into_iter().take(max_adjacent).collect()
        }
    }

    /// MINEVATES PATCH: current claim + directly adjacent claims (or closest claims in wilderness).
    pub fn visible_claims(&self, dim: &str, x: i32, z: i32, view_radius: i32, adjacent_margin: i32, max_adjacent: usize) -> Vec<&Claim> {
        self.visible_claim_indices(dim, x, z, view_radius, adjacent_margin, max_adjacent)
            .into_iter()
            .filter_map(|i| self.claims.get(i))
            .collect()
    }
}

/// MINEVATES PATCH: result of a dry-run claim creation or resize.
#[derive(Debug, Clone, PartialEq)]
pub struct Preview {
    pub x1: i32,
    pub z1: i32,
    pub x2: i32,
    pub z2: i32,
    pub width: i32,
    pub depth: i32,
    pub area: i64,
    pub cost: i64,
    pub problem: Option<Problem>,
}

/// MINEVATES PATCH: result of `Book::max_square_radius`.
#[derive(Debug, Clone, PartialEq)]
pub struct MaxSquare {
    pub side: i32,
    pub area: i64,
    pub limited_by_neighbor: bool,
    pub blocking_claim: Option<u64>,
}

/// MINEVATES PATCH: opposite corners of a claim `size` blocks wide with `(x, z)` in the middle. The number a
/// player types is the size they get (it used to be a radius: 50 made 101 x 101).
pub fn square_around(x: i32, z: i32, size: i32) -> ((i32, i32), (i32, i32)) {
    let size = size.clamp(1, MAX_SIDE);
    let (x1, z1) = (x - size / 2, z - size / 2);
    ((x1, z1), (x1 + size - 1, z1 + size - 1))
}

/// MINEVATES PATCH: 12379 as `12.379`.
pub fn thousands(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::from(if n < 0 { "-" } else { "" });
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(d);
    }
    out
}

/// MINEVATES PATCH: the commands from before `/claim <word>`. They are not registered, so `/help` and Tab do not show them.
const OLD_COMMANDS: &[&str] = &[
    "abandonclaim", "abandonallclaims", "trust", "containertrust", "accesstrust", "untrust", "trustlist", "claimslist", "claimlist", "claiminfo",
    "claimexplosions",
];

/// MINEVATES PATCH: an old command typed by who still knows it, as `/claims <command>`, which does run them.
pub fn old_command(line: &str) -> Option<String> {
    let line = line.trim().trim_start_matches('/');
    let verb = line.split_whitespace().next()?.to_ascii_lowercase();
    OLD_COMMANDS.contains(&verb.as_str()).then(|| format!("claims {line}"))
}

/// MINEVATES PATCH: entities that keep the item a player clicks them with.
pub fn takes_items(kind: &str) -> bool {
    matches!(kind, "item_frame" | "glow_item_frame" | "armor_stand" | "allay")
}

/// MINEVATES PATCH: chat lines carry buttons as `[[label|/command]]`; this is the same text without them.
pub fn unmark(text: &str) -> String {
    let mut parts = text.split("[[");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        match part.split_once("]]") {
            Some((button, rest)) => {
                out.push_str(button.split_once('|').map_or(button, |(label, _)| label));
                out.push_str(rest);
            }
            None => out.push_str(part),
        }
    }
    out
}

/// MINEVATES PATCH: `/claim` alone: the balance and one line of buttons per subject, explained on hover. What
/// manages a claim only shows up inside one (`own`). The last line is for who cannot click (Bedrock).
pub fn menu_text(left: i64, own: bool) -> String {
    let mut out = format!("&a&lTerrenos &7| saldo: &f{} blocos", thousands(left));
    let mut line = |title: &str, buttons: &[(&str, &str, &str)]| {
        out.push_str(&format!("\n &7{title}:"));
        for (label, cmd, what) in buttons {
            out.push_str(&format!(" [[&b[{label}]|{cmd}|{what}]]"));
        }
    };
    if own {
        line(
            "Este terreno",
            &[
                ("Amigo", "/claim amigo ", "Deixa alguem construir aqui"),
                ("Remover", "/claim remover ", "Tira a permissao de alguem"),
                ("Apagar", "/claim apagar", "Apaga este terreno (pergunta antes)"),
            ],
        );
    }
    line(
        "Criar",
        &[
            ("Maior possivel", "/claim max", "Mostra o maior que cabe aqui antes de criar"),
            ("Tamanho", "/claim criar ", "20 faz 20 x 20 em volta de voce"),
            ("Pa", "/claim pa", "Marca os cantos com a Pa de Terreno"),
        ],
    );
    line(
        "Ver",
        &[
            ("Linhas", "/claim ver", "Liga ou desliga as linhas no chao"),
            ("Dono", "/claim info", "De quem e este terreno e quem pode mexer"),
            ("Meus", "/claim lista", "Todos os seus terrenos"),
        ],
    );
    out.push_str("\n &7Todos os comandos: [[&b/claim ajuda|/claim ajuda|Explica cada comando]]");
    out
}

/// MINEVATES PATCH: `/claim ajuda`: what a claim is and three steps for who has never seen one, then every other command
/// with a click to use it. Short enough for the open chat (20 lines) and readable by who can only type (Bedrock).
pub fn help_text() -> String {
    let mut out = "&a&lTerreno: so voce mexe na sua area\n&eComece aqui:\n &f1. &7Va ate a sua base\n \
        &f2. &7Use [[&b/claim max|/claim max|Clique para usar]] &7e clique em &a[CRIAR]\n \
        &f3. &7Amigo pode mexer? [[&b/claim amigo <nome>|/claim amigo |Clique para usar]]\n\
        &7Cada bloco protegido gasta 1 do seu saldo.\n&eMais comandos:"
        .to_owned();
    for (shown, cmd, what) in [
        ("criar 20", "criar ", "protege 20 x 20 em volta de voce"),
        ("pa", "pa", "pega a pa para marcar os cantos"),
        ("cancelar", "cancelar", "desiste de criar"),
        ("ver", "ver", "mostra ou esconde as linhas"),
        ("info", "info", "de quem e, e quem pode mexer"),
        ("lista", "lista", "seus terrenos e seu saldo"),
        ("amigo <nome> bau", "amigo ", "so abre baus (ou porta)"),
        ("amigo cla", "amigo cla", "libera o seu cla (ou publico)"),
        ("remover <nome>", "remover ", "o amigo nao mexe mais"),
        ("explosoes", "explosoes", "permite ou proibe explosoes"),
        ("apagar", "apagar", "apaga este terreno (pergunta antes)"),
        ("apagar todos", "apagar todos", "apaga todos os seus"),
    ] {
        // What changes who can enter or what can be destroyed goes to the chat box: a click there is not enough
        let typed = if matches!(cmd, "amigo cla" | "explosoes" | "apagar todos") { " " } else { "" };
        out.push_str(&format!("\n [[&b/claim {shown}|/claim {cmd}{typed}|Clique para usar]] &7{what}"));
    }
    out
}

/// MINEVATES PATCH: what a player reads after creating a claim, by command or with the shovel: size, balance left
/// and the button for a friend.
pub fn created_text(width: i32, depth: i32, left: i64) -> String {
    format!(
        "&a&lTerreno criado: {width} x {depth}\n &7Saldo: &f{} blocos\n &7So voce constroi aqui. [[&b[DEIXAR UM AMIGO CONSTRUIR]|/claim amigo ]]",
        thousands(left)
    )
}

/// MINEVATES PATCH: `/claim max` when a claim fits: size, cost, what stops it from being bigger, and the
/// buttons that create it or give up. `neighbor` is whose claim is in the way (`None` = the balance is).
/// The button carries the code of its own preview (`preview_code`).
pub fn max_fits_text(ms: &MaxSquare, neighbor: Option<&str>, me: &str, left: i64, code: &str) -> String {
    let limit = match neighbor {
        Some(who) if who.eq_ignore_ascii_case(me) => "outro terreno seu".to_owned(),
        Some(who) => format!("terreno de &e{who}"),
        None if ms.side >= MAX_SIDE => "maior tamanho permitido".to_owned(),
        None => "seu saldo".to_owned(),
    };
    format!(
        "&a&lMaior terreno aqui: {0} x {0}\n &7Custo: &f{1} blocos &7(sobram &f{2}&7)\n &7Limite: &f{limit}\n &7Previa: &flinha branca no chao\n [[&a&l[CRIAR]|/claim confirmar {code}|Cria o terreno desta previa]]   [[&c[CANCELAR]|/claim cancelar]]",
        ms.side,
        thousands(ms.area),
        thousands(left - ms.area)
    )
}

/// MINEVATES PATCH: side, first corner and world of a `/claim max` preview, so that the button of an old message does not
/// create a newer one.
pub fn preview_code(dim: &str, rect: (i32, i32, i32, i32)) -> String {
    format!("{},{},{},{}", rect.2 - rect.0 + 1, rect.0, rect.1, short(dim))
}

/// MINEVATES PATCH: how far below the eyes of a player Pumpkin puts an item they throw (`Player::drop_item`).
/// COPIED FROM PUMPKIN, like the 0.04 and the 0.98 of `thrown_from`: if an update of Pumpkin changes the physics of
/// items, the shovel dragged out of the inventory is no longer recognised and just stays on the ground (nobody's
/// item is ever removed in its place). `tests/bots/claims-pa-arrasto.sh` is the alarm: it fails then.
pub const HAND_BELOW_EYE: f64 = 0.3;

/// MINEVATES PATCH: whether an item flying at `pos` with `speed` left `hand` one or two ticks ago. Each tick Pumpkin pulls
/// an item down by 0.04, moves it, and keeps 0.98 of the speed (`ItemEntity::tick`): undone here, that gives the exact
/// point it left, which an item thrown by somebody else, broken out of a block or lying there does not share. A wall
/// stops one side of the flight (its speed is 0); on that side it only has to be within reach.
pub fn thrown_from(hand: (f64, f64, f64), pos: (f64, f64, f64), speed: (f64, f64, f64)) -> bool {
    let (mut at, mut speed) = (pos, speed);
    let side = |at: f64, hand: f64, speed: f64| (at - hand).abs() < 1e-6 || speed == 0.0 && (at - hand).abs() < 0.7;
    for tick in 0..=2 {
        if tick > 0 {
            speed = (speed.0 / 0.98, speed.1 / 0.98, speed.2 / 0.98);
            at = (at.0 - speed.0, at.1 - speed.1, at.2 - speed.2);
            speed.1 += 0.04;
        }
        if (at.1 - hand.1).abs() < 1e-6 && side(at.0, hand.0, speed.0) && side(at.2, hand.2, speed.2) {
            return true;
        }
    }
    false
}

/// MINEVATES PATCH: the question of `/claim apagar`; the button answers for this claim only.
pub fn delete_text(cl: &Claim) -> String {
    format!(
        "&eApagar este terreno de {} x {}?\n &7O que foi construido fica, mas qualquer um vai poder mexer.\n &7Voce recebe &f{} &7blocos de volta.\n [[&c&l[CONFIRMAR]|/claim apagar confirmar {}|Apaga este terreno]]   [[&f[CANCELAR]|/claim cancelar|Deixa o terreno como esta]]",
        cl.x2 - cl.x1 + 1,
        cl.z2 - cl.z1 + 1,
        thousands(cl.area()),
        cl.id
    )
}

/// MINEVATES PATCH: `/claim max` when nothing fits: why, and what to do about it.
pub fn max_blocked_text(reason: &str, tip: &str) -> String {
    format!("&c&lNao cabe um terreno aqui\n &7Motivo: &f{reason}\n &7O que fazer: &f{tip}")
}

/// Claim blocks a player has left.
pub fn free_blocks(cfg: &Config, ledger: Option<&Ledger>, used: i64) -> i64 {
    let (accrued, bonus) = ledger.map_or((0.0, 0), |l| (l.accrued, l.bonus));
    i64::from(cfg.initial_blocks) + accrued.floor() as i64 + bonus - used
}

/// One minute online.
pub fn accrue(cfg: &Config, ledger: &mut Ledger) {
    ledger.accrued = (ledger.accrued + f64::from(cfg.blocks_per_hour) / 60.0).min(f64::from(cfg.max_accrued));
}

/// Trust needed to right-click this block on someone's land (0 = anyone).
pub fn block_needs(block: &str) -> u8 {
    match crate::names::block_use(block) {
        2 => CONTAINER,
        1 => ACCESS,
        _ => 0,
    }
}

pub use crate::names::{is_bucket, item_changes_world};

/// Monsters: anyone may fight them anywhere.
const HOSTILE: &[&str] = &[
    "blaze", "bogged", "breeze", "cave_spider", "creaking", "creeper", "drowned", "elder_guardian", "ender_dragon", "enderman",
    "endermite", "evoker", "ghast", "giant", "guardian", "hoglin", "husk", "illusioner", "magma_cube", "phantom", "piglin",
    "piglin_brute", "pillager", "ravager", "shulker", "silverfish", "skeleton", "slime", "spider", "stray", "vex", "vindicator",
    "warden", "witch", "wither", "wither_skeleton", "zoglin", "zombie", "zombie_villager", "zombified_piglin", "parched", "camel_husk",
];

/// Trust needed to hit or use this kind of entity on someone's land (0 = anyone).
/// Decorations need build trust, animals and vehicles container trust; monsters and traders are free.
pub fn entity_needs(kind: &str) -> u8 {
    let k = short(kind);
    if HOSTILE.contains(&k) || matches!(k, "villager" | "wandering_trader" | "player") {
        return 0;
    }
    if matches!(k, "item_frame" | "glow_item_frame" | "armor_stand" | "painting" | "end_crystal" | "leash_knot") || k.ends_with("_display") {
        return BUILD;
    }
    // Things nobody owns: arrows on the ground, dropped items, orbs
    if matches!(k, "item" | "experience_orb" | "arrow" | "spectral_arrow" | "trident" | "snowball" | "egg" | "fishing_bobber" | "tnt" | "falling_block") {
        return 0;
    }
    CONTAINER
}

/// `EntityType::ArmorStand` → `armor_stand` (kinds arrive as Rust enum names).
/// MINEVATES PATCH: breedable animals, with their plural for the "pen full" line.
const ANIMALS: &[(&str, &str)] = &[
    ("cow", "vacas"), ("mooshroom", "coguvacas"), ("sheep", "ovelhas"), ("pig", "porcos"), ("chicken", "galinhas"), ("rabbit", "coelhos"),
    ("horse", "cavalos"), ("donkey", "burros"), ("mule", "mulas"), ("llama", "lhamas"), ("trader_llama", "lhamas"), ("goat", "cabras"),
    ("camel", "camelos"), ("turtle", "tartarugas"), ("fox", "raposas"), ("wolf", "lobos"), ("cat", "gatos"), ("ocelot", "jaguatiricas"),
    ("panda", "pandas"), ("bee", "abelhas"), ("frog", "sapos"), ("axolotl", "axolotes"), ("armadillo", "tatus"), ("sniffer", "farejadores"),
    ("strider", "striders"), ("hoglin", "hoglins"), ("parrot", "papagaios"), ("polar_bear", "ursos polares"),
];

pub fn is_animal(kind: &str) -> bool {
    ANIMALS.iter().any(|(k, _)| *k == short(kind))
}

/// MINEVATES PATCH: whether `item` is what makes an animal of `kind` breed (vanilla breeding
/// items). The breed limit acts when the player feeds the animal, not when the calf is born:
/// a plugin that listens to `EntityBreedEvent` makes Pumpkin tick every entity one after another.
pub fn breeding_food(kind: &str, item: &str) -> bool {
    const SEEDS: &[&str] = &["wheat_seeds", "melon_seeds", "pumpkin_seeds", "beetroot_seeds", "torchflower_seeds", "pitcher_pod"];
    const MEAT: &[&str] = &["beef", "cooked_beef", "porkchop", "cooked_porkchop", "chicken", "cooked_chicken", "mutton", "cooked_mutton", "rabbit", "cooked_rabbit", "rotten_flesh"];
    const FLOWERS: &[&str] = &[
        "dandelion", "poppy", "blue_orchid", "allium", "azure_bluet", "red_tulip", "orange_tulip", "white_tulip", "pink_tulip", "oxeye_daisy",
        "cornflower", "lily_of_the_valley", "wither_rose", "torchflower", "sunflower", "lilac", "rose_bush", "peony", "pitcher_plant",
        "pink_petals", "flowering_azalea", "flowering_azalea_leaves", "mangrove_propagule", "cherry_leaves", "spore_blossom", "chorus_flower",
        "closed_eyeblossom", "open_eyeblossom", "wildflowers", "cactus_flower",
    ];
    let foods: &[&str] = match short(kind) {
        "cow" | "mooshroom" | "sheep" | "goat" => &["wheat"],
        "pig" => &["carrot", "potato", "beetroot"],
        "chicken" => SEEDS,
        "rabbit" => &["dandelion", "carrot", "golden_carrot"],
        "horse" | "donkey" => &["golden_apple", "enchanted_golden_apple", "golden_carrot"],
        "llama" | "trader_llama" => &["hay_block"],
        "camel" => &["cactus"],
        "turtle" => &["seagrass"],
        "fox" => &["sweet_berries", "glow_berries"],
        "wolf" => MEAT,
        "cat" | "ocelot" => &["cod", "salmon"],
        "panda" => &["bamboo"],
        "bee" => FLOWERS,
        "frog" => &["slime_ball"],
        "axolotl" => &["tropical_fish_bucket"],
        "armadillo" => &["spider_eye"],
        "sniffer" => &["torchflower_seeds"],
        "strider" => &["warped_fungus"],
        "hoglin" => &["crimson_fungus"],
        _ => &[],
    };
    foods.contains(&short(item))
}

/// MINEVATES PATCH: why two animals of `kind` may not breed with `same` of their kind and `total`
/// animals around, or `None` when they may.
pub fn breed_blocked(cfg: &Config, kind: &str, same: u32, total: u32) -> Option<String> {
    if !cfg.breed_limit {
        return None;
    }
    if same >= cfg.breed_max_same {
        let plural = ANIMALS.iter().find(|(k, _)| *k == short(kind)).map_or("animais", |(_, p)| *p);
        return Some(format!("&cCurral cheio: limite de {} {plural} por área", cfg.breed_max_same));
    }
    (cfg.breed_max_total > 0 && total >= cfg.breed_max_total).then(|| format!("&cCurral cheio: limite de {} animais por área", cfg.breed_max_total))
}

pub fn snake(name: &str) -> String {
    let name = name.rsplit("::").next().unwrap_or(name);
    let mut out = String::with_capacity(name.len() + 4);
    for (i, ch) in name.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Positions to light up so a player sees a claim: the corners and a mark every ten blocks.
pub fn outline(c: &Claim) -> Vec<(i32, i32, bool)> {
    let mut out = vec![(c.x1, c.z1, true), (c.x1, c.z2, true), (c.x2, c.z1, true), (c.x2, c.z2, true)];
    let mut x = c.x1 + 10;
    while x < c.x2 {
        out.push((x, c.z1, false));
        out.push((x, c.z2, false));
        x += 10;
    }
    let mut z = c.z1 + 10;
    while z < c.z2 {
        out.push((c.x1, z, false));
        out.push((c.x2, z, false));
        z += 10;
    }
    out.truncate(120);
    out
}

/// MINEVATES PATCH: positions to light up a rectangle with configurable `step`, O(visible perimeter)
/// viewport culling around `center` within `max_dist`, and symmetrical `cap` on total markers.
pub fn outline_rect(x1: i32, z1: i32, x2: i32, z2: i32, step: i32, center: Option<(i32, i32)>, max_dist: i32, cap: usize) -> Vec<(i32, i32, bool)> {
    if cap == 0 {
        return Vec::new();
    }
    let step = step.max(1);
    let in_range = |x: i32, z: i32| center.is_none_or(|(cx, cz)| (x - cx).abs().max((z - cz).abs()) <= max_dist);
    let mut out = Vec::new();
    for &(cx, cz) in &[(x1, z1), (x1, z2), (x2, z1), (x2, z2)] {
        if out.len() >= cap {
            return out;
        }
        if in_range(cx, cz) && !out.iter().any(|&(ox, oz, _)| ox == cx && oz == cz) {
            out.push((cx, cz, true));
        }
    }
    let (x_start, x_end) = match center {
        Some((cx, _)) => {
            let min_x = (x1 + step).max(cx - max_dist);
            let rem = (min_x - x1).rem_euclid(step);
            let snapped = if rem == 0 { min_x } else { min_x + (step - rem) };
            (snapped, (x2 - 1).min(cx + max_dist))
        }
        None => (x1 + step, x2 - 1),
    };
    let (z_start, z_end) = match center {
        Some((_, cz)) => {
            let min_z = (z1 + step).max(cz - max_dist);
            let rem = (min_z - z1).rem_euclid(step);
            let snapped = if rem == 0 { min_z } else { min_z + (step - rem) };
            (snapped, (z2 - 1).min(cz + max_dist))
        }
        None => (z1 + step, z2 - 1),
    };
    let mut x = x_start;
    let mut z = z_start;
    while out.len() < cap && (x <= x_end || z <= z_end) {
        if x <= x_end {
            if in_range(x, z1) && out.len() < cap {
                out.push((x, z1, false));
            }
            if z2 != z1 && in_range(x, z2) && out.len() < cap {
                out.push((x, z2, false));
            }
            x += step;
        }
        if z <= z_end {
            if in_range(x1, z) && out.len() < cap {
                out.push((x1, z, false));
            }
            if x2 != x1 && in_range(x2, z) && out.len() < cap {
                out.push((x2, z, false));
            }
            z += step;
        }
    }
    out
}

/// MINEVATES PATCH: how a claim line is drawn, so that it can be told apart without seeing its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Solid,
    /// Three blocks, one gap.
    Dashed,
    /// Every other block.
    Dotted,
    /// No gaps, every other block black, like hazard tape.
    Zebra,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Gap,
    Main,
    Black,
}

/// MINEVATES PATCH: what a line shows at a block of the outline of `rect`. Counted from the nearest corner, so every side looks
/// the same from both ends and corners are always there.
pub fn line_cell(line: Line, rect: (i32, i32, i32, i32), x: i32, z: i32) -> Cell {
    let (x1, z1, x2, z2) = rect;
    let from_corner = if z == z1 || z == z2 { (x - x1).min(x2 - x) } else { (z - z1).min(z2 - z) };
    match line {
        Line::Dashed if from_corner % 4 == 3 => Cell::Gap,
        Line::Dotted if from_corner % 2 == 1 => Cell::Gap,
        Line::Zebra if from_corner % 2 == 1 => Cell::Black,
        _ => Cell::Main,
    }
}

/// MINEVATES PATCH: full solid blocks whose top can be swapped for glass on the client without changing
/// collision (a lower or softer block would make the player jitter) or hiding something usable.
pub fn safe_for_border(block_name: &str) -> bool {
    let b = short(block_name).to_ascii_lowercase();
    const UNSAFE: &[&str] = &[
        "air", "water", "lava", "chest", "barrel", "shulker", "furnace", "smoker", "hopper", "dropper", "dispenser",
        "slab", "stairs", "carpet", "fence", "wall", "door", "bed", "sign", "torch", "lantern", "leaves", "pane",
        "bars", "rail", "button", "pressure_plate", "lever", "anvil", "cauldron", "composter", "campfire", "farmland",
        "dirt_path", "soul_sand", "mud", "honey", "slime", "ice", "magma", "cactus", "cake", "candle", "head", "skull",
        "pot", "table", "lectern", "grindstone", "stonecutter", "bell", "chain", "rod", "egg", "coral", "pickle",
        "scaffolding", "azalea", "dripleaf", "dripstone", "amethyst_cluster", "amethyst_bud", "conduit", "beacon", "portal", "spawner",
        "sensor", "shrieker", "daylight_detector", "repeater", "comparator", "piston", "bamboo", "powder_snow",
        "brewing_stand", "heavy_core", "chorus",
    ];
    b != "snow" && (b == "bedrock" || !UNSAFE.iter().any(|u| b.contains(u)))
}

/// MINEVATES PATCH: what a block means to a border that looks for the ground from the top of a column down.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Ground {
    /// Air, leaves, plants, torches: nothing to stand on, the ground is further down.
    Cover,
    /// One layer of snow: the line takes its place, as a carpet.
    Snow,
    /// A tree trunk: ground like any other, unless leaves were above it.
    Log,
    /// A full block that glass can stand in for.
    Safe,
    /// Water, slabs, chests and the like: this column gets no line.
    Other,
}

/// MINEVATES PATCH: `no_collision` comes from the block state, so a plant the list of names never heard of
/// is still cover, and the glass does not take its place one block above the ground.
pub fn ground_kind(block_name: &str, air: bool, liquid: bool, no_collision: bool) -> Ground {
    let b = short(block_name).to_ascii_lowercase();
    // Water has no collision either: by name too, or a line would sink to the bottom of a lake
    if liquid || matches!(b.as_str(), "water" | "lava" | "bubble_column" | "powder_snow") || b.contains("portal") {
        return Ground::Other;
    }
    if air || b.ends_with("_leaves") {
        return Ground::Cover;
    }
    if b == "snow" {
        // Two layers or more have a height of their own, and a flat carpet there would make the player jitter
        return if no_collision { Ground::Snow } else { Ground::Other };
    }
    if no_collision {
        return Ground::Cover;
    }
    if b.ends_with("_log") || b.ends_with("_stem") {
        return Ground::Log;
    }
    if safe_for_border(&b) { Ground::Safe } else { Ground::Other }
}

/// MINEVATES PATCH: blocks that the right click of a shovel changes (a path, a campfire put out).
pub fn shovel_changes(block: &str) -> bool {
    matches!(short(block), "grass_block" | "dirt" | "coarse_dirt" | "podzol" | "mycelium" | "rooted_dirt" | "campfire" | "soul_campfire")
}

/// MINEVATES PATCH: what `shovel_changes` blocks turn into (a campfire stays one, put out).
pub fn shovel_result(block: &str) -> bool {
    matches!(short(block), "dirt_path" | "campfire" | "soul_campfire")
}

/// MINEVATES PATCH: main hand items that make a path or put out a campfire by themselves.
pub fn changes_like_a_shovel(item: &str) -> bool {
    short(item).ends_with("_shovel") || is_bucket(item)
}

/// MINEVATES PATCH: a hoe, an axe or a shovel does nothing to most blocks that open or are used (a chest, a wooden
/// door): the click only opens them. The exceptions are the axe on copper and the shovel on a campfire.
pub fn tool_does_nothing(item: &str, block: &str) -> bool {
    let i = short(item);
    block_needs(block) > 0 && (i.ends_with("_hoe") || i.ends_with("_axe") && !block.contains("copper") || i.ends_with("_shovel") && !shovel_changes(block))
}

/// MINEVATES PATCH: claims drawn for one player: the one they stand in and four more.
pub const MAX_DRAWN: usize = 5;

/// MINEVATES PATCH: which claims to draw. The one stood in never loses its place, and a pinned one (just inspected or
/// created) takes the place of a neighbor.
pub fn drawing_order(current: Option<usize>, pinned: &[usize], radar: &[usize]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::with_capacity(MAX_DRAWN);
    for idx in current.into_iter().chain(pinned.iter().copied()).chain(radar.iter().copied()) {
        if out.len() < MAX_DRAWN && !out.contains(&idx) {
            out.push(idx);
        }
    }
    out
}

/// MINEVATES PATCH: where in the list of players a drawing starts: with the one the last drawing had no time for, wherever
/// they are in the list now. `saved` = their key and the place they had. If they left, whoever has that place now is first:
/// the next in line, or close to it when others left too.
pub fn start_turn(saved: Option<(String, usize)>, players: usize, place_of: impl FnOnce(&str) -> Option<usize>) -> usize {
    saved.map_or(0, |(next, at)| place_of(&next).unwrap_or(at)) % players.max(1)
}

/// MINEVATES PATCH: a peaceful clan (issue #103): its tag and its members' player keys.
#[derive(Clone, Debug, Default)]
pub struct Pacifico {
    pub tag: String,
    pub membros: std::collections::HashSet<String>,
}

impl Book {
    /// MINEVATES PATCH: the peaceful clan whose land covers this column: a claim of one of its
    /// members, or within `faixa` blocks of one. A claim of someone else right here wins: its own
    /// trust decides (`None`), unless its owner is in a peaceful clan too.
    pub fn pacifico_em<'a>(&self, pacificos: &'a [Pacifico], dim: &str, x: i32, z: i32, faixa: i32) -> Option<(&'a Pacifico, &Claim)> {
        if pacificos.is_empty() {
            return None;
        }
        let dono = |cl: &Claim| pacificos.iter().find(|p| p.membros.contains(&cl.owner));
        if let Some(cl) = self.at(dim, x, z) {
            return dono(cl).map(|p| (p, cl));
        }
        self.claims.iter().filter(|cl| cl.dim == dim && cl.distance(x, z) <= faixa).find_map(|cl| dono(cl).map(|p| (p, cl)))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn territorio_pacifico() {
        use super::*;
        let mut b = Book::default();
        let claim = |id: u64, owner: &str, x1: i32, x2: i32| Claim { id, owner: owner.into(), owner_name: owner.into(), dim: "minecraft:overworld".into(), x1, z1: 0, x2, z2: 10, ..Default::default() };
        b.claims.push(claim(1, "ana", 0, 10));
        b.claims.push(claim(2, "zeca", 30, 40));
        b.reindex();
        let pac = vec![Pacifico { tag: "CRUX".into(), membros: ["ana".to_string()].into_iter().collect() }];
        let ow = "minecraft:overworld";
        assert_eq!(b.pacifico_em(&pac, ow, 5, 5, 16).map(|(p, c)| (p.tag.as_str(), c.id)), Some(("CRUX", 1)), "dentro do terreno");
        assert!(b.pacifico_em(&pac, ow, 26, 5, 16).is_some(), "na faixa de 16");
        assert!(b.pacifico_em(&pac, ow, 27, 5, 16).is_none(), "fora da faixa");
        assert!(b.pacifico_em(&pac, ow, 5, -16, 16).is_some(), "faixa ao norte");
        assert!(b.pacifico_em(&pac, ow, 30, 5, 16).is_none(), "terreno de outro, mesmo na faixa");
        assert!(b.pacifico_em(&pac, "minecraft:the_nether", 5, 5, 16).is_none(), "outro mundo");
        assert!(b.pacifico_em(&[], ow, 5, 5, 16).is_none());
    }

    #[test]
    fn breeding_food() {
        assert!(super::breeding_food("cow", "minecraft:wheat"));
        assert!(super::breeding_food("minecraft:chicken", "melon_seeds"));
        assert!(super::breeding_food("wolf", "rotten_flesh"));
        assert!(!super::breeding_food("cow", "carrot"));
        assert!(!super::breeding_food("pig", "wheat"));
        assert!(!super::breeding_food("zombie", "wheat"));
        assert!(!super::breeding_food("mule", "golden_carrot"));
    }

    #[test]
    fn breed_limit() {
        let mut cfg = Config::default();
        assert_eq!(super::breed_blocked(&cfg, "cow", 39, 79), None);
        assert_eq!(super::breed_blocked(&cfg, "minecraft:cow", 40, 40).as_deref(), Some("&cCurral cheio: limite de 40 vacas por área"));
        assert_eq!(super::breed_blocked(&cfg, "sheep", 10, 80).as_deref(), Some("&cCurral cheio: limite de 80 animais por área"));
        cfg.breed_max_total = 0;
        assert_eq!(super::breed_blocked(&cfg, "sheep", 10, 500), None);
        cfg.breed_limit = false;
        assert_eq!(super::breed_blocked(&cfg, "cow", 400, 400), None);
        assert!(super::is_animal("minecraft:cow") && !super::is_animal("zombie"));
    }

    use super::*;

    const OW: &str = "minecraft:overworld";

    fn book_with(cfg: &Config) -> Book {
        let mut b = Book::default();
        b.create(cfg, "amy", "Amy", OW, (0, 0), (19, 19), 1000, 1).unwrap();
        b
    }

    #[test]
    fn explosions_and_pistons_only_see_their_world() {
        const NE: &str = "minecraft:the_nether";
        let cfg = Config::default().cleaned();
        let b = book_with(&cfg);
        let c = &b.claims[0];
        let (x, z) = (c.x1, c.z1);
        assert_eq!(b.in_dim(Some(OW)).count(), b.claims.len());
        assert_eq!(b.in_dim(Some(NE)).count(), 0);
        // Older Pumpkin, no world: every claim counts
        assert_eq!(b.in_dim(None).count(), b.claims.len());
        // A piston just outside the claim
        assert!(b.piston_risk(Some(OW), x - 3, z));
        assert!(!b.piston_risk(Some(NE), x - 3, z));
        assert!(b.piston_risk(None, x - 3, z));
        // Inside it, or far away, it is not ours to stop
        assert!(!b.piston_risk(Some(OW), x, z));
        assert!(!b.piston_risk(Some(OW), x - 30, z));
    }

    #[test]
    fn create_checks_everything() {
        let cfg = Config::default().cleaned();
        let mut b = book_with(&cfg);
        assert_eq!(b.used("amy"), 400);
        assert_eq!(b.create(&cfg, "bob", "Bob", OW, (15, 15), (40, 40), 10_000, 1), Err(Problem::Overlaps("Amy".into())));
        assert_eq!(b.create(&cfg, "bob", "Bob", OW, (30, 30), (32, 60), 10_000, 1), Err(Problem::TooNarrow(5)));
        assert_eq!(b.create(&cfg, "bob", "Bob", OW, (30, 30), (36, 36), 10_000, 1), Err(Problem::TooSmall(100)));
        assert_eq!(b.create(&cfg, "bob", "Bob", OW, (30, 30), (49, 49), 399, 1), Err(Problem::NeedBlocks(1)));
        assert_eq!(b.create(&cfg, "bob", "Bob", OW, (0, 0), (2000, 20), 1 << 40, 1), Err(Problem::TooBig));
        // Corners in any order, and the same columns in another dimension are free
        let id = b.create(&cfg, "bob", "Bob", "minecraft:the_nether", (19, 19), (0, 0), 400, 1).unwrap();
        assert_eq!(b.claims.iter().find(|c| c.id == id).map(|c| (c.x1, c.z1, c.x2, c.z2)), Some((0, 0, 19, 19)));
        let only = Config { worlds: vec!["minecraft:overworld".into()], max_claims: 1, ..Config::default() }.cleaned();
        assert_eq!(b.create(&only, "cat", "Cat", "minecraft:the_end", (0, 0), (20, 20), 9999, 1), Err(Problem::World));
        assert_eq!(b.create(&only, "amy", "Amy", OW, (100, 100), (120, 120), 9999, 1), Err(Problem::TooMany(1)));
    }

    #[test]
    fn lookup_and_trust() {
        let cfg = Config::default().cleaned();
        let mut b = book_with(&cfg);
        b.create(&cfg, "bob", "Bob", OW, (-40, -40), (-21, -21), 1000, 1).unwrap();
        assert_eq!(b.at(OW, 19, 0).map(|c| c.owner.as_str()), Some("amy"));
        assert_eq!(b.at(OW, -21, -40).map(|c| c.owner.as_str()), Some("bob"));
        assert!(b.at(OW, 20, 0).is_none() && b.at(OW, -1, -1).is_none() && b.at("minecraft:the_nether", 5, 5).is_none());
        let c = b.get_mut(1).unwrap();
        c.trust.insert("bob".into(), CONTAINER);
        assert_eq!(c.level_of("amy", "amy"), OWNER);
        assert_eq!(c.level_of("bobkey", "bob"), CONTAINER);
        assert_eq!(c.level_of("x", "eve"), 0);
        c.trust.insert(PUBLIC.into(), ACCESS);
        assert_eq!(c.level_of("x", "eve"), ACCESS);
        assert_eq!(c.level_of("bobkey", "bob"), CONTAINER);
        assert_eq!((c.distance(5, 5), c.distance(25, 5), c.distance(-3, 30)), (0, 6, 11));
        assert!(b.near_any(25, 5, 6).is_some() && b.near_any(40, 40, 6).is_none());
        // The index survives a save and load
        let json = serde_json::to_string(&b).unwrap();
        let mut again: Book = serde_json::from_str(&json).unwrap();
        assert!(again.at(OW, 5, 5).is_none());
        again.reindex();
        assert_eq!(again.at(OW, 5, 5).map(|c| c.id), Some(1));
    }

    #[test]
    fn resize_and_remove() {
        let cfg = Config::default().cleaned();
        let mut b = book_with(&cfg);
        b.create(&cfg, "bob", "Bob", OW, (30, 0), (49, 19), 1000, 1).unwrap();
        // Growing costs only the difference
        assert_eq!(b.resize(&cfg, 1, (0, 0), (24, 19), 99), Err(Problem::NeedBlocks(1)));
        assert_eq!(b.resize(&cfg, 1, (0, 0), (24, 19), 100), Ok(()));
        assert_eq!(b.used("amy"), 500);
        assert!(b.at(OW, 24, 10).is_some());
        assert_eq!(b.resize(&cfg, 1, (0, 0), (35, 19), 9999), Err(Problem::Overlaps("Bob".into())));
        assert_eq!(b.resize(&cfg, 1, (0, 0), (3, 19), 9999), Err(Problem::TooNarrow(5)));
        // Shrinking gives blocks back
        assert_eq!(b.resize(&cfg, 1, (0, 0), (9, 9), 0), Ok(()));
        assert_eq!(b.used("amy"), 100);
        assert!(b.at(OW, 15, 15).is_none());
        assert!(b.remove(1).is_some() && b.remove(1).is_none());
        assert!(b.at(OW, 5, 5).is_none());
        assert_eq!(b.remove_all("bob"), 1);
        assert!(b.claims.is_empty());
    }

    #[test]
    fn blocks_and_rules() {
        let cfg = Config::default().cleaned();
        let mut l = Ledger { name: "Amy".into(), accrued: 0.0, bonus: 50, last_tool: 0 }; // MINEVATES PATCH: last_tool, the wait of `/claim pa`
        assert_eq!(free_blocks(&cfg, None, 0), 400);
        for _ in 0..90 {
            accrue(&cfg, &mut l);
        }
        assert_eq!(free_blocks(&cfg, Some(&l), 400), 200);
        let capped = Config { max_accrued: 10, ..cfg.clone() };
        accrue(&capped, &mut l);
        assert_eq!(l.accrued, 10.0);
        assert_eq!((block_needs("minecraft:chest"), block_needs("oak_door"), block_needs("stone"), block_needs("red_bed")), (CONTAINER, ACCESS, 0, ACCESS));
        assert_eq!((block_needs("blast_furnace"), block_needs("stone_button"), block_needs("bedrock")), (CONTAINER, ACCESS, 0));
        assert!(item_changes_world("minecraft:iron_axe") && item_changes_world("zombie_spawn_egg") && item_changes_world("bone_meal"));
        assert!(!item_changes_world("bread") && !item_changes_world("diamond_sword") && !item_changes_world("stone"));
        assert_eq!((entity_needs("cow"), entity_needs("zombie"), entity_needs("item_frame"), entity_needs("villager")), (CONTAINER, 0, BUILD, 0));
        assert_eq!((entity_needs("minecraft:oak_boat"), entity_needs("armor_stand"), entity_needs("item"), entity_needs("horse")), (CONTAINER, BUILD, 0, CONTAINER));
        assert_eq!(snake("EntityType::GlowItemFrame"), "glow_item_frame");
        assert!(is_bucket("minecraft:lava_bucket") && is_bucket("bucket") && is_bucket("water_bucket") && !is_bucket("bucket_hat"));
        let c = Claim { id: 1, owner: "a".into(), owner_name: "A".into(), dim: OW.into(), x1: 0, z1: 0, x2: 25, z2: 9, trust: BTreeMap::new(), explosions: false, created: 0 };
        let marks = outline(&c);
        assert_eq!(marks.iter().filter(|m| m.2).count(), 4);
        assert!(marks.contains(&(10, 0, false)) && marks.contains(&(20, 9, false)) && marks.len() == 8);
        assert!(c.is_corner(25, 0) && !c.is_corner(10, 0));
    }

    // MINEVATES PATCH: tests of the claim lines, the preview, the menu and the shovel, down to the end
    #[test]
    fn preview_and_max_square() {
        let cfg = Config::default().cleaned();
        let mut b = book_with(&cfg);
        b.create(&cfg, "bob", "Bob", OW, (30, 0), (49, 19), 1000, 1).unwrap();

        // Preview create: valid, too narrow, too small, overlaps neighbor, need blocks
        let ok = b.preview_create(&cfg, "cat", OW, (-30, -30), (-11, -11), 400);
        assert_eq!((ok.width, ok.depth, ok.area, ok.cost, ok.problem), (20, 20, 400, 400, None));
        assert_eq!(b.preview_create(&cfg, "cat", OW, (-30, -30), (-28, -10), 400).problem, Some(Problem::TooNarrow(5)));
        assert_eq!(b.preview_create(&cfg, "cat", OW, (-30, -30), (-24, -24), 400).problem, Some(Problem::TooSmall(100)));
        assert_eq!(b.preview_create(&cfg, "cat", OW, (15, 0), (25, 19), 400).problem, Some(Problem::Overlaps("Amy".into())));
        assert_eq!(b.preview_create(&cfg, "cat", OW, (-30, -30), (-11, -11), 350).problem, Some(Problem::NeedBlocks(50)));

        // Preview resize: grow valid, shrink negative cost, overlap, need blocks
        let grow = b.preview_resize(&cfg, 1, (0, 0), (24, 19), 100).unwrap();
        assert_eq!((grow.area, grow.cost, grow.problem), (500, 100, None));
        let shrink = b.preview_resize(&cfg, 1, (0, 0), (9, 9), 0).unwrap();
        assert_eq!((shrink.area, shrink.cost, shrink.problem), (100, -300, None));
        assert_eq!(b.preview_resize(&cfg, 1, (0, 0), (35, 19), 9999).unwrap().problem, Some(Problem::Overlaps("Bob".into())));
        assert_eq!(b.preview_resize(&cfg, 1, (0, 0), (24, 19), 99).unwrap().problem, Some(Problem::NeedBlocks(1)));

        // Max square in open wilderness: limited by free blocks (625 -> 25x25)
        let open = b.max_square_radius(&cfg, "cat", OW, -200, -200, 625).unwrap();
        assert_eq!(open, MaxSquare { side: 25, area: 625, limited_by_neighbor: false, blocking_claim: None });

        // Between Amy (x=0..19) and Bob (x=30..49): 10 blocks free, so exactly the smallest claim fits at x=25,
        // and one step to the east it does not
        let tight = b.max_square_radius(&cfg, "cat", OW, 25, 10, 5000).unwrap();
        assert_eq!(tight, MaxSquare { side: 10, area: 100, limited_by_neighbor: true, blocking_claim: Some(2) });
        assert_eq!(b.max_square_radius(&cfg, "cat", OW, 26, 10, 5000), Err(Problem::Overlaps("Bob".into())));
        // Standing at (-8, 10): distance to Amy (x1=0) is 8 -> 15x15, and 16x16 growing away from her
        let near = b.max_square_radius(&cfg, "cat", OW, -8, 10, 5000).unwrap();
        assert_eq!(near, MaxSquare { side: 16, area: 256, limited_by_neighbor: true, blocking_claim: Some(1) });
        // Even sides count: 1939 blocks pay for 44x44, and 100 for the smallest claim there is
        assert_eq!(b.max_square_radius(&cfg, "cat", OW, -200, -200, 1939).unwrap().side, 44);
        assert_eq!(b.max_square_radius(&cfg, "cat", OW, -200, -200, 100).unwrap().side, 10);
        // What is offered can be created, and one block more cannot
        for (x, z) in [(-8, 10), (-12, -9), (60, 20), (40, -30), (24, 40), (-200, 5)] {
            for free in [100, 121, 400, 625, 1939, 5000] {
                let Ok(ms) = b.max_square_radius(&cfg, "cat", OW, x, z, free) else { continue };
                let (p, q) = square_around(x, z, ms.side);
                assert_eq!(b.preview_create(&cfg, "cat", OW, p, q, free).problem, None, "{x},{z} com {free}");
                let (p, q) = square_around(x, z, ms.side + 1);
                let next = b.preview_create(&cfg, "cat", OW, p, q, free).problem;
                assert_eq!(matches!(next, Some(Problem::Overlaps(_))), ms.limited_by_neighbor, "{x},{z} com {free}: {next:?}");
                assert!(next.is_some(), "{x},{z} com {free}");
            }
        }

        // Standing inside an existing claim
        assert_eq!(b.max_square_radius(&cfg, "cat", OW, 5, 5, 5000), Err(Problem::Overlaps("Amy".into())));

        // Wrong world
        let only = Config { worlds: vec!["minecraft:overworld".into()], ..Config::default() }.cleaned();
        assert_eq!(b.max_square_radius(&only, "cat", "minecraft:the_end", 0, 0, 5000), Err(Problem::World));
    }

    #[test]
    fn nearby_and_outline_rect() {
        let cfg = Config::default().cleaned();
        let mut b = book_with(&cfg);
        b.create(&cfg, "bob", "Bob", OW, (30, 0), (49, 19), 1000, 1).unwrap();
        b.create(&cfg, "cat", "Cat", "minecraft:the_nether", (0, 0), (19, 19), 1000, 1).unwrap();

        let near: Vec<u64> = b.nearby(OW, 26, 10, 10).into_iter().map(|c| c.id).collect();
        // Distance to Bob (id 2) is 4, to Amy (id 1) is 7
        assert_eq!(near, vec![2, 1]);
        assert!(b.nearby("minecraft:the_end", 0, 0, 100).is_empty());

        // outline_rect with step=2 and deduplicated 1x1 corners
        let single = outline_rect(5, 5, 5, 5, 2, None, 100, 50);
        assert_eq!(single, vec![(5, 5, true)]);

        let rect = outline_rect(0, 0, 6, 4, 2, None, 100, 50);
        assert_eq!(rect.iter().filter(|m| m.2).count(), 4);
        assert!(rect.contains(&(2, 0, false)) && rect.contains(&(4, 4, false)) && rect.contains(&(0, 2, false)));

        // Viewport culling around center and symmetrical capping on large rectangles
        let culled = outline_rect(0, 0, 100, 100, 2, Some((0, 0)), 10, 50);
        assert!(culled.iter().all(|&(x, z, _)| x <= 10 && z <= 10));
        assert!(culled.contains(&(0, 0, true)) && !culled.contains(&(100, 100, true)));
        assert!(culled.iter().any(|&(x, z, _)| x == 0 && z > 0 && z <= 10));

        let capped = outline_rect(0, 0, 100, 100, 2, Some((0, 0)), 100, 12);
        assert_eq!(capped.len(), 12);
        assert!(capped.iter().any(|&(x, z, c)| !c && (x == 0 || x == 100) && z > 0));
    }

    #[test]
    fn visual_config() {
        let default_cfg = Config::default();
        assert_eq!(default_cfg.view_radius, 16);

        let partial: Config = toml::from_str("view-radius = 32\n").unwrap();
        assert_eq!(partial.view_radius, 32);
        assert_eq!(partial.adjacent_margin, 4);
        assert!(!partial.center_markers);
        assert!(partial.claim_lines && !partial.border_always);
        assert!(!toml::from_str::<Config>("claim-lines = false\n").unwrap().claim_lines);

        // The options of the particles are gone: an old config that still has them loads all the same
        assert_eq!(toml::from_str::<Config>("max-particles = 100\noutline-step = 4\nrefresh-seconds = 1\n").unwrap().view_radius, 16);
        let clamped = Config { view_radius: 4, adjacent_margin: 99, ..Config::default() }.cleaned();
        assert_eq!(clamped.view_radius, 8);
        assert_eq!(clamped.adjacent_margin, 48);
        let clamped_high = Config { view_radius: 96, adjacent_margin: 0, ..Config::default() }.cleaned();
        assert_eq!(clamped_high.view_radius, 48);
        assert_eq!(clamped_high.adjacent_margin, 1);
    }

    #[test]
    fn adjacent_visible_claims() {
        let cfg = Config::default().cleaned();
        let mut b = Book::default();
        // Current claim (id 1): 0..19, 0..19
        b.create(&cfg, "amy", "Amy", OW, (0, 0), (19, 19), 5000, 1).unwrap();
        // Touching neighbor (id 2): 20..39, 0..19 (rect_distance == 1)
        b.create(&cfg, "bob", "Bob", OW, (20, 0), (39, 19), 5000, 1).unwrap();
        // Touching neighbor on negative side (id 3): -15..-1, 0..19 (rect_distance == 1)
        b.create(&cfg, "cat", "Cat", OW, (-15, 0), (-1, 19), 5000, 1).unwrap();
        // Far claim outside adjacent_margin 4 and view_radius 16 (id 4): 40..59, 0..19 (rect_distance == 21)
        b.create(&cfg, "dan", "Dan", OW, (40, 0), (59, 19), 5000, 1).unwrap();

        let c1 = b.claims[0].clone();
        let c2 = b.claims[1].clone();
        let c4 = b.claims[3].clone();
        assert_eq!(c1.rect_distance(&c2), 1);
        assert_eq!(c1.rect_distance(&c4), 21);

        // Standing inside Amy's claim: sees Amy (1) + Bob (2) + Cat (3) within 4 blocks, excludes Dan (4)
        let vis: Vec<u64> = b.visible_claims(OW, 10, 10, 16, 4, 4).into_iter().map(|c| c.id).collect();
        assert_eq!(vis, vec![1, 2, 3]);
        // Claim at rect_distance == 5 is excluded when adjacent_margin == 4
        b.create(&cfg, "eva", "Eva", OW, (0, 25), (19, 35), 5000, 1).unwrap();
        let vis2: Vec<u64> = b.visible_claims(OW, 10, 10, 16, 4, 4).into_iter().map(|c| c.id).collect();
        assert_eq!(vis2, vec![1, 2, 3]);

        // Standing in wilderness: only claims within 16 blocks (excludes Dan at x=40..59, dist=30)
        let wild: Vec<u64> = b.visible_claims(OW, 10, -5, 16, 4, 4).into_iter().map(|c| c.id).collect();
        assert_eq!(wild, vec![1, 2, 3]);

        // Regression: removing middle claim reindexes cleanly without stale index / panic
        assert!(b.remove(2).is_some());
        assert!(b.at(OW, 25, 10).is_none());
        let after_rm: Vec<u64> = b.visible_claims(OW, 10, 10, 16, 4, 4).into_iter().map(|c| c.id).collect();
        assert_eq!(after_rm, vec![1, 3]);

        // Large 100x100 claim: standing at center (50, 50) still finds touching neighbor (>16b from player)
        let mut big = Book::default();
        let big_id = big.create(&cfg, "amy", "Amy", OW, (0, 0), (99, 99), 20_000, 1).unwrap();
        let touch_id = big.create(&cfg, "bob", "Bob", OW, (100, 40), (119, 59), 5000, 1).unwrap();
        let _far_id = big.create(&cfg, "dan", "Dan", OW, (130, 40), (149, 59), 5000, 1).unwrap();
        let big_vis: Vec<u64> = big.visible_claims(OW, 50, 50, 16, 4, 4).into_iter().map(|c| c.id).collect();
        assert_eq!(big_vis, vec![big_id, touch_id]);

        // Direct trust vs public trust: stranger has public_level > 0, but direct_level_of == 0
        big.get_mut(big_id).unwrap().trust.insert(PUBLIC.into(), ACCESS);
        let big_cl = big.claims.iter().find(|c| c.id == big_id).unwrap();
        assert_eq!(big_cl.direct_level_of("stranger", "stranger"), 0);
        assert_eq!(big_cl.public_level(), ACCESS);
        assert_eq!(big_cl.level_of("stranger", "stranger"), ACCESS);
    }

    #[test]
    fn max_text_is_one_fact_per_line() {
        let ms = MaxSquare { side: 21, area: 441, limited_by_neighbor: true, blocking_claim: Some(4) };
        let text = max_fits_text(&ms, Some("Eve"), "Fulano", 12_379, &preview_code(OW, (-5, 40, 15, 60)));
        assert_eq!(text.lines().count(), 5);
        assert!(text.contains("21 x 21") && text.contains("&eEve") && text.contains("441 blocos") && text.contains("11.938"));
        assert!(text.contains("|/claim confirmar 21,-5,40,overworld|") && text.contains("|/claim cancelar]]"));
        assert_ne!(preview_code(OW, (-5, 40, 15, 60)), preview_code("minecraft:the_nether", (-5, 40, 15, 60)));
        assert!(max_fits_text(&ms, Some("fulano"), "Fulano", 500, "").contains("outro terreno seu"));
        assert!(max_fits_text(&ms, None, "Fulano", 500, "").contains("seu saldo"));
        assert_eq!(["7", "1.000", "-12.345.678"], [thousands(7), thousands(1000), thousands(-12_345_678)].each_ref().map(String::as_str));
        assert_eq!(unmark("a [[&b[SIM]|/x y]] b [[c|/d]]"), "a &b[SIM] b c");
        assert_eq!(unmark("sem botao"), "sem botao");
        assert_eq!(unmark(&created_text(12, 20, 2260)), "&a&lTerreno criado: 12 x 20\n &7Saldo: &f2.260 blocos\n &7So voce constroi aqui. &b[DEIXAR UM AMIGO CONSTRUIR]");
    }

    #[test]
    fn delete_button_names_its_claim() {
        let cfg = Config::default().cleaned();
        let mut b = Book::default();
        let id = b.create(&cfg, "amy", "Amy", OW, (0, 0), (19, 9), 5000, 1).unwrap();
        let text = delete_text(b.claims.iter().find(|cl| cl.id == id).unwrap());
        assert!(text.contains("20 x 10") && text.contains("&f200 "), "{text}");
        assert!(text.contains(&format!("[CONFIRMAR]|/claim apagar confirmar {id}|")) && text.contains("[CANCELAR]|/claim cancelar|"), "{text}");
    }

    #[test]
    fn drawing_never_passes_the_limit() {
        // Stood in 9, four neighbors, two just inspected: one of them is a neighbor already
        assert_eq!(drawing_order(Some(9), &[7, 2], &[9, 1, 2, 3, 4]), [9, 7, 2, 1, 3]);
        assert_eq!(drawing_order(Some(9), &[1, 2, 3, 4, 5, 6], &[9]), [9, 1, 2, 3, 4]);
        assert_eq!(drawing_order(None, &[], &[1, 2, 3, 4]), [1, 2, 3, 4]);
        assert_eq!(drawing_order(None, &[8], &[]), [8]);
    }

    #[test]
    fn who_was_left_out_is_first_even_if_the_list_changed() {
        let start = |saved: Option<(&str, usize)>, list: &[&'static str]| {
            let at = start_turn(saved.map(|(k, i)| (k.to_owned(), i)), list.len(), |next| list.iter().position(|k| *k == next));
            list.get(at).copied()
        };
        let ana = Some(("ana", 3));
        assert_eq!(start(ana, &["caio", "bia", "davi", "ana", "leo"]), Some("ana"));
        // Somebody before her left, joined, or went to another world
        assert_eq!(start(ana, &["caio", "davi", "ana", "leo"]), Some("ana"));
        assert_eq!(start(ana, &["caio", "bia", "eve", "davi", "ana", "leo"]), Some("ana"));
        assert_eq!(start(ana, &["ana", "caio"]), Some("ana"));
        // She left: whoever has her place now, or the first when she was the last
        assert_eq!(start(ana, &["caio", "bia", "davi", "leo"]), Some("leo"));
        assert_eq!(start(ana, &["caio", "bia", "davi"]), Some("caio"));
        // More people left than the place she had, or one player is all there is
        assert_eq!(start(ana, &["caio", "bia"]), Some("bia"));
        assert_eq!(start(ana, &["caio"]), Some("caio"));
        assert_eq!(start(ana, &["ana"]), Some("ana"));
        // Nobody was left out, or nobody is here
        assert_eq!(start(None, &["caio", "bia"]), Some("caio"));
        assert_eq!(start(ana, &[]), None);
    }

    #[test]
    fn tools_that_only_open() {
        for (item, block) in [("iron_hoe", "minecraft:chest"), ("minecraft:iron_axe", "barrel"), ("stone_shovel", "oak_door"), ("iron_hoe", "campfire")] {
            assert!(tool_does_nothing(item, block), "{item} {block}");
        }
        for (item, block) in [("iron_hoe", "dirt"), ("iron_axe", "oak_log"), ("iron_axe", "copper_chest"), ("iron_shovel", "campfire"), ("flint_and_steel", "chest"), ("zombie_spawn_egg", "chest")] {
            assert!(!tool_does_nothing(item, block), "{item} {block}");
        }
    }

    #[test]
    fn menu_is_short_and_shows_what_applies() {
        let (out, own) = (menu_text(1939, false), menu_text(1939, true));
        assert_eq!((out.lines().count(), own.lines().count()), (4, 5));
        assert!(out.contains("1.939") && !out.contains("|/claim apagar|") && own.contains("|/claim apagar|"));
        // Who cannot click learns where every command is written out; the hover text stays out of the plain version
        assert!(unmark(out.lines().last().unwrap()).ends_with("/claim ajuda"));
        assert_eq!(unmark(out.lines().nth(1).unwrap()), " &7Criar: &b[Maior possivel] &b[Tamanho] &b[Pa]");
    }

    #[test]
    fn old_commands_still_run() {
        assert_eq!(old_command("trust Bob").as_deref(), Some("claims trust Bob"));
        assert_eq!(old_command("/AbandonClaim").as_deref(), Some("claims AbandonClaim"));
        assert!(["claim", "claims trust Bob", "trusted", "msg Bob trust", ""].iter().all(|s| old_command(s).is_none()));
        assert!(OLD_COMMANDS.iter().all(|old| !help_text().contains(old)));
    }

    #[test]
    fn help_explains_every_command() {
        let out = help_text();
        let plain = ["&a", "&l", "&b", "&7", "&e", "&f"].iter().fold(unmark(&out), |t, code| t.replace(code, ""));
        assert!(["max", "criar", "pa", "cancelar", "ver", "info", "lista", "amigo", "remover", "explosoes", "apagar"].iter().all(|w| plain.contains(&format!("/claim {w}"))));
        // The open chat shows 20 lines of about 53 letters
        assert!(plain.lines().count() <= 20 && plain.lines().all(|l| l.chars().count() <= 58), "{plain}");
        // One click never opens the claim to the clan or to explosions
        assert!(out.contains("|/claim amigo cla |") && out.contains("|/claim explosoes |"));
    }

    #[test]
    fn typed_size_is_the_size() {
        for n in [1, 10, 11, 50, 51, MAX_SIDE] {
            let ((x1, z1), (x2, z2)) = square_around(7, -8, n);
            assert_eq!((x2 - x1 + 1, z2 - z1 + 1), (n, n));
            assert!(x1 <= 7 && 7 <= x2 && z1 <= -8 && -8 <= z2);
        }
        assert_eq!(square_around(0, 0, 11), ((-5, -5), (5, 5)));
    }

    #[test]
    fn each_line_has_its_own_drawing() {
        let rect = (2, 2, 12, 12);
        let side = |line, at: fn(i32) -> (i32, i32)| -> String {
            (2..=12)
                .map(|i| match line_cell(line, rect, at(i).0, at(i).1) {
                    Cell::Main => '#',
                    Cell::Black => 'x',
                    Cell::Gap => '.',
                })
                .collect()
        };
        for at in [(|i| (i, 2)) as fn(i32) -> (i32, i32), |i| (i, 12), |i| (2, i), |i| (12, i)] {
            assert_eq!(side(Line::Solid, at), "###########");
            assert_eq!(side(Line::Dashed, at), "###.###.###");
            assert_eq!(side(Line::Dotted, at), "#.#.#.#.#.#");
            assert_eq!(side(Line::Zebra, at), "#x#x#x#x#x#");
        }
    }

    #[test]
    fn only_the_item_that_left_this_hand_is_the_thrown_shovel() {
        let hand = (0.5, 121.32, 0.5);
        let tick = |pos: (f64, f64, f64), v: (f64, f64, f64)| {
            let v = (v.0, v.1 - 0.04, v.2);
            ((pos.0 + v.0, pos.1 + v.1, pos.2 + v.2), (v.0 * 0.98, v.1 * 0.98, v.2 * 0.98))
        };
        let start = (0.013, 0.127, 0.291);
        assert!(thrown_from(hand, hand, start));
        let (pos, v) = tick(hand, start);
        assert!(thrown_from(hand, pos, v));
        let (pos2, v2) = tick(pos, v);
        assert!(thrown_from(hand, pos2, v2));
        // Against a wall: that side stopped
        assert!(thrown_from(hand, (pos.0, pos.1, 0.675), (v.0, v.1, 0.0)));
        // Somebody else beside, a block broken there, an item lying at the feet or falling past
        let (other, vo) = tick((0.9, 121.32, 0.5), start);
        assert!(!thrown_from(hand, other, vo));
        assert!(!thrown_from(hand, (0.6, 120.4, 0.4), (0.02, 0.15, -0.03)));
        assert!(!thrown_from(hand, (0.5, 120.0, 0.5), (0.0, 0.0, 0.0)));
        assert!(!thrown_from(hand, (0.5, 121.0, 0.5), (0.0, -0.3, 0.0)));
    }

    #[test]
    fn glass_border_is_continuous_and_skips_odd_blocks() {
        // step 1 = every block of the perimeter, each once
        let pts = outline_rect(2, 2, 12, 12, 1, Some((0, 0)), 32, 320);
        let unique: std::collections::HashSet<_> = pts.iter().map(|p| (p.0, p.1)).collect();
        assert_eq!((pts.len(), unique.len()), (40, 40));
        assert_eq!(pts.iter().filter(|p| p.2).count(), 4);
        for ok in ["minecraft:grass_block", "stone", "sand", "bedrock", "snow_block", "oak_planks"] {
            assert!(safe_for_border(ok), "{ok}");
        }
        for bad in ["air", "water", "chest", "oak_slab", "farmland", "dirt_path", "soul_sand", "snow", "oak_leaves", "brewing_stand"] {
            assert!(!safe_for_border(bad), "{bad}");
        }
    }

    #[test]
    fn border_looks_for_the_ground_under_plants_snow_and_leaves() {
        // (name, air, liquid, no collision)
        for plant in ["short_grass", "tall_grass", "dandelion", "poppy", "wheat", "oak_sapling", "sugar_cane", "fire", "torch", "rail"] {
            assert_eq!(ground_kind(plant, false, false, true), Ground::Cover, "{plant}");
        }
        assert_eq!(ground_kind("minecraft:air", true, false, true), Ground::Cover);
        assert_eq!(ground_kind("oak_leaves", false, false, false), Ground::Cover);
        assert_eq!(ground_kind("snow", false, false, true), Ground::Snow);
        // Thick snow has a height, and nothing flat can take its place
        assert_eq!(ground_kind("snow", false, false, false), Ground::Other);
        assert_eq!(ground_kind("oak_log", false, false, false), Ground::Log);
        assert_eq!(ground_kind("stripped_birch_log", false, false, false), Ground::Log);
        for ground in ["minecraft:grass_block", "stone", "sand", "snow_block", "oak_planks"] {
            assert_eq!(ground_kind(ground, false, false, false), Ground::Safe, "{ground}");
        }
        // Water has no collision either, and is never looked through
        assert_eq!(ground_kind("water", false, true, true), Ground::Other);
        assert_eq!(ground_kind("minecraft:water", false, false, true), Ground::Other);
        for other in ["chest", "oak_slab", "farmland", "moss_carpet", "bamboo"] {
            assert_eq!(ground_kind(other, false, false, false), Ground::Other, "{other}");
        }
        assert_eq!(ground_kind("nether_portal", false, false, true), Ground::Other);
        assert_eq!(ground_kind("powder_snow", false, false, true), Ground::Other);
    }

    #[test]
    fn window_slots_of_the_player() {
        // Chest: 27 of its own, then the inventory, then the hotbar
        assert_eq!([26, 27, 53, 54, 62, 63].map(|raw| inventory_slot(27, raw)), [None, Some(9), Some(35), Some(0), Some(8), None]);
        // The player's own screen: the off hand (45) is not one of them, nor is a click outside
        assert_eq!([-999, 4, 9, 36, 44, 45].map(|raw| inventory_slot(9, raw)), [None, None, Some(9), Some(0), Some(8), None]);
    }

    #[test]
    fn shovel_only_changes_dirt_and_campfires() {
        for yes in ["minecraft:grass_block", "dirt", "coarse_dirt", "podzol", "mycelium", "rooted_dirt", "campfire", "soul_campfire"] {
            assert!(shovel_changes(yes), "{yes}");
        }
        for no in ["stone", "chest", "oak_door", "dirt_path", "farmland", "sand"] {
            assert!(!shovel_changes(no), "{no}");
        }
        assert!(["minecraft:dirt_path", "campfire"].iter().all(|b| shovel_result(b)) && !shovel_result("minecraft:farmland"));
        assert!(changes_like_a_shovel("minecraft:iron_shovel") && changes_like_a_shovel("minecraft:water_bucket"));
        assert!(!changes_like_a_shovel("minecraft:iron_sword") && !changes_like_a_shovel("minecraft:iron_hoe"));
    }
}
