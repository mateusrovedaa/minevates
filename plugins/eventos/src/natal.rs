//! Temporada de Natal e Ano Novo: datas, pinheiros, presentes, neve no spawn e fogos da virada.
//! Esta parte nao conhece o servidor (testavel com `cargo test -p eventos`); `plugin.rs` coloca
//! os blocos, da os presentes e manda os comandos.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::Pedido;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "kebab-case")]
pub struct NatalCfg {
    /// Desligada por padrao: o config.toml do servidor liga.
    pub ligado: bool,
    /// Primeiro e ultimo dia ("MM-DD", inclusive; pode virar o ano). Fora disso tudo sai do spawn.
    pub inicio: String,
    pub fim: String,
    /// Tempo aberto durante a temporada (verao).
    pub sol: bool,
    /// Pinheiros: o bloco de baixo do tronco (o chao fica embaixo dele).
    pub arvores: Vec<[i32; 3]>,
    /// Presentes: cada jogador abre cada um uma vez.
    pub presentes: Vec<[i32; 3]>,
    /// Neve caindo num cantinho: X, Y do chao, Z e o raio.
    pub neve: Vec<[i32; 4]>,
    /// Bonecos de neve parados, com nome.
    pub golems: Vec<[i32; 3]>,
    pub golem_nome: String,
    /// Centro do show de fogos (o chao); os fogos estouram uns 20 a 30 blocos acima.
    pub fogos: [i32; 3],
    /// Um destes sai em cada presente; `nome` vira o nome do item.
    pub presente_itens: Vec<Pedido>,
}

impl Default for NatalCfg {
    fn default() -> Self {
        let itens = [
            ("cake", 1, "Panetone"),
            ("cooked_chicken", 2, "Peru da ceia"),
            ("bread", 4, "Rabanada"),
            ("cookie", 8, "Biscoitos de Natal"),
            ("melon_slice", 8, "Melancia geladinha"),
            ("sweet_berries", 12, "Uvas da virada"),
            ("pumpkin_pie", 2, "Torta da vo"),
            ("firework_rocket", 3, "Fogos do Reveillon"),
        ];
        NatalCfg {
            ligado: false,
            inicio: "12-23".into(),
            fim: "01-01".into(),
            sol: true,
            arvores: vec![],
            presentes: vec![],
            neve: vec![],
            golems: vec![],
            golem_nome: "Turista do Polo Norte".into(),
            fogos: [0, 64, 0],
            presente_itens: itens.iter().map(|(i, q, n)| Pedido { item: (*i).into(), quantidade: *q, nome: (*n).into() }).collect(),
        }
    }
}

/// Dia local (desde 1970) -> (mes, dia). Algoritmo de Howard Hinnant (civil_from_days).
pub fn mes_dia(dia: i64) -> (u32, u32) {
    let z = dia + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (m, d)
}

fn md(s: &str) -> Option<(u32, u32)> {
    let (m, d) = s.trim().split_once('-')?;
    let (m, d) = (m.parse().ok()?, d.parse().ok()?);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then_some((m, d))
}

impl NatalCfg {
    /// Hoje (dia local) esta dentro da temporada?
    pub fn na_temporada(&self, dia: i64) -> bool {
        let (Some(a), Some(b)) = (md(&self.inicio), md(&self.fim)) else { return false };
        let h = mes_dia(dia);
        self.ligado && if a <= b { a <= h && h <= b } else { h >= a || h <= b }
    }
}

