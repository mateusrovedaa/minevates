//! Graves: what a player carried when they died, kept where they died. No server needed here.
//!
//! Items are kept as the text of `mcsv_common::items` (every part of the item) with the slot
//! they were in, so they go back where they were.
use serde::{Deserialize, Serialize};

pub const NS: &str = "graves";
/// Longest item text a grave keeps; a longer item (a full shulker box) is left to the game.
pub const MAX_ITEM: usize = 30_000;
/// Slots: 0 to 35 the inventory, then these.
pub const HEAD: u8 = 100;
pub const CHEST: u8 = 101;
pub const LEGS: u8 = 102;
pub const FEET: u8 = 103;
pub const OFF_HAND: u8 = 104;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Config {
    pub language: String,
    /// Minutes a grave lasts (0 = until it is emptied).
    pub expire_minutes: u32,
    /// Minutes after which anyone may open it (0 = only its owner, ever).
    pub public_minutes: u32,
    /// Armor and the off hand go into the grave too, as in the game.
    pub take_armor: bool,
    /// MINEVATES PATCH: areas with no graves (the clan war arena): who dies there drops
    /// everything as in plain Minecraft.
    pub sem_tumulo: Vec<Area>,
    /// MINEVATES PATCH: an arrow over the hotbar and a beam of light lead the owner to their last grave.
    pub guia: bool,
}

/// MINEVATES PATCH: a box of columns, corners included, in one world.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Area {
    pub nome: String,
    pub mundo: String,
    pub x1: i32,
    pub z1: i32,
    pub x2: i32,
    pub z2: i32,
}

impl Area {
    pub fn contem(&self, mundo: &str, x: f64, z: f64) -> bool {
        let (x, z) = (x.floor() as i32, z.floor() as i32);
        self.mundo == mundo && (self.x1.min(self.x2)..=self.x1.max(self.x2)).contains(&x) && (self.z1.min(self.z2)..=self.z1.max(self.z2)).contains(&z)
    }
}

impl Default for Config {
    fn default() -> Self {
        // MINEVATES PATCH: `sem_tumulo` and `guia`
        Config { language: "th".into(), expire_minutes: 120, public_minutes: 30, take_armor: true, sem_tumulo: Vec::new(), guia: false }
    }
}

impl Config {
    pub fn cleaned(mut self) -> Config {
        self.language = if self.language.eq_ignore_ascii_case("en") { "en".into() } else { "th".into() };
        self.expire_minutes = self.expire_minutes.min(60 * 24 * 30);
        self
    }

