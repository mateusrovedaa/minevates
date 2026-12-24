//! Clans: groups of players with a tag, ranks, a home and their own chat. No server needed here.
use serde::{Deserialize, Serialize};

pub const NS: &str = "clans";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Config {
    pub language: String,
    pub max_members: u32,
    /// Money a new clan costs (Basics); 0 = free.
    pub create_cost: f64,
    /// Seconds a player stands still before `/clan home` takes them.
    pub home_delay: u32,
    /// How clan chat looks: `{tag}`, `{player}`, `{message}`.
    pub chat_format: String,
    /// MINEVATES PATCH: weekly clan war (docs/guerra-de-clas.md). Entry fee, paid from the clan's bank.
    pub guerra_taxa: f64,
    /// MINEVATES PATCH: fewest clans for a war to happen (no maximum).
    pub guerra_min_clas: usize,
    /// MINEVATES PATCH: most fighters a clan brings.
    pub guerra_max_lutadores: usize,
    /// MINEVATES PATCH: items each fighter of the winning clan gets (`"item count"`, as `/give`).
    pub guerra_premio_itens: Vec<String>,
    /// MINEVATES PATCH: the arena (docs/arena.md); see `arena.rs`.
    pub arena: crate::arena::ArenaCfg,
    /// MINEVATES PATCH: hours a leader waits between two changes of the clan's PvP.
    pub pvp_espera_horas: u32,
    /// MINEVATES PATCH: pilas from the clan's bank to leave PvP on (to free or off); back on is free.
    pub pvp_custo: f64,
    /// MINEVATES PATCH: days a peaceful clan stays peaceful before the leader may undo it.
    pub pacifico_dias: u32,
    /// MINEVATES PATCH (issue #76): minutes a player who left a clan waits to join or create
    /// another; 0 = off.
    pub espera_entrar_min: u32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            language: "th".into(),
            max_members: 20,
            create_cost: 0.0,
            home_delay: 3,
            chat_format: "&8[&b{tag}&8] &f{player}&7: &b{message}".into(),
            guerra_taxa: 200.0,
            guerra_min_clas: 2,
            guerra_max_lutadores: 6,
            guerra_premio_itens: Vec::new(),
            arena: crate::arena::ArenaCfg::default(),
            pvp_espera_horas: 72,
            pvp_custo: 500.0,
            pacifico_dias: 7,
            espera_entrar_min: 0,
        }
    }
}

impl Config {
    pub fn cleaned(mut self) -> Config {
        self.language = if self.language.eq_ignore_ascii_case("en") { "en".into() } else { "th".into() };
        self.max_members = self.max_members.clamp(2, 500);
        self.create_cost = if self.create_cost.is_finite() { self.create_cost.max(0.0) } else { 0.0 };
        self.home_delay = self.home_delay.min(60);
        self.guerra_taxa = if self.guerra_taxa.is_finite() { self.guerra_taxa.max(0.0) } else { 200.0 };
        self.guerra_min_clas = self.guerra_min_clas.clamp(2, 50);
        self.guerra_max_lutadores = self.guerra_max_lutadores.clamp(1, 50);
        self.pvp_custo = if self.pvp_custo.is_finite() { self.pvp_custo.max(0.0) } else { 500.0 };
        self.espera_entrar_min = self.espera_entrar_min.min(7 * 24 * 60);
        if !self.chat_format.contains("{message}") {
            self.chat_format = Config::default().chat_format;
        }
        self
    }