/// O que acontece neste segundo do relogio local.
#[derive(Debug, PartialEq)]
pub enum Virada {
    /// 31/12, ultimos 10 s: o numero na tela.
    Contagem(u64),
    /// Primeiro minuto de 25/12 ou de 1/1: fogos (o texto sai uma vez, pela chave).
    Fogos { chave: String, texto: &'static str },
}

pub fn virada(agora: u64, fuso_horas: f64) -> Option<Virada> {
    let local = agora as i64 + (fuso_horas * 3600.0) as i64;
    let dia = local.div_euclid(86_400);
    let seg = local.rem_euclid(86_400) as u64;
    match mes_dia(dia) {
        (12, 31) if seg >= 86_390 => Some(Virada::Contagem(86_400 - seg)),
        (12, 25) if seg < 60 => Some(Virada::Fogos { chave: format!("natal-{dia}"), texto: "&c&lFeliz Natal! &7Boa ceia para todos!" }),
        (1, 1) if seg < 60 => Some(Virada::Fogos { chave: format!("ano-{dia}"), texto: "&6&lFeliz Ano Novo! &7Que venha mais um ano de Minevates!" }),
        _ => None,
    }
}

pub const FOLHA: &str = "minecraft:spruce_leaves[persistent=true]";
const ENFEITES: [&str; 5] = ["minecraft:red_wool", "minecraft:yellow_wool", "minecraft:glowstone", "minecraft:light_blue_wool", "minecraft:lime_wool"];

/// Blocos de um pinheiro enfeitado com o tronco comecando em `base`: tronco de 7, saias de
/// folhas alternando, enfeites na borda e uma estrela no topo.
pub fn pinheiro(base: [i32; 3]) -> Vec<([i32; 3], &'static str)> {
    let [x, y, z] = base;
    let mut v = vec![];
    for dy in 0..7 {
        v.push(([x, y + dy, z], "minecraft:spruce_log"));
    }
    // (altura, raio): saia larga, estreita, larga menor...
    for (dy, r) in [(2i32, 3i32), (3, 2), (4, 2), (5, 1), (6, 1)] {
        for dx in -r..=r {
            for dz in -r..=r {
                let borda = dx.abs() + dz.abs();
                if (dx, dz) == (0, 0) || borda > r + 1 || (dx.abs() == r && dz.abs() == r && r > 1) {
                    continue;
                }
                let enfeite = borda >= r && (dx * 3 + dz * 5 + dy).rem_euclid(4) == 0;
                let b = if enfeite { ENFEITES[((dx + 2 * dz + dy).rem_euclid(5)) as usize] } else { FOLHA };
                v.push(([x + dx, y + dy, z + dz], b));
            }
        }
    }
    v.push(([x, y + 7, z], FOLHA));
    v.push(([x, y + 8, z], "minecraft:glowstone"));
    v
}

const CAIXAS: [&str; 4] = ["minecraft:red_shulker_box", "minecraft:lime_shulker_box", "minecraft:yellow_shulker_box", "minecraft:light_blue_shulker_box"];

/// A cor do presente `i`.
pub fn caixa(i: usize) -> &'static str {
    CAIXAS[i % CAIXAS.len()]
}

/// "x y z" de uma posicao.
pub fn chave([x, y, z]: [i32; 3]) -> String {
    format!("{x} {y} {z}")
}

/// O nome do bloco sem os estados (`minecraft:spruce_leaves[...]` -> `minecraft:spruce_leaves`).
pub fn sem_estado(b: &str) -> &str {
    b.split('[').next().unwrap_or(b)
}

/// Salvo em `natal.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct NatalEstado {
    /// Blocos que o plugin colocou (so em ar): "x y z" -> bloco. Saem no fim da temporada.
    pub colocados: BTreeMap<String, String>,
    /// Bonecos de neve invocados: as posicoes.
    pub golems: Vec<[i32; 3]>,
    /// Quem abriu quais presentes ("x y z").
    pub achados: BTreeMap<String, BTreeSet<String>>,
    /// Mensagens de virada ja mandadas.
    pub anunciados: BTreeSet<String>,
    /// Quem ja recebeu a saudacao, por dia: "dia nome".
    pub saudados: BTreeSet<String>,
}

impl NatalEstado {
    pub fn montado(&self) -> bool {
        !self.colocados.is_empty() || !self.golems.is_empty()
    }

    /// Marca o presente como aberto por `nome`. Falso se ja tinha aberto.
    pub fn abrir(&mut self, nome: &str, onde: [i32; 3]) -> bool {
        self.achados.entry(nome.to_owned()).or_default().insert(chave(onde))
    }

    /// Os que mais acharam presentes (empate: ordem do nome).
    pub fn placar(&self, n: usize) -> Vec<(String, usize)> {
        let mut v: Vec<(String, usize)> = self.achados.iter().map(|(k, s)| (k.clone(), s.len())).filter(|(_, n)| *n > 0).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }
}