    pub fn thai(&self) -> bool {
        self.language == "th"
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub slot: u8,
    pub item: String,
    pub count: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grave {
    pub id: u64,
    pub owner: String,
    pub owner_name: String,
    pub world: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Epoch seconds.
    pub made: u64,
    pub items: Vec<Kept>,
    /// MINEVATES PATCH: the owner was here already, or asked not to be led here.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sem_guia: bool,
}

impl Grave {
    pub fn expired(&self, cfg: &Config, now: u64) -> bool {
        cfg.expire_minutes > 0 && now >= self.made + u64::from(cfg.expire_minutes) * 60
    }

    /// May this player open it?
    pub fn may_open(&self, cfg: &Config, player: &str, admin: bool, now: u64) -> bool {
        admin || self.owner == player || (cfg.public_minutes > 0 && now >= self.made + u64::from(cfg.public_minutes) * 60)
    }

    /// Seconds until it is gone; none when it never goes.
    pub fn left(&self, cfg: &Config, now: u64) -> Option<u64> {
        (cfg.expire_minutes > 0).then(|| (self.made + u64::from(cfg.expire_minutes) * 60).saturating_sub(now))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Yard {
    pub next_id: u64,
    pub graves: Vec<Grave>,
}

/// Where a grave goes for a death at `y`: never below the bottom of the world.
pub fn grave_y(y: f64, min_y: i32) -> f64 {
    if y.is_finite() { y.max(f64::from(min_y) + 1.0) } else { f64::from(min_y) + 1.0 }
}

/// The order items go back: each to its own slot when that is empty, the rest to empty slots.
/// `free(slot)` says whether a slot is empty; returns (item index, slot) pairs.
pub fn placement(items: &[Kept], free: &dyn Fn(u8) -> bool) -> Vec<(usize, u8)> {
    let mut taken: Vec<u8> = Vec::new();
    let mut out = Vec::new();
    let mut later = Vec::new();
    for (i, k) in items.iter().enumerate() {
        if free(k.slot) && !taken.contains(&k.slot) {
            taken.push(k.slot);
            out.push((i, k.slot));
        } else {
            later.push(i);
        }
    }
    let mut spare = (0u8..36).filter(|s| free(*s) && !taken.contains(s));
    for i in later {
        match spare.next() {
            Some(s) => out.push((i, s)),
            None => break,
        }
    }
    out
}

pub fn span(th: bool, secs: u64) -> String {
    let (h, m) = (secs / 3600, secs / 60 % 60);
    match (h, th) {
        (0, true) => format!("{} นาที", m.max(1)),
        (0, false) => format!("{}m", m.max(1)),
        (_, true) => format!("{h} ชม. {m} นาที"),
        (_, false) => format!("{h}h {m}m"),
    }
}

/// MINEVATES PATCH: `/grave abrir`. The closest grave this player may open within `max` blocks,
/// for when the click does not reach it (on top of a chest, Bedrock clients).
#[allow(clippy::too_many_arguments)]
pub fn nearest_openable(graves: &[Grave], cfg: &Config, player: &str, admin: bool, world: &str, pos: (f64, f64, f64), now: u64, max: f64) -> Option<u64> {
    let d2 = |g: &Grave| (g.x - pos.0).powi(2) + (g.y - pos.1).powi(2) + (g.z - pos.2).powi(2);
    graves
        .iter()
        .filter(|g| g.world == world && d2(g) <= max * max && g.may_open(cfg, player, admin, now))
        .min_by(|a, b| d2(a).total_cmp(&d2(b)))
        .map(|g| g.id)
}

/// MINEVATES PATCH: what a grave holds after someone took items through its window. `janela`
/// is each window slot as (item text, count); `slots` the inventory slot of the item each window
/// slot showed when it opened, so what the owner gets back later still goes where it was.
pub fn depois_da_janela(slots: &[u8], janela: &[Option<(String, u8)>]) -> Vec<Kept> {
    janela
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.as_ref().map(|(item, count)| Kept { slot: slots.get(i).copied().unwrap_or(0), item: item.clone(), count: *count }))
        .collect()
}

/// MINEVATES PATCH: the grave a player is led to: their newest one they were not at yet.
pub fn a_guiar<'a>(graves: &'a [Grave], player: &str) -> Option<&'a Grave> {
    graves.iter().filter(|g| g.owner == player && !g.sem_guia).max_by_key(|g| g.id)
}

/// MINEVATES PATCH: closer than this to the grave's column there is no way to point, only up or down.
const EM_CIMA: f64 = 3.0;

/// MINEVATES PATCH: which way to turn: 0 = ahead, then clockwise in eighths. Yaw as in the game (0 = +z, 90 = -x).
/// `antes` is the way shown now: it stays a little past its edge, or the arrow would flicker between two.
pub fn direcao(yaw: f32, dx: f64, dz: f64, antes: Option<usize>) -> usize {
    let oitavos = ((-dx).atan2(dz).to_degrees() - f64::from(yaw)).rem_euclid(360.0) / 45.0;
    if let Some(d) = antes.filter(|d| *d < 8) {
        let desvio = (oitavos - d as f64).abs();
        if desvio.min(8.0 - desvio) < 0.7 {
            return d;
        }
    }
    oitavos.round() as usize % 8
}

/// MINEVATES PATCH: the line over the hotbar for a player at `pos` looking at `yaw`, in the grave's world. The first
/// value tells when the way changed, not only the distance; `antes` is the one shown now.
pub fn seta(g: &Grave, pos: (f64, f64, f64), yaw: f32, min_y: i32, antes: Option<usize>) -> (usize, String) {
    let (dx, dy, dz) = (g.x - pos.0, g.y - pos.1, g.z - pos.2);
    let longe = dx.hypot(dz);
    // A death in the void leaves the grave at the bottom of the world: said from afar, and never "go down"
    // Only in the End: elsewhere that height is the bedrock floor
    let vazio = g.world == "minecraft:the_end" && g.y <= f64::from(min_y) + 1.0;
    if longe >= EM_CIMA {
        let d = direcao(yaw, dx, dz, antes);
        // The light comes out on top of the hill or cave: the height tells who is below not to climb
        let altura = match dy {
            _ if vazio => " &c(no fundo do mundo, cuidado)".to_owned(),
            d if d <= -2.0 => format!(" &7· &b{:.0} abaixo", -d),
            d if d >= 2.0 => format!(" &7· &b{d:.0} acima"),
            _ => " &7· &bna sua altura".to_owned(),
        };
        let atras = if d == 4 { " &7(atras de voce)" } else { "" };
        return (d, format!("&e&l{} &fSeu tumulo &7· &e{longe:.0} blocos{altura}{atras}", ["↑", "↗", "→", "↘", "↓", "↙", "←", "↖"][d]));
    }
    if vazio && dy <= -2.0 {
        return (8, "&fSeu tumulo &7· &cno fundo do mundo, cuidado".to_owned());
    }
    match dy {
        d if d <= -2.0 => (9, format!("&fSeu tumulo &7· &e{:.0} blocos abaixo", -d)),
        d if d >= 2.0 => (10, format!("&fSeu tumulo &7· &e{d:.0} blocos acima")),
        _ => (11, "&fSeu tumulo &7· &aaqui".to_owned()),
    }
}

/// MINEVATES PATCH: where a grave in another world is.
pub fn outro_mundo(world: &str) -> String {
    let onde = match world.trim_start_matches("minecraft:") {
        "overworld" => "no mundo normal",
        "the_nether" => "no Nether",
        "the_end" => "no End",
        outro => return format!("&fSeu tumulo esta em &e{outro}"),
    };
    format!("&fSeu tumulo esta &e{onde}")
}

/// MINEVATES PATCH: what the beam needs to know about a block.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Bloco {
    /// Light goes through: air, water, glass, leaves, plants.
    Passa,
    /// A block that a fake one can stand in for.
    Cheio,
    /// Stops the light but is used by the player: a furnace, a barrel.
    Outro,
}

