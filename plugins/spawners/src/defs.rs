//! Configuração: mobs à venda, classes, preços e ritmo.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

/// Durações à venda, na ordem de `Class::prices`.
pub const MINUTES: [u32; 4] = [15, 30, 45, 60];

/// Nunca vendidos, mesmo que a config peça.
const BANNED: [&str; 4] = ["wither", "ender_dragon", "warden", "elder_guardian"];

/// O bloco guarda o atraso em ticks num `short`: 32767 ticks são 1638 s.
const MAX_SECONDS: u32 = 1600;

/// Nascem até `count` mobs a cada `min_seconds` a `max_seconds`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Pace {
    pub min_seconds: u32,
    pub max_seconds: u32,
    pub count: u32,
}

/// Para um spawner ativo cujo mob saiu da config: lento, porque quem tira um mob quer menos dele.
const SLOW: Pace = Pace { min_seconds: 120, max_seconds: 240, count: 1 };

impl Pace {
    fn valid(self) -> bool {
        self.min_seconds >= 1 && self.min_seconds <= self.max_seconds && self.max_seconds <= MAX_SECONDS && (1..=16).contains(&self.count)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Class {
    pub name: String,
    pub color: String,
    /// Abates do mob que liberam a compra.
    pub kills: u32,
    pub prices: [f64; 4],
    pub pace: Pace,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Mob {
    /// Sem `minecraft:`.
    pub id: String,
    pub name: String,
    pub class: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pace: Option<Pace>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Config {
    pub enabled: bool,
    pub max_per_player: u32,
    pub max_per_clan: u32,
    /// Só para testes com bots; no servidor, 60.
    pub seconds_per_minute: u32,
    pub classes: BTreeMap<String, Class>,
    pub mobs: Vec<Mob>,
}

impl Default for Config {
    fn default() -> Self {
        let class = |name: &str, color: &str, kills, prices, (min_seconds, max_seconds, count)| Class { name: name.into(), color: color.into(), kills, prices, pace: Pace { min_seconds, max_seconds, count } };
        let classes = BTreeMap::from([
            ("comum".to_owned(), class("Comum", "&f", 50, [500.0, 950.0, 1350.0, 1700.0], (10, 40, 4))),
            ("raro".to_owned(), class("Raro", "&9", 40, [1000.0, 1900.0, 2700.0, 3400.0], (15, 45, 3))),
            ("epico".to_owned(), class("Épico", "&5", 30, [1750.0, 3325.0, 4725.0, 5950.0], (15, 45, 2))),
            ("mitico".to_owned(), class("Mítico", "&d", 20, [2500.0, 4750.0, 6750.0, 8500.0], (20, 40, 1))),
            ("lendario".to_owned(), class("Lendário", "&6", 10, [4000.0, 7600.0, 10800.0, 13600.0], (30, 60, 1))),
        ]);
        let mobs = [
            ("zombie", "Zumbi", "comum"),
            ("skeleton", "Esqueleto", "comum"),
            ("spider", "Aranha", "comum"),
            ("cow", "Vaca", "comum"),
            ("pig", "Porco", "comum"),
            ("chicken", "Galinha", "comum"),
            ("enderman", "Enderman", "raro"),
            ("guardian", "Guardião", "raro"),
            ("magma_cube", "Cubo de magma", "raro"),
            ("phantom", "Phantom", "raro"),
            ("creeper", "Creeper", "epico"),
            ("blaze", "Blaze", "epico"),
            ("ghast", "Ghast", "epico"),
            ("witch", "Bruxa", "epico"),
            ("slime", "Slime", "epico"),
            ("iron_golem", "Golem de ferro", "mitico"),
            ("breeze", "Breeze", "mitico"),
            ("drowned", "Afogado", "mitico"),
            ("shulker", "Shulker", "lendario"),
            ("evoker", "Invocador", "lendario"),
            ("wither_skeleton", "Esqueleto Wither", "lendario"),
        ]
        .map(|(id, name, class)| Mob {
            id: id.into(),
            name: name.into(),
            class: class.into(),
            // Sempre dropa um totem
            pace: (id == "evoker").then_some(Pace { min_seconds: 120, max_seconds: 240, count: 1 }),
        });
        Config { enabled: true, max_per_player: 1, max_per_clan: 3, seconds_per_minute: 60, classes, mobs: mobs.into() }
    }
}

/// Lê uma chave para `into`. Com o tipo errado, avisa e não mexe.
fn read_key<T: DeserializeOwned>(table: &toml::Table, key: &str, into: &mut T, notes: &mut Vec<String>) -> bool {
    match table.get(key).map(|v| v.clone().try_into::<T>()) {
        Some(Ok(v)) => *into = v,
        Some(Err(_)) => {
            notes.push(format!("{key}: valor inválido, ignorado"));
            return false;
        }
        None => {}
    }
    true
}

impl Config {
    /// Lê o arquivo entrada por entrada: um erro em uma classe ou mob não derruba o resto. `Err` só
    /// quando o texto nem é TOML.
    pub fn read(text: &str) -> Result<(Config, Vec<String>), String> {
        let table: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
        let (mut cfg, mut notes) = (Config::default(), Vec::new());
        if !read_key(&table, "enabled", &mut cfg.enabled, &mut notes) {
            cfg.enabled = false;
        }
        read_key(&table, "max-per-player", &mut cfg.max_per_player, &mut notes);
        read_key(&table, "max-per-clan", &mut cfg.max_per_clan, &mut notes);
        read_key(&table, "seconds-per-minute", &mut cfg.seconds_per_minute, &mut notes);
        let mut classes = BTreeMap::<String, toml::Value>::new();
        if table.contains_key("classes") && read_key(&table, "classes", &mut classes, &mut notes) {
            cfg.classes.clear();
            for (id, v) in classes {
                match v.try_into() {
                    Ok(class) => drop(cfg.classes.insert(id, class)),
                    Err(e) => notes.push(format!("classe {id} ignorada: {}", e.to_string().trim())),
                }
            }
        }
        let mut mobs = Vec::<toml::Value>::new();
        if table.contains_key("mobs") && read_key(&table, "mobs", &mut mobs, &mut notes) {
            cfg.mobs.clear();
            for v in mobs {
                let id = v.get("id").and_then(toml::Value::as_str).unwrap_or("sem id").to_owned();
                match v.try_into() {
                    Ok(mob) => cfg.mobs.push(mob),
                    Err(e) => notes.push(format!("mob {id} ignorado: {}", e.to_string().trim())),
                }
            }
        }
        Ok((cfg, notes))
    }

    /// A config só com o que dá para usar, e um aviso para cada coisa deixada de fora.
    pub fn checked(mut self, known: &dyn Fn(&str) -> bool) -> (Config, Vec<String>) {
        let mut notes = Vec::new();
        if self.seconds_per_minute == 0 {
            notes.push("seconds-per-minute não pode ser 0: usando 60".to_owned());
            self.seconds_per_minute = 60;
        }
        self.classes.retain(|id, c| {
            let why = if !c.prices.iter().all(|p| p.is_finite() && *p >= 0.0) {
                "preço inválido"
            } else if !c.pace.valid() {
                "ritmo inválido"
            } else {
                return true;
            };
            notes.push(format!("classe {id} ignorada: {why}"));
            false
        });
        let mut seen = BTreeSet::new();
        let classes = &self.classes;
        self.mobs.retain(|m| {
            let why = if BANNED.contains(&m.id.as_str()) {
                "chefes não são vendidos"
            } else if !known(&m.id) {
                "mob desconhecido"
            } else if !classes.contains_key(&m.class) {
                "classe inexistente ou ignorada"
            } else if m.pace.is_some_and(|p| !p.valid()) {
                "ritmo inválido"
            } else if !seen.insert(m.id.clone()) {
                "repetido"
            } else {
                return true;
            };
            notes.push(format!("mob {} ignorado: {why}", m.id));
            false
        });
        (self, notes)
    }

    pub fn mob(&self, id: &str) -> Option<(&Mob, &Class)> {
        let mob = self.mobs.iter().find(|m| m.id == id)?;
        Some((mob, self.classes.get(&mob.class)?))
    }

    /// (slot da janela, índice em `mobs`): cada classe começa uma linha, na ordem em que aparece.
    /// A última linha (slots 45 a 53) fica livre para os botões.
    pub fn layout(&self) -> Vec<(u32, usize)> {
        let mut order: Vec<&str> = Vec::new();
        for m in &self.mobs {
            if !order.contains(&m.class.as_str()) {
                order.push(&m.class);
            }
        }
        let mut out = Vec::new();
        let mut slot = 0u32;
        for class in order {
            slot = slot.div_ceil(9) * 9;
            for (i, _) in self.mobs.iter().enumerate().filter(|(_, m)| m.class == class) {
                if slot >= 45 {
                    return out;
                }
                out.push((slot, i));
                slot += 1;
            }
        }
        out
    }

    pub fn price(&self, id: &str, minutes: u32) -> Option<f64> {
        let at = MINUTES.iter().position(|m| *m == minutes)?;
        self.mob(id).map(|(_, class)| class.prices[at])
    }

    /// O ritmo de um spawner já ligado, mesmo que o mob tenha saído da config.
    pub fn active_pace(&self, id: &str) -> Pace {
        self.pace(id).unwrap_or(SLOW)
    }

    pub fn pace(&self, id: &str) -> Option<Pace> {
        self.mob(id).map(|(mob, class)| mob.pace.unwrap_or(class.pace))
    }
}

/// O que o mob precisa para nascer, pelas regras do jogo, que também valem para spawners.
pub fn needs(mob: &str) -> Option<&'static str> {
    Some(match mob {
        "cow" | "pig" | "chicken" => "Só nasce em cima de grama e com luz",
        "guardian" => "Só nasce dentro da água",
        "zombie" | "skeleton" | "spider" | "enderman" | "creeper" | "witch" | "drowned" | "evoker" | "wither_skeleton" => "Só nasce no escuro",
        _ => return None,
    })
}

/// Comando do console que dá o mob e o ritmo a um bloco de spawner já colocado.
pub fn merge_command(dim: &str, pos: (i32, i32, i32), mob: &str, pace: Pace) -> String {
    let (x, y, z) = pos;
    let (min, max) = (pace.min_seconds * 20, pace.max_seconds * 20);
    format!(
        "execute in {dim} run data merge block {x} {y} {z} {{SpawnData:{{entity:{{id:\"minecraft:{mob}\"}}}},Delay:{min}s,MinSpawnDelay:{min}s,MaxSpawnDelay:{max}s,SpawnCount:{}s}}",
        pace.count
    )
}

/// O bloco tem exatamente o mob e o ritmo que o `merge_command` manda? `nbt` é o do bloco, em binário. O
/// tamanho antes de cada texto impede confundir `zombie` com `zombie_villager`.
pub fn configured(nbt: &[u8], mob: &str, pace: Pace) -> bool {
    let text = |t: &str| [&(t.len() as u16).to_be_bytes()[..], t.as_bytes()].concat();
    let has = |part: &[u8]| nbt.windows(part.len()).any(|w| w == part);
    let short = |name: &str, value: u32| i16::try_from(value).is_ok_and(|v| has(&[&[2][..], &text(name), &v.to_be_bytes()].concat()));
    // SpawnData: { entity: { id: "minecraft:<mob>" } }
    has(&[&[10][..], &text("SpawnData"), &[10], &text("entity"), &[8], &text("id"), &text(&format!("minecraft:{mob}"))].concat())
        && short("MinSpawnDelay", pace.min_seconds * 20)
        && short("MaxSpawnDelay", pace.max_seconds * 20)
        && short("SpawnCount", pace.count)
}

/// Botões da última linha do menu, que a lista de mobs nunca ocupa: com um mob no mesmo lugar, um clique
/// repetido nele compraria sem querer. `TIMES` segue a ordem de `MINUTES`.
pub const TIMES: [u32; 4] = [46, 47, 51, 52];
pub const BACK: u32 = 49;
pub const AGAIN: u32 = 53;

/// O que identifica um clan. O nome pode se repetir; a tag não, mas a do campeão vem com uma estrela.
pub fn clan_id(tag: &str) -> &str {
    tag.split('&').next().unwrap_or(tag)
}