    pub fn thai(&self) -> bool {
        self.language == "th"
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rank {
    Member,
    Officer,
    Leader,
}

impl Rank {
    pub fn label(self, th: bool) -> &'static str {
        match (self, th) {
            (Rank::Leader, true) => "หัวหน้า",
            (Rank::Leader, false) => "lider",
            (Rank::Officer, true) => "รองหัวหน้า",
            (Rank::Officer, false) => "oficial",
            (Rank::Member, true) => "สมาชิก",
            (Rank::Member, false) => "membro",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Member {
    pub key: String,
    pub name: String,
    pub rank: Rank,
    /// When they joined the clan (0 = before this was recorded).
    #[serde(default)]
    pub desde: u64,
}

impl Member {
    /// Only who was already in the clan when entries closed (20h on the day of `abre`) fights.
    pub fn pode_lutar(&self, abre: u64) -> bool {
        let (dia, _) = local(abre);
        self.desde < (dia * 86_400 + FECHA_HORA * 3600 - FUSO) as u64
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Home {
    pub world: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clan {
    pub tag: String,
    pub name: String,
    pub members: Vec<Member>,
    pub home: Option<Home>,
    /// Members may hurt each other.
    pub friendly_fire: bool,
    pub made: u64,
    /// MINEVATES PATCH: colour code of the tag in public chat (`&b`), chosen with /clan color.
    #[serde(default)]
    pub color: Option<String>,
    /// MINEVATES PATCH: the clan's bank (pilas), for the war fee and its prizes.
    #[serde(default)]
    pub caixa: f64,
    /// MINEVATES PATCH: the leader may lock the members' PvP on or off (`/clan pvp`); on by default.
    #[serde(default)]
    pub pvp: PvpModo,
    /// MINEVATES PATCH: when the leader last changed it (seconds; 0 = never).
    #[serde(default)]
    pub pvp_mudou: u64,
    /// MINEVATES PATCH: a peaceful clan (`/clan pacifico`, issue #103): PvP locked off, no clan
    /// war, and its members' land plus a band around it protected from outsiders (claims plugin).
    #[serde(default)]
    pub pacifico: bool,
    /// MINEVATES PATCH: when it became peaceful (seconds).
    #[serde(default)]
    pub pacifico_desde: u64,
}

/// MINEVATES PATCH: why `/clan pacifico` did not change it.
#[derive(Clone, Debug, PartialEq)]
pub enum PacErro {
    Cargo,
    /// Seconds still to wait.
    Espera(u64),
}

/// MINEVATES PATCH: why `/clan pvp` did not change it.
#[derive(Clone, Debug, PartialEq)]
pub enum PvpErro {
    Cargo,
    Igual,
    /// Seconds still to wait.
    Espera(u64),
    /// What the bank has.
    SemCaixa(f64),
    /// MINEVATES PATCH: a peaceful clan keeps PvP off.
    Pacifico,
}

/// MINEVATES PATCH: whose PvP decides for a clan's members.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PvpModo {
    /// Each member picks with `/pvp`.
    Livre,
    #[default]
    Ligado,
    Desligado,
}

impl PvpModo {
    pub fn de(s: &str) -> Option<PvpModo> {
        match s.to_ascii_lowercase().as_str() {
            "livre" | "free" => Some(PvpModo::Livre),
            "ligado" | "on" => Some(PvpModo::Ligado),
            "desligado" | "off" => Some(PvpModo::Desligado),
            _ => None,
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            PvpModo::Livre => "livre (cada um escolhe com /pvp)",
            PvpModo::Ligado => "ligado para todos",
            PvpModo::Desligado => "desligado para todos",
        }
    }
}

/// MINEVATES PATCH: colours a leader may pick for the tag (Portuguese name, English name, code).
/// Black and dark gray are left out: they cannot be read on the chat background.
pub const COLORS: &[(&str, &str, &str)] = &[
    ("azul-escuro", "dark_blue", "&1"),
    ("verde-escuro", "dark_green", "&2"),
    ("ciano-escuro", "dark_aqua", "&3"),
    ("vermelho-escuro", "dark_red", "&4"),
    ("roxo", "purple", "&5"),
    ("dourado", "gold", "&6"),
    ("cinza", "gray", "&7"),
    ("azul", "blue", "&9"),
    ("verde", "green", "&a"),
    ("ciano", "aqua", "&b"),
    ("vermelho", "red", "&c"),
    ("rosa", "pink", "&d"),
    ("amarelo", "yellow", "&e"),
    ("branco", "white", "&f"),
];

/// MINEVATES PATCH: the code of a colour given by name or code (`verde`, `green`, `a`, `&a`).
pub fn color_code(input: &str) -> Option<&'static str> {
    let w = input.trim().to_ascii_lowercase();
    let w = w.trim_start_matches('&');
    COLORS.iter().find(|(pt, en, code)| *pt == w || *en == w || &code[1..] == w).map(|(_, _, code)| *code)
}

/// MINEVATES PATCH: the scoreboard team that shows a player's clan tag (and `[Admin]`) in the tab
/// list and above the head: its name and its prefix as JSON text. `None`: no team.
/// MINEVATES PATCH: a player's team: name, prefix and suffix (JSON text). Everyone gets one: the
/// suffix after the name (nametag and tab list) says who may fight, a red sword for PvP on and a
/// green peace sign for off.
pub fn team_for(clan: Option<(&str, Option<&str>)>, admin: bool, pvp: bool) -> (String, String, String) {
    let (team, prefix) = prefixo(clan, admin).unwrap_or_else(|| ("sem".to_owned(), r#"{"text":""}"#.to_owned()));
    if pvp {
        (format!("{team}_p"), prefix, r#"{"text":" ⚔","color":"red"}"#.to_owned())
    } else {
        (team, prefix, r#"{"text":" ☮","color":"green"}"#.to_owned())
    }
}

fn prefixo(clan: Option<(&str, Option<&str>)>, admin: bool) -> Option<(String, String)> {
    let color = |code: Option<&str>| match COLORS.iter().find(|(_, _, c)| Some(*c) == code).map_or("aqua", |(_, en, _)| *en) {
        "purple" => "dark_purple",
        "pink" => "light_purple",
        en => en,
    };
    let admin_part = r#"{"text":"[Admin] ","color":"dark_red"}"#;
    match (clan, admin) {
        (None, false) => None,
        (None, true) => Some(("admin".into(), format!(r#"[{admin_part}]"#))),
        (Some((tag, code)), adm) => {
            let tag_part = format!(r#"{{"text":"[{tag}] ","color":"{}"}}"#, color(code));
            let low = tag.to_ascii_lowercase();
            Some(if adm { (format!("adm_{low}"), format!("[{admin_part},{tag_part}]")) } else { (format!("cla_{low}"), format!("[{tag_part}]")) })
        }
    }
}

impl Clan {
    pub fn member(&self, key: &str) -> Option<&Member> {
        self.members.iter().find(|m| m.key == key)
    }

    pub fn rank_of(&self, key: &str) -> Option<Rank> {
        self.member(key).map(|m| m.rank)
    }
}

/// A tag: 2 to 6 letters or digits.
pub fn valid_tag(tag: &str) -> bool {
    (2..=6).contains(&tag.chars().count()) && tag.chars().all(|c| c.is_ascii_alphanumeric())
}

/// A clan's name: 1 to 32 characters, no control characters and no `&` colour codes.
pub fn clean_name(name: &str) -> Option<String> {
    let name: String = name.trim().chars().filter(|c| !c.is_control() && *c != '&' && *c != '§').take(32).collect();
    (!name.is_empty()).then_some(name)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    pub clans: Vec<Clan>,
    /// MINEVATES PATCH: players who turned their PvP on with `/pvp` (everyone else: off).
    pub pvp: std::collections::BTreeSet<String>,
    /// MINEVATES PATCH: this week's clan war.
    pub guerra: Guerra,
    /// MINEVATES PATCH: the tag of the clan that won the last war (★ in chat until the next one).
    pub campeao: Option<String>,
    /// MINEVATES PATCH (issue #76): who left a clan lately, by player key (see `Saida`).
    pub saidas: std::collections::BTreeMap<String, Saida>,
}

/// MINEVATES PATCH (issue #76): a player left a clan. Kept in `clans.json` so a restart does
/// not end the wait; the official plugin ignores the field.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saida {
    /// The player's name, for `/clan liberar <name>` while they are offline and in no clan.
    pub nome: String,
    /// When they left (seconds).
    pub quando: u64,
    /// Kicked out: the wait only holds for this clan (tag). `None`: any clan, a new one too.
    pub so_do: Option<String>,
}

// ---- MINEVATES PATCH: weekly clan war ---------------------------------------------------

/// Brasília (UTC-3, no daylight saving time).
pub const FUSO: i64 = -3 * 3600;
/// Friday: entries close at 20h, the fight is at 22h.
pub const FECHA_HORA: i64 = 20;
pub const LUTA_HORA: i64 = 22;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Inscrito {
    pub tag: String,
    /// What it paid (the fee may change during the week).
    pub pago: f64,
    /// Fighters the leader picked (names); empty = the first online.
    pub escala: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Guerra {
    /// Local day number of the Friday these entries are for.
    pub sexta: i64,
    pub inscritos: Vec<Inscrito>,
    /// The result was given (prizes paid) or the war was called off.
    pub encerrada: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Erro {
    Fechada,
    JaInscrito,
    NaoInscrito,
    SemCaixa(f64),
    Cargo,
    Escala(String),
    Resultado,
    /// MINEVATES PATCH: a peaceful clan does not go to war.
    Pacifico,
}

/// Local day number and hour.
pub fn local(now: u64) -> (i64, i64) {
    let t = now as i64 + FUSO;
    (t.div_euclid(86_400), t.rem_euclid(86_400) / 3600)
}

/// The Friday entries are for now, and whether entries are open (they close Friday 20h and
/// open again on Saturday for the next Friday). Day 0 (1970-01-01) was a Thursday.
pub fn sexta_alvo(now: u64) -> (i64, bool) {
    let (dia, hora) = local(now);
    let sexta = dia + (1 - dia).rem_euclid(7);
    (sexta, !(dia == sexta && hora >= FECHA_HORA))
}

/// Date of a local day number, "dd/mm".
pub fn data(dia: i64) -> String {
    // Civil from days (Howard Hinnant)
    let z = dia + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{d:02}/{m:02}")
}

/// Share of the pot for 1st, 2nd... by the number of clans in the war; the rest stays with
/// the server (a money sink).
pub fn divisao(clas: usize) -> &'static [f64] {
    match clas {
        0 | 1 => &[],
        // MINEVATES: the whole pot goes to the clans, nothing stays with the server
        2 => &[1.0],
        3 | 4 => &[0.65, 0.35],
        _ => &[0.55, 0.30, 0.15],
    }
}

impl Book {
    /// Entries of an older Friday are dropped; what was paid for a war that never got a
    /// result goes back to the banks.
    pub fn virar_semana(&mut self, now: u64) -> Vec<(String, f64)> {
        let (sexta, _) = sexta_alvo(now);
        if self.guerra.sexta == sexta {
            return Vec::new();
        }
        let mut devolvido = Vec::new();
        if !self.guerra.encerrada {
            for i in std::mem::take(&mut self.guerra.inscritos) {
                if let Some(cl) = self.clans.iter_mut().find(|c| c.tag == i.tag) {
                    cl.caixa += i.pago;
                    devolvido.push((i.tag, i.pago));
                }
            }
        }
        self.guerra = Guerra { sexta, inscritos: Vec::new(), encerrada: false };
        devolvido
    }

    fn cargo(&self, key: &str, min: Rank) -> Result<String, Erro> {
        let cl = self.of(key).ok_or(Erro::Cargo)?;
        if cl.rank_of(key) < Some(min) {
            return Err(Erro::Cargo);
        }
        Ok(cl.tag.clone())
    }

    /// Leader or officer enters the clan, paying the fee from the bank.
    pub fn inscrever(&mut self, key: &str, cfg: &Config, now: u64) -> Result<String, Erro> {
        self.virar_semana(now);
        let (_, aberta) = sexta_alvo(now);
        let tag = self.cargo(key, Rank::Officer)?;
        if self.clans.iter().any(|c| c.tag == tag && c.pacifico) {
            return Err(Erro::Pacifico);
        }
        if !aberta || self.guerra.encerrada {
            return Err(Erro::Fechada);
        }
        if self.guerra.inscritos.iter().any(|i| i.tag == tag) {
            return Err(Erro::JaInscrito);
        }
        let cl = self.clans.iter_mut().find(|c| c.tag == tag).ok_or(Erro::Cargo)?;
        if cl.caixa + 1e-9 < cfg.guerra_taxa {
            return Err(Erro::SemCaixa(cl.caixa));
        }
        cl.caixa -= cfg.guerra_taxa;
        self.guerra.inscritos.push(Inscrito { tag: tag.clone(), pago: cfg.guerra_taxa, escala: Vec::new() });
        Ok(tag)
    }

    /// Leader or officer takes the entry back before entries close; the fee goes back.
    pub fn sair(&mut self, key: &str, now: u64) -> Result<String, Erro> {
        self.virar_semana(now);
        let tag = self.cargo(key, Rank::Officer)?;
        if !sexta_alvo(now).1 || self.guerra.encerrada {
            return Err(Erro::Fechada);
        }
        let at = self.guerra.inscritos.iter().position(|i| i.tag == tag).ok_or(Erro::NaoInscrito)?;
        let i = self.guerra.inscritos.remove(at);
        if let Some(cl) = self.clans.iter_mut().find(|c| c.tag == tag) {
            cl.caixa += i.pago;
        }
        Ok(tag)
    }

    /// The leader picks the fighters (members' names), up to the limit. Allowed until the fight.
    pub fn escalar(&mut self, key: &str, nomes: &[String], cfg: &Config, now: u64) -> Result<Vec<String>, Erro> {
        self.virar_semana(now);
        let tag = self.cargo(key, Rank::Leader)?;
        let cl = self.by_tag(&tag).ok_or(Erro::Cargo)?;
        let mut escala: Vec<String> = Vec::new();
        for n in nomes {
            let m = cl.members.iter().find(|m| m.name.eq_ignore_ascii_case(n)).ok_or_else(|| Erro::Escala(n.clone()))?;
            if !escala.contains(&m.name) {
                escala.push(m.name.clone());
            }
        }
        if escala.is_empty() || escala.len() > cfg.guerra_max_lutadores {
            return Err(Erro::Escala(format!("de 1 a {}", cfg.guerra_max_lutadores)));
        }
        let i = self.guerra.inscritos.iter_mut().find(|i| i.tag == tag).ok_or(Erro::NaoInscrito)?;
        i.escala = escala.clone();
        Ok(escala)
    }

    /// An admin gives the result (clan tags, 1st first). The pot is split by `divisao` into
    /// the winners' banks. Returns (tag, prize) per place.
    pub fn resultado(&mut self, ordem: &[String], cfg: &Config, now: u64) -> Result<Vec<(String, f64)>, Erro> {
        self.virar_semana(now);
        if self.guerra.encerrada || self.guerra.inscritos.len() < cfg.guerra_min_clas.max(2) {
            return Err(Erro::Resultado);
        }
        let parte = divisao(self.guerra.inscritos.len());
        let pote: f64 = self.guerra.inscritos.iter().map(|i| i.pago).sum();
        let mut tags = Vec::new();
        for t in ordem.iter().take(parte.len()) {
            let i = self.guerra.inscritos.iter().find(|i| i.tag.eq_ignore_ascii_case(t)).ok_or(Erro::Resultado)?;
            if tags.contains(&i.tag) {
                return Err(Erro::Resultado);
            }
            tags.push(i.tag.clone());
        }
        if tags.is_empty() {
            return Err(Erro::Resultado);
        }
        let mut pago = Vec::new();
        for (tag, p) in tags.iter().zip(parte) {
            let v = (pote * p * 100.0).round() / 100.0;
            if let Some(cl) = self.clans.iter_mut().find(|c| &c.tag == tag) {
                cl.caixa += v;
            }
            pago.push((tag.clone(), v));
        }
        self.guerra.encerrada = true;
        self.campeao = tags.first().cloned();
        Ok(pago)
    }

    /// An admin calls the war off: every fee goes back.
    pub fn cancelar(&mut self, now: u64) -> Vec<(String, f64)> {
        self.virar_semana(now);
        let mut out = Vec::new();
        for i in std::mem::take(&mut self.guerra.inscritos) {
            if let Some(cl) = self.clans.iter_mut().find(|c| c.tag == i.tag) {
                cl.caixa += i.pago;
                out.push((i.tag, i.pago));
            }
        }
        self.guerra.encerrada = true;
        out
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    BadTag,
    BadName,
    TagTaken,
    InAClan,
    NotInAClan,
    NotAllowed,
    Full,
    NotMember,
    Leader,
}

impl Book {
    pub fn of(&self, key: &str) -> Option<&Clan> {
        self.clans.iter().find(|c| c.member(key).is_some())
    }

    pub fn of_mut(&mut self, key: &str) -> Option<&mut Clan> {
        self.clans.iter_mut().find(|c| c.member(key).is_some())
    }

    pub fn by_tag(&self, tag: &str) -> Option<&Clan> {
        self.clans.iter().find(|c| c.tag.eq_ignore_ascii_case(tag))
    }

    /// Puts paid money in a clan's bank: the new balance. `None`: the clan is gone (disbanded
    /// while Basics was answering), so the caller gives the money back.
    pub fn depositar_caixa(&mut self, tag: &str, valor: f64) -> Option<f64> {
        let clan = self.clans.iter_mut().find(|c| c.tag == tag)?;
        clan.caixa += valor;
        Some(clan.caixa)
    }

    pub fn create(&mut self, tag: &str, name: &str, leader: &str, leader_name: &str, now: u64) -> Result<(), Problem> {
        if !valid_tag(tag) {
            return Err(Problem::BadTag);
        }
        let Some(name) = clean_name(name) else { return Err(Problem::BadName) };
        if self.by_tag(tag).is_some() {
            return Err(Problem::TagTaken);
        }
        if self.of(leader).is_some() {
            return Err(Problem::InAClan);
        }
        self.clans.push(Clan { tag: tag.to_owned(), name, members: vec![Member { key: leader.to_owned(), name: leader_name.to_owned(), rank: Rank::Leader, desde: now }], home: None, friendly_fire: false, made: now, color: None, caixa: 0.0, pvp: PvpModo::Ligado, pvp_mudou: 0, pacifico: false, pacifico_desde: 0 });
        Ok(())
    }

    pub fn join(&mut self, tag: &str, key: &str, name: &str, max: u32, now: u64) -> Result<(), Problem> {
        if self.of(key).is_some() {
            return Err(Problem::InAClan);
        }
        let clan = self.clans.iter_mut().find(|c| c.tag.eq_ignore_ascii_case(tag)).ok_or(Problem::NotInAClan)?;
        if clan.members.len() >= max as usize {
            return Err(Problem::Full);
        }
        clan.members.push(Member { key: key.to_owned(), name: name.to_owned(), rank: Rank::Member, desde: now });
        Ok(())
    }

    /// A member leaves. A leader hands over first (or disbands).
    pub fn leave(&mut self, key: &str) -> Result<(), Problem> {
        let clan = self.of_mut(key).ok_or(Problem::NotInAClan)?;
        if clan.rank_of(key) == Some(Rank::Leader) {
            return Err(Problem::Leader);
        }
        clan.members.retain(|m| m.key != key);
        Ok(())
    }

    /// `by` takes `who` out: officers take members out, the leader anyone.
    pub fn kick(&mut self, by: &str, who: &str) -> Result<(), Problem> {
        let clan = self.of_mut(by).ok_or(Problem::NotInAClan)?;
        let mine = clan.rank_of(by).ok_or(Problem::NotInAClan)?;
        let theirs = clan.rank_of(who).ok_or(Problem::NotMember)?;
        if mine < Rank::Officer || theirs >= mine {
            return Err(Problem::NotAllowed);
        }
        clan.members.retain(|m| m.key != who);
        Ok(())
    }

    /// The leader sets a member's rank; `Rank::Leader` hands the clan over.
    pub fn set_rank(&mut self, by: &str, who: &str, rank: Rank) -> Result<(), Problem> {
        let clan = self.of_mut(by).ok_or(Problem::NotInAClan)?;
        if clan.rank_of(by) != Some(Rank::Leader) || by == who {
            return Err(Problem::NotAllowed);
        }
        if clan.member(who).is_none() {
            return Err(Problem::NotMember);
        }
        for m in &mut clan.members {
            if m.key == who {
                m.rank = rank;
            } else if m.key == by && rank == Rank::Leader {
                m.rank = Rank::Officer;
            }
        }
        Ok(())
    }

    pub fn disband(&mut self, by: &str) -> Result<Clan, Problem> {
        let at = self.clans.iter().position(|c| c.member(by).is_some()).ok_or(Problem::NotInAClan)?;
        if self.clans[at].rank_of(by) != Some(Rank::Leader) {
            return Err(Problem::NotAllowed);
        }
        Ok(self.clans.remove(at))
    }

    /// MINEVATES PATCH (issue #76): `key` just left a clan (`so_do`: kicked out of that one).
    pub fn marcar_saida(&mut self, key: &str, nome: &str, so_do: Option<&str>, now: u64) {
        self.saidas.insert(key.to_owned(), Saida { nome: nome.to_owned(), quando: now, so_do: so_do.map(str::to_owned) });
    }

    /// MINEVATES PATCH (issue #76): seconds `key` still waits to enter the clan `tag` (`None`:
    /// a clan they create); 0 = may enter now.
    pub fn espera_falta(&self, key: &str, tag: Option<&str>, espera_min: u32, now: u64) -> u64 {
        let Some(s) = self.saidas.get(key) else { return 0 };
        if let Some(so) = &s.so_do
            && !tag.is_some_and(|t| t.eq_ignore_ascii_case(so))
        {
            return 0;
        }
        (s.quando + u64::from(espera_min) * 60).saturating_sub(now)
    }

    /// MINEVATES PATCH (issue #76): the staff ends someone's wait (by key or name); their name.
    pub fn liberar(&mut self, quem: &str) -> Option<String> {
        let key = self.saidas.iter().find(|(k, s)| *k == quem || s.nome.eq_ignore_ascii_case(quem)).map(|(k, _)| k.clone())?;
        self.saidas.remove(&key).map(|s| s.nome)
    }

    /// MINEVATES PATCH (issue #76): forgets waits that are over (all of them when it is off).
    pub fn limpar_saidas(&mut self, espera_min: u32, now: u64) {
        self.saidas.retain(|_, s| s.quando + u64::from(espera_min) * 60 > now);
    }

    /// MINEVATES PATCH: PvP of a player: the clan's lock, else their own `/pvp` (off by default).
    pub fn pvp_de(&self, key: &str) -> bool {
        match self.of(key).map(|c| c.pvp) {
            Some(PvpModo::Ligado) => true,
            Some(PvpModo::Desligado) => false,
            _ => self.pvp.contains(key),
        }
    }

    /// MINEVATES PATCH: the leader changes the clan's PvP. Back to "on" any time, free; leaving "on"
    /// waits `pvp_espera_horas` since the last change and costs `pvp_custo` from the bank. Gives
    /// what was paid.
    pub fn mudar_pvp(&mut self, key: &str, modo: PvpModo, cfg: &Config, now: u64) -> Result<f64, PvpErro> {
        let clan = self.of_mut(key).ok_or(PvpErro::Cargo)?;
        if clan.rank_of(key) != Some(Rank::Leader) {
            return Err(PvpErro::Cargo);
        }
        if clan.pvp == modo {
            return Err(PvpErro::Igual);
        }
        if clan.pacifico {
            return Err(PvpErro::Pacifico);
        }
        let ligar = modo == PvpModo::Ligado;
        let livre_em = clan.pvp_mudou + u64::from(cfg.pvp_espera_horas) * 3600;
        if !ligar && clan.pvp_mudou > 0 && now < livre_em {
            return Err(PvpErro::Espera(livre_em - now));
        }
        let custo = if ligar { 0.0 } else { cfg.pvp_custo };
        if clan.caixa + 1e-9 < custo {
            return Err(PvpErro::SemCaixa(clan.caixa));
        }
        clan.caixa -= custo;
        clan.pvp = modo;
        clan.pvp_mudou = now;
        Ok(custo)
    }

    /// MINEVATES PATCH: `/clan pacifico`, leader only. Turning it on is free and at once: PvP
    /// locked off and out of this week's war (the fee goes back to the bank). Turning it off only
    /// `pacifico_dias` days later; PvP stays off until the leader changes it. Gives whether the
    /// clan is peaceful now and its tag.
    pub fn mudar_pacifico(&mut self, key: &str, cfg: &Config, now: u64) -> Result<(bool, String), PacErro> {
        let clan = self.clans.iter_mut().find(|c| c.member(key).is_some()).ok_or(PacErro::Cargo)?;
        if clan.rank_of(key) != Some(Rank::Leader) {
            return Err(PacErro::Cargo);
        }
        let tag = clan.tag.clone();
        if clan.pacifico {
            let livre = clan.pacifico_desde + u64::from(cfg.pacifico_dias) * 86_400;
            if now < livre {
                return Err(PacErro::Espera(livre - now));
            }
            clan.pacifico = false;
            return Ok((false, tag));
        }
        clan.pacifico = true;
        clan.pacifico_desde = now;
        if clan.pvp != PvpModo::Desligado {
            clan.pvp = PvpModo::Desligado;
            clan.pvp_mudou = now;
        }
        if let Some(at) = self.guerra.inscritos.iter().position(|i| i.tag == tag) {
            let i = self.guerra.inscritos.remove(at);
            if !self.guerra.encerrada
                && let Some(cl) = self.clans.iter_mut().find(|c| c.tag == tag)
            {
                cl.caixa += i.pago;
            }
        }
        Ok((true, tag))
    }

    /// Two players in the same clan that does not allow friendly fire.
    pub fn friends(&self, a: &str, b: &str) -> bool {
        self.of(a).is_some_and(|c| !c.friendly_fire && c.member(b).is_some())
    }
}

/// One line of clan chat.
pub fn chat_line(cfg: &Config, tag: &str, player: &str, message: &str) -> String {
    // What a player writes keeps no colour codes
    let said: String = message.chars().filter(|c| !c.is_control()).take(256).collect::<String>().replace('&', "＆");
    cfg.chat_format.replace("{tag}", tag).replace("{player}", player).replace("{message}", &said)
}

/// MINEVATES PATCH: `/clan c <message>` as `/cc <message>`. Basics owns the chat channels, so mute
/// and log are the same whichever way the line is sent. `None` for any other command.
pub fn como_cc(command: &str) -> Option<String> {
    let (first, rest) = command.trim_start_matches('/').split_once(char::is_whitespace)?;
    let first = first.rsplit(':').next().unwrap_or_default();
    if !["clan", "clans"].iter().any(|n| first.eq_ignore_ascii_case(n)) {
        return None;
    }
    let rest = rest.trim_start();
    let (word, message) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    ["c", "chat"].iter().any(|n| word.eq_ignore_ascii_case(n)).then(|| format!("cc {}", message.trim()).trim_end().to_owned())
}

#[cfg(test)]
mod tests {
    #[test]
    fn deposit_into_a_disbanded_clan_is_not_swallowed() {
        let mut b = super::Book::default();
        b.create("ab", "Ab", "k", "Ana", 1).unwrap();
        assert_eq!(b.depositar_caixa("ab", 10.0), Some(10.0));
        b.disband("k").unwrap();
        assert_eq!(b.depositar_caixa("ab", 10.0), None);
    }

    use super::*;

    #[test]
    fn so_luta_quem_era_do_clan_as_20h() {
        // Friday 18/12/2026 22h in Brasilia = 2026-12-19 01:00 UTC
        let abre = crate::arena::luta_hoje(1_797_642_000).unwrap();
        let m = |desde| Member { key: "k".into(), name: "N".into(), rank: Rank::Member, desde };
        assert!(m(0).pode_lutar(abre));
        assert!(m(abre - 2 * 3600 - 1).pode_lutar(abre)); // 19:59:59
        assert!(!m(abre - 2 * 3600).pode_lutar(abre)); // 20:00
        assert!(!m(abre - 60).pode_lutar(abre));
    }

    #[test]
    fn teams() {
        let (name, _, suffix) = team_for(None, false, false);
        assert_eq!(name, "sem");
        assert!(suffix.contains('☮'));
        assert_eq!(team_for(None, true, false).0, "admin");
        let (name, prefix, _) = team_for(Some(("AB1", Some("&5"))), false, false);
        assert_eq!(name, "cla_ab1");
        assert_eq!(prefix, r#"[{"text":"[AB1] ","color":"dark_purple"}]"#);
        let (name, prefix, _) = team_for(Some(("AB1", None)), true, false);
        assert_eq!(name, "adm_ab1");
        assert!(prefix.starts_with(r#"[{"text":"[Admin] ""#) && prefix.contains(r#""color":"aqua""#));
        // PvP on: its own team, with the sword after the name
        let (name, _, suffix) = team_for(Some(("AB1", None)), false, true);
        assert_eq!(name, "cla_ab1_p");
        assert!(suffix.contains('⚔'));
        assert_eq!(team_for(None, false, true).0, "sem_p");
    }

    #[test]
    fn pvp_do_jogador_e_trava_do_clan() {
        let mut b = Book::default();
        assert!(!b.pvp_de("a"), "comeca desligado");
        b.pvp.insert("a".into());
        assert!(b.pvp_de("a"));
        b.create("RED", "Red", "a", "A", 0).unwrap();
        b.join("RED", "b", "B", 10, 0).unwrap();
        assert!(b.pvp_de("a") && b.pvp_de("b"), "clan novo: ligado para todos");
        b.clans[0].pvp = PvpModo::Livre;
        assert!(b.pvp_de("a") && !b.pvp_de("b"), "livre: cada um o seu");
        b.clans[0].pvp = PvpModo::Ligado;
        assert!(b.pvp_de("a") && b.pvp_de("b"));
        b.clans[0].pvp = PvpModo::Desligado;
        assert!(!b.pvp_de("a") && !b.pvp_de("b"));
        // Fora do clan, volta a valer o /pvp dele
        b.leave("b").unwrap();
        assert!(!b.pvp_de("b"));
        assert_eq!(PvpModo::de("ON"), Some(PvpModo::Ligado));
        // Arquivo antigo, sem os campos novos
        let velho: Clan = serde_json::from_str(r#"{"tag":"X","name":"X","members":[],"home":null,"friendly_fire":false,"made":0}"#).unwrap();
        assert_eq!(velho.pvp, PvpModo::Ligado, "clan antigo fica ligado");
    }

    #[test]
    fn lider_muda_pvp_com_espera_e_custo() {
        let cfg = Config::default();
        let mut b = Book::default();
        b.create("RED", "Red", "a", "A", 0).unwrap();
        b.join("RED", "b", "B", 10, 0).unwrap();
        let dia = 86_400;
        assert_eq!(b.mudar_pvp("b", PvpModo::Desligado, &cfg, dia), Err(PvpErro::Cargo));
        assert_eq!(b.mudar_pvp("a", PvpModo::Ligado, &cfg, dia), Err(PvpErro::Igual));
        assert_eq!(b.mudar_pvp("a", PvpModo::Desligado, &cfg, dia), Err(PvpErro::SemCaixa(0.0)));
        b.clans[0].caixa = 600.0;
        assert_eq!(b.mudar_pvp("a", PvpModo::Desligado, &cfg, dia), Ok(500.0));
        assert_eq!(b.clans[0].caixa, 100.0);
        // Voltar para ligado: na hora e de graca
        assert_eq!(b.mudar_pvp("a", PvpModo::Ligado, &cfg, dia + 3600), Ok(0.0));
        assert_eq!(b.clans[0].caixa, 100.0);
        // Desligar de novo: so 72h depois da ultima mudanca
        b.clans[0].caixa = 500.0;
        assert_eq!(b.mudar_pvp("a", PvpModo::Livre, &cfg, dia + 7200), Err(PvpErro::Espera(71 * 3600)));
        assert_eq!(b.mudar_pvp("a", PvpModo::Livre, &cfg, dia + 3600 + 3 * dia), Ok(500.0));
    }

    #[test]
    fn clan_pacifico() {
        let cfg = Config::default();
        let mut b = Book::default();
        b.create("RED", "Red", "a", "A", 0).unwrap();
        b.join("RED", "b", "B", 10, 0).unwrap();
        let dia = 86_400;
        assert_eq!(b.mudar_pacifico("b", &cfg, dia), Err(PacErro::Cargo));
        // inscrito na guerra: sai e a taxa volta ao caixa
        b.guerra.inscritos.push(Inscrito { tag: "RED".into(), pago: 200.0, escala: Vec::new() });
        assert_eq!(b.mudar_pacifico("a", &cfg, dia), Ok((true, "RED".into())));
        assert!(b.clans[0].pacifico);
        assert_eq!(b.clans[0].pvp, PvpModo::Desligado);
        assert!(!b.pvp_de("b"));
        assert!(b.guerra.inscritos.is_empty());
        assert_eq!(b.clans[0].caixa, 200.0);
        // PvP travado e sem guerra enquanto pacifico
        assert_eq!(b.mudar_pvp("a", PvpModo::Ligado, &cfg, dia + 10), Err(PvpErro::Pacifico));
        assert_eq!(b.inscrever("a", &cfg, dia + 10), Err(Erro::Pacifico));
        // desligar so depois de 7 dias
        assert_eq!(b.mudar_pacifico("a", &cfg, dia + 6 * dia), Err(PacErro::Espera(dia)));
        assert_eq!(b.mudar_pacifico("a", &cfg, dia + 7 * dia), Ok((false, "RED".into())));
        assert!(!b.clans[0].pacifico);
        assert_eq!(b.clans[0].pvp, PvpModo::Desligado, "o PvP fica como estava");
        assert_eq!(b.mudar_pvp("a", PvpModo::Ligado, &cfg, dia + 7 * dia), Ok(0.0));
    }

    #[test]
    fn tags_and_names() {
        assert!(valid_tag("AB1"));
        assert!(!valid_tag("A"));
        assert!(!valid_tag("TOOLONG"));
        assert!(!valid_tag("a-b"));
        assert_eq!(clean_name(" &cRed  Team "), Some("cRed  Team".into()));
        assert_eq!(clean_name("  "), None);
    }

    #[test]
    fn a_clan_from_start_to_end() {
        let mut b = Book::default();
        assert_eq!(b.create("RED", "Red", "a", "A", 0), Ok(()));
        assert_eq!(b.create("red", "Again", "b", "B", 0), Err(Problem::TagTaken));
        assert_eq!(b.create("BLU", "Blue", "a", "A", 0), Err(Problem::InAClan));
        assert_eq!(b.join("red", "b", "B", 3, 0), Ok(()));
        assert_eq!(b.join("red", "c", "C", 3, 0), Ok(()));
        assert_eq!(b.join("red", "d", "D", 3, 0), Err(Problem::Full));
        assert!(b.friends("a", "b"));
        // A member cannot kick; the leader makes b an officer, who can kick c but not a
        assert_eq!(b.kick("c", "b"), Err(Problem::NotAllowed));
        assert_eq!(b.set_rank("a", "b", Rank::Officer), Ok(()));
        assert_eq!(b.kick("b", "a"), Err(Problem::NotAllowed));
        assert_eq!(b.kick("b", "c"), Ok(()));
        assert_eq!(b.leave("a"), Err(Problem::Leader));
        // Handing over: a becomes an officer
        assert_eq!(b.set_rank("a", "b", Rank::Leader), Ok(()));
        assert_eq!(b.of("a").unwrap().rank_of("a"), Some(Rank::Officer));
        assert_eq!(b.leave("a"), Ok(()));
        assert_eq!(b.disband("b").map(|c| c.tag), Ok("RED".into()));
        assert!(b.clans.is_empty());
    }

    #[test]
    fn espera_para_entrar_depois_de_sair() {
        let mut b = Book::default();
        let h = 60;
        b.create("RED", "Red", "a", "A", 0).unwrap();
        b.create("BLU", "Blue", "z", "Z", 0).unwrap();
        b.join("red", "b", "B", 9, 0).unwrap();
        // Saiu: espera para qualquer clan, inclusive para criar um
        b.leave("b").unwrap();
        b.marcar_saida("b", "Bia", None, 1000);
        assert_eq!(b.espera_falta("b", Some("RED"), h, 1000), 3600);
        assert_eq!(b.espera_falta("b", Some("BLU"), h, 1000 + 1080), 2520);
        assert_eq!(b.espera_falta("b", None, h, 1000 + 3599), 1);
        assert_eq!(b.espera_falta("b", Some("BLU"), h, 1000 + 3600), 0);
        // Desligado (0): ninguem espera
        assert_eq!(b.espera_falta("b", Some("RED"), 0, 1000), 0);
        // Quem nunca saiu nao espera
        assert_eq!(b.espera_falta("c", Some("RED"), h, 1000), 0);
        // Expulso: so espera para voltar ao mesmo clan
        b.join("red", "c", "C", 9, 0).unwrap();
        b.kick("a", "c").unwrap();
        b.marcar_saida("c", "Caio", Some("RED"), 1000);
        assert_eq!(b.espera_falta("c", Some("red"), h, 1000), 3600);
        assert_eq!(b.espera_falta("c", Some("BLU"), h, 1000), 0);
        assert_eq!(b.espera_falta("c", None, h, 1000), 0);
        // A staff libera pelo nome
        assert_eq!(b.liberar("bia"), Some("Bia".into()));
        assert_eq!(b.espera_falta("b", Some("RED"), h, 1000), 0);
        assert_eq!(b.liberar("bia"), None);
        // A limpeza esquece quem ja pode entrar
        b.limpar_saidas(h, 1000 + 3599);
        assert!(b.saidas.contains_key("c"));
        b.limpar_saidas(h, 1000 + 3600);
        assert!(b.saidas.is_empty());
    }

    #[test]
    fn saidas_vem_vazias_de_um_clans_json_antigo() {
        let b: Book = serde_json::from_str(r#"{"clans":[]}"#).unwrap();
        assert!(b.saidas.is_empty());
        let cfg: Config = toml::from_str("max-members = 5").unwrap();
        assert_eq!(cfg.espera_entrar_min, 0);
    }

    #[test]
    fn clan_c_vira_cc() {
        assert_eq!(como_cc("clan c oi  gente").as_deref(), Some("cc oi  gente"));
        assert_eq!(como_cc("/Clans CHAT oi").as_deref(), Some("cc oi"));
        assert_eq!(como_cc("clans:clan c").as_deref(), Some("cc"));
        for outro in ["clan", "clan create c", "clan color c", "cc oi", "msg clan c"] {
            assert_eq!(como_cc(outro), None, "{outro}");
        }
    }

    #[test]
    fn chat_keeps_what_players_write_plain() {
        let cfg = Config::default();
        assert_eq!(chat_line(&cfg, "RED", "Al", "hi &4there"), "&8[&bRED&8] &fAl&7: &bhi ＆4there");
    }
}

#[cfg(test)]
mod minevates_color_tests {
    use super::color_code;

    #[test]
    fn names_and_codes() {
        assert_eq!(color_code("verde"), Some("&a"));
        assert_eq!(color_code("Green"), Some("&a"));
        assert_eq!(color_code("&c"), Some("&c"));
        assert_eq!(color_code("d"), Some("&d"));
        assert_eq!(color_code("preto"), None);
        assert_eq!(color_code("&0"), None);
        assert_eq!(color_code("&k"), None);
    }
}

#[cfg(test)]
mod minevates_guerra_tests {
    use super::*;

    /// 2026-12-11 (a Friday) 12:00 local.
    const SEXTA_12H: u64 = 1_796_990_400 + 3 * 3600;

    fn livro() -> Book {
        let mut b = Book::default();
        for (tag, k) in [("AAA", "a"), ("BBB", "b"), ("CCC", "c"), ("DDD", "d")] {
            b.create(tag, tag, k, k, 0).unwrap();
            b.clans.last_mut().unwrap().caixa = 500.0;
        }
        b
    }

    #[test]
    fn sexta_e_prazo() {
        let (sexta, aberta) = sexta_alvo(SEXTA_12H);
        assert_eq!(data(sexta), "11/12");
        assert!(aberta);
        // Friday 20h: closed, still this Friday's war
        assert_eq!(sexta_alvo(SEXTA_12H + 8 * 3600), (sexta, false));
        // Saturday: next Friday, open
        assert_eq!(sexta_alvo(SEXTA_12H + 13 * 3600), (sexta + 7, true));
        // Monday before: this Friday
        assert_eq!(sexta_alvo(SEXTA_12H - 4 * 86_400).0, sexta);
    }

    #[test]
    fn inscricao_taxa_e_limite() {
        let cfg = Config::default();
        let mut b = livro();
        assert_eq!(b.inscrever("a", &cfg, SEXTA_12H), Ok("AAA".into()));
        assert_eq!(b.by_tag("AAA").unwrap().caixa, 300.0);
        assert_eq!(b.inscrever("a", &cfg, SEXTA_12H), Err(Erro::JaInscrito));
        b.inscrever("b", &cfg, SEXTA_12H).unwrap();
        b.inscrever("c", &cfg, SEXTA_12H).unwrap();
        // No maximum
        b.inscrever("d", &cfg, SEXTA_12H).unwrap();
        assert_eq!(b.sair("d", SEXTA_12H), Ok("DDD".into()));
        // A plain member cannot; no money in the bank
        b.join("DDD", "m", "M", 20, 0).unwrap();
        assert_eq!(b.sair("m", SEXTA_12H), Err(Erro::Cargo));
        assert_eq!(b.sair("c", SEXTA_12H), Ok("CCC".into()));
        assert_eq!(b.by_tag("CCC").unwrap().caixa, 500.0);
        b.clans[3].caixa = 10.0;
        assert_eq!(b.inscrever("d", &cfg, SEXTA_12H), Err(Erro::SemCaixa(10.0)));
        // Closed after Friday 20h
        assert_eq!(b.sair("b", SEXTA_12H + 8 * 3600), Err(Erro::Fechada));
    }

    #[test]
    fn escala_so_do_lider_e_do_clan() {
        let cfg = Config { guerra_max_lutadores: 2, ..Config::default() };
        let mut b = livro();
        b.join("AAA", "x", "Xis", 20, 0).unwrap();
        b.inscrever("a", &cfg, SEXTA_12H).unwrap();
        assert_eq!(b.escalar("a", &["xis".into(), "a".into()], &cfg, SEXTA_12H), Ok(vec!["Xis".into(), "a".into()]));
        assert_eq!(b.escalar("a", &["b".into()], &cfg, SEXTA_12H), Err(Erro::Escala("b".into())));
        assert!(matches!(b.escalar("a", &["a".into(), "xis".into(), "a".into(), "Xis".into()], &cfg, SEXTA_12H), Ok(v) if v.len() == 2));
        b.set_rank("a", "x", Rank::Officer).unwrap();
        assert_eq!(b.escalar("x", &["a".into()], &cfg, SEXTA_12H), Err(Erro::Cargo));
    }

    #[test]
    fn resultado_divide_o_pote() {
        let cfg = Config::default();
        let mut b = livro();
        for k in ["a", "b", "c"] {
            b.inscrever(k, &cfg, SEXTA_12H).unwrap();
        }
        assert_eq!(b.resultado(&["XXX".into()], &cfg, SEXTA_12H), Err(Erro::Resultado));
        // 3 clans: 65% and 35% of 600, the whole pot
        assert_eq!(b.resultado(&["bbb".into(), "AAA".into()], &cfg, SEXTA_12H), Ok(vec![("BBB".into(), 390.0), ("AAA".into(), 210.0)]));
        assert_eq!(b.campeao.as_deref(), Some("BBB"), "the winner is the champion");
        assert_eq!(b.by_tag("BBB").unwrap().caixa, 690.0);
        assert_eq!(b.resultado(&["AAA".into()], &cfg, SEXTA_12H), Err(Erro::Resultado), "only once");
        // Next week starts clean, nothing given back for a war with a result
        assert!(b.virar_semana(SEXTA_12H + 86_400).is_empty());
        assert!(b.guerra.inscritos.is_empty());
    }

    #[test]
    fn semana_sem_resultado_devolve() {
        let cfg = Config { guerra_min_clas: 3, ..Config::default() };
        let mut b = livro();
        b.inscrever("a", &cfg, SEXTA_12H).unwrap();
        b.inscrever("b", &cfg, SEXTA_12H).unwrap();
        // Below the minimum of 3: no result possible, fees go back on Saturday
        assert_eq!(b.resultado(&["AAA".into()], &cfg, SEXTA_12H), Err(Erro::Resultado));
        assert_eq!(b.virar_semana(SEXTA_12H + 86_400), vec![("AAA".into(), 200.0), ("BBB".into(), 200.0)]);
        assert_eq!(b.by_tag("AAA").unwrap().caixa, 500.0);
        b.inscrever("a", &cfg, SEXTA_12H + 86_400).unwrap();
        assert_eq!(b.cancelar(SEXTA_12H + 86_400), vec![("AAA".into(), 200.0)]);
        assert_eq!(divisao(2), &[1.0]);
        for n in 2..9 {
            assert!((divisao(n).iter().sum::<f64>() - 1.0).abs() < 1e-9, "{n} clans: the whole pot is shared");
        }
    }
}