/// MINEVATES PATCH: how far from the grave's column the beam may stand, and how deep it looks for ground.
const FEIXE_LADO: i32 = 4;
const FEIXE_FUNDO: i32 = 96;

/// MINEVATES PATCH: the block the beam may stand in for in a column: the highest one that stops light, whole, over 3x3
/// whole blocks for the base. The second value tells if whole blocks surround it, so only the beacon itself is seen.
pub fn lugar_do_feixe(x: i32, z: i32, topo: i32, min_y: i32, bloco: &mut dyn FnMut(i32, i32, i32) -> Bloco) -> Option<(i32, bool)> {
    let fundo = topo.saturating_sub(FEIXE_FUNDO).max(min_y + 1);
    let (y, chao) = (fundo..=topo).rev().map(|y| (y, bloco(x, y, z))).find(|(_, b)| *b != Bloco::Passa)?;
    let mut cheio = |y: i32| (-1..=1).all(|a| (-1..=1).all(|b| bloco(x + a, y, z + b) == Bloco::Cheio));
    (chao == Bloco::Cheio && cheio(y - 1)).then(|| (y, cheio(y)))
}

/// MINEVATES PATCH: columns to try for the beam, the closest to the grave first.
pub fn colunas(x: i32, z: i32) -> Vec<(i32, i32)> {
    let mut v: Vec<(i32, i32)> = (-FEIXE_LADO..=FEIXE_LADO).flat_map(|a| (-FEIXE_LADO..=FEIXE_LADO).map(move |b| (a, b))).collect();
    v.sort_by_key(|(a, b)| a * a + b * b);
    v.into_iter().map(|(a, b)| (x + a, z + b)).collect()
}

#[cfg(test)]
mod minevates_guia_tests {
    use super::*;

    fn tumulo(id: u64, owner: &str, x: f64, y: f64, z: f64) -> Grave {
        Grave { id, owner: owner.into(), owner_name: owner.into(), world: "minecraft:overworld".into(), x, y, z, made: 0, items: vec![], sem_guia: false }
    }

    #[test]
    fn a_seta_gira_com_quem_olha() {
        // Grave to the north (-z): yaw 180 looks at it
        for (yaw, d) in [(180.0, 0), (-180.0, 0), (135.0, 1), (90.0, 2), (0.0, 4), (360.0, 4), (-90.0, 6), (-135.0, 7), (900.0, 0)] {
            assert_eq!(direcao(yaw, 0.0, -10.0, None), d, "yaw {yaw}");
        }
        // To the west (-x) and to the east
        assert_eq!(direcao(90.0, -10.0, 0.0, None), 0);
        assert_eq!(direcao(-90.0, 10.0, 0.0, None), 0);
        // Just short of a full turn is still ahead
        assert_eq!(direcao(181.0, 0.0, -10.0, None), 0);
        // On the edge between two ways (22.5 degrees) the arrow shown stays, also across the full turn
        assert_eq!([Some(0), Some(1)].map(|a| direcao(180.0 - 23.0, 0.0, -10.0, a)), [0, 1]);
        assert_eq!([Some(0), Some(7)].map(|a| direcao(180.0 + 23.0, 0.0, -10.0, a)), [0, 7]);
        assert_eq!(direcao(180.0 - 33.0, 0.0, -10.0, Some(0)), 1);
        assert_eq!(direcao(180.0, 0.0, -10.0, Some(12)), 0, "came from another world");
    }

    #[test]
    fn o_que_a_barra_diz() {
        let g = tumulo(1, "ana", 0.0, 60.0, 0.0);
        assert_eq!(seta(&g, (0.0, 60.0, 143.0), 180.0, -64, None).1, "&e&l↑ &fSeu tumulo &7· &e143 blocos &7· &bna sua altura");
        // From afar too: on top of the hill the grave is under, and below it
        assert!(seta(&g, (0.0, 93.0, 40.0), 180.0, -64, None).1.ends_with("40 blocos &7· &b33 abaixo"));
        assert!(seta(&g, (0.0, 10.0, 40.0), 180.0, -64, None).1.ends_with("40 blocos &7· &b50 acima"));
        assert!(seta(&g, (0.0, 60.0, 143.0), 0.0, -64, None).1.ends_with("(atras de voce)"));
        assert!(seta(&g, (0.5, 72.0, 0.5), 0.0, -64, None).1.contains("12 blocos abaixo"));
        assert!(seta(&g, (0.5, 50.0, 0.5), 0.0, -64, None).1.contains("10 blocos acima"));
        assert!(seta(&g, (0.5, 60.0, 0.5), 0.0, -64, None).1.contains("aqui"));
        // Died in the void: no "abaixo"
        let mut g = tumulo(1, "ana", 0.0, grave_y(-90.0, 0), 0.0);
        g.world = "minecraft:the_end".into();
        let t = seta(&g, (0.5, 60.0, 0.5), 0.0, 0, None).1;
        assert!(t.contains("cuidado") && !t.contains("abaixo"), "{t}");
        assert!(seta(&g, (50.0, 60.0, 0.0), 90.0, 0, None).1.contains("50 blocos &c(no fundo do mundo, cuidado)"));
        assert!(seta(&g, (50.0, 60.0, 0.0), -90.0, 0, None).1.ends_with("(atras de voce)"), "a bare down arrow reads as go down");
        // On the bedrock floor of the overworld there is ground: how far down is told
        let g = tumulo(1, "ana", 0.0, grave_y(-63.0, -64), 0.0);
        assert!(seta(&g, (0.5, 57.0, 0.5), 0.0, -64, None).1.contains("120 blocos abaixo"));
        assert!(outro_mundo("minecraft:the_nether").contains("no Nether"));
    }

    #[test]
    fn guia_para_o_ultimo_que_falta() {
        let mut v = vec![tumulo(1, "ana", 0.0, 0.0, 0.0), tumulo(2, "bob", 0.0, 0.0, 0.0), tumulo(3, "ana", 0.0, 0.0, 0.0)];
        assert_eq!(a_guiar(&v, "ana").map(|g| g.id), Some(3));
        v[2].sem_guia = true;
        assert_eq!(a_guiar(&v, "ana").map(|g| g.id), Some(1));
        v[0].sem_guia = true;
        assert!(a_guiar(&v, "ana").is_none());
        // A file from before the guide still loads, and one without the mark is written as before
        let velho = r#"{"id":1,"owner":"a","owner_name":"A","world":"w","x":0.0,"y":0.0,"z":0.0,"made":1,"items":[]}"#;
        let g: Grave = serde_json::from_str(velho).unwrap();
        assert_eq!(serde_json::to_string(&g).unwrap(), velho);
    }

    #[test]
    fn o_feixe_so_em_chao_inteiro() {
        // Flat ground at 63 under a tree's leaves
        let mut chao = |_: i32, y: i32, _: i32| if y <= 63 { Bloco::Cheio } else { Bloco::Passa };
        assert_eq!(lugar_do_feixe(0, 0, 70, -64, &mut chao), Some((63, true)));
        // One block higher than its surroundings: it fits, but the base shows
        let mut morro = |x: i32, y: i32, z: i32| if y <= 63 || (y == 64 && x == 0 && z == 0) { Bloco::Cheio } else { Bloco::Passa };
        assert_eq!(lugar_do_feixe(0, 0, 70, -64, &mut morro), Some((64, false)));
        // A furnace on top, a one-block floor over a cave, and the void
        let mut forno = |x: i32, y: i32, z: i32| if (x, y, z) == (0, 64, 0) { Bloco::Outro } else { chao(x, y, z) };
        assert_eq!(lugar_do_feixe(0, 0, 70, -64, &mut forno), None);
        let mut fino = |_: i32, y: i32, _: i32| if y == 63 { Bloco::Cheio } else { Bloco::Passa };
        assert_eq!(lugar_do_feixe(0, 0, 70, -64, &mut fino), None);
        assert_eq!(lugar_do_feixe(0, 0, -65, -64, &mut |_, _, _| Bloco::Passa), None);
        assert_eq!(colunas(5, 5)[0], (5, 5));
        assert_eq!(colunas(5, 5).len(), 81);
    }
}

#[cfg(test)]
mod minevates_janela_tests {
    use super::*;

    #[test]
    fn janela_tira_so_o_que_foi_pego() {
        let slots = [HEAD, 3, 7, 9];
        // Pegou o capacete e metade da terra
        let janela = vec![None, Some(("dirt".to_owned(), 32)), Some(("bread".to_owned(), 5)), None];
        let depois = depois_da_janela(&slots, &janela);
        assert_eq!(depois, vec![Kept { slot: 3, item: "dirt".into(), count: 32 }, Kept { slot: 7, item: "bread".into(), count: 5 }]);
        // Depois pega o pao: a terra continua no slot dela, mesmo com o tumulo menor
        let depois = depois_da_janela(&slots, &[None, Some(("dirt".to_owned(), 32)), None, None]);
        assert_eq!(depois, vec![Kept { slot: 3, item: "dirt".into(), count: 32 }]);
        assert!(depois_da_janela(&slots, &[None, None, None]).is_empty());
    }
}

#[cfg(test)]
mod minevates_area_tests {
    use super::Area;

    #[test]
    fn area_sem_tumulo() {
        let a = Area { nome: "arena".into(), mundo: "minecraft:overworld".into(), x1: 10, z1: -5, x2: -10, z2: 5 };
        assert!(a.contem("minecraft:overworld", 0.5, 0.5));
        assert!(a.contem("minecraft:overworld", 10.9, -5.0), "corners count");
        assert!(a.contem("minecraft:overworld", -10.0, 5.99));
        assert!(!a.contem("minecraft:overworld", 11.0, 0.0));
        assert!(!a.contem("minecraft:overworld", -10.01, 0.0));
        assert!(!a.contem("minecraft:the_nether", 0.0, 0.0));
        let cfg: super::Config = toml::from_str("[[sem-tumulo]]\nnome = \"arena\"\nmundo = \"minecraft:overworld\"\nx1 = 1\nz1 = 2\nx2 = 3\nz2 = 4\n").unwrap();
        assert_eq!(cfg.sem_tumulo.len(), 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept(slot: u8) -> Kept {
        Kept { slot, item: "dirt".into(), count: 1 }
    }

    #[test]
    fn items_go_back_where_they_were() {
        let items = vec![kept(0), kept(HEAD), kept(5), kept(6)];
        // Slot 5 is taken now: that item goes to the first empty one
        let free = |s: u8| s != 5 && s != 1;
        let out = placement(&items, &free);
        assert_eq!(out, vec![(0, 0), (1, HEAD), (3, 6), (2, 2)]);
        // No room at all: nothing moves
        assert!(placement(&items, &|_| false).is_empty());
    }

    #[test]
    fn abrir_pega_o_tumulo_mais_perto_que_pode_abrir() {
        let cfg = Config { public_minutes: 30, ..Config::default() };
        let g = |id: u64, owner: &str, x: f64, made: u64| Grave { id, owner: owner.into(), owner_name: owner.into(), world: "w".into(), x, y: 0.0, z: 0.0, made, items: vec![], sem_guia: false };
        let graves = vec![g(1, "ana", 3.0, 1000), g(2, "bob", 1.0, 1000), g(3, "ana", 1.5, 1000)];
        // Bob's is closer, but not hers yet
        assert_eq!(nearest_openable(&graves, &cfg, "ana", false, "w", (0.0, 0.0, 0.0), 1100, 4.0), Some(3));
        // Too far, other world
        assert_eq!(nearest_openable(&graves, &cfg, "ana", false, "w", (10.0, 0.0, 0.0), 1100, 4.0), None);
        assert_eq!(nearest_openable(&graves, &cfg, "ana", false, "x", (0.0, 0.0, 0.0), 1100, 4.0), None);
        // After the public time, or as admin, the closest one
        assert_eq!(nearest_openable(&graves, &cfg, "ana", false, "w", (0.0, 0.0, 0.0), 1000 + 31 * 60, 4.0), Some(2));
        assert_eq!(nearest_openable(&graves, &cfg, "zed", true, "w", (0.0, 0.0, 0.0), 1100, 4.0), Some(2));
    }

    #[test]
    fn who_may_open_and_when_it_goes() {
        let cfg = Config::default();
        let g = Grave { id: 1, owner: "a".into(), owner_name: "A".into(), world: "w".into(), x: 0.0, y: 0.0, z: 0.0, made: 1000, items: vec![], sem_guia: false };
        assert!(g.may_open(&cfg, "a", false, 1000));
        assert!(!g.may_open(&cfg, "b", false, 1000 + 29 * 60));
        assert!(g.may_open(&cfg, "b", false, 1000 + 30 * 60));
        assert!(g.may_open(&cfg, "b", true, 1000));
        assert!(!g.expired(&cfg, 1000 + 119 * 60));
        assert!(g.expired(&cfg, 1000 + 120 * 60));
        assert_eq!(g.left(&cfg, 1000), Some(7200));
        let never = Config { expire_minutes: 0, public_minutes: 0, ..Config::default() };
        assert!(!g.expired(&never, u64::MAX / 2));
        assert!(!g.may_open(&never, "b", false, u64::MAX / 2));
    }

    #[test]
    fn graves_stay_in_the_world() {
        assert_eq!(grave_y(-80.0, -64), -63.0);
        assert_eq!(grave_y(70.5, -64), 70.5);
        assert_eq!(grave_y(f64::NAN, 0), 1.0);
    }
}
