//! MINEVATES PATCH: the clan war fight in the arena, run by itself (docs/guerra-de-clas.md).
//!
//! Friday 21h55 the fighters go to the clans' niches, 22h the bars open, a clan is out when
//! all its fighters died or left the arena, and the last clan standing wins. No server here:
//! `plugin` runs the commands this asks for.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::defs::{FUSO, LUTA_HORA};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ArenaCfg {
    /// Off: the war is run by hand (`/guerra resultado`).
    pub automatica: bool,
    pub mundo: String,
    /// The fight's box (the stands above it are not in it).
    pub min: [i32; 3],
    pub max: [i32; 3],
    /// Where each clan starts; more clans than niches share them.
    pub nichos: Vec<[f64; 3]>,
    /// Console commands that open and close the niches' bars.
    pub abrir: Vec<String>,
    pub fechar: Vec<String>,
    /// Minutes before the fight when fighters are taken to the niches.
    pub chamada_min: u32,
    /// Longest fight; then the clan with most fighters standing wins.
    pub limite_min: u32,
    /// Seconds the winners have to take the loot.
    pub saque_seg: u32,
    /// Commands a fighter may still use.
    pub livres: Vec<String>,
}

impl Default for ArenaCfg {
    fn default() -> Self {
        let bars = |b: &str| {
            [(201, 204), (209, 212)]
                .iter()
                .flat_map(|(y1, y2)| {
                    [
                        format!("fill 277 {y1} -302 277 {y2} -298 minecraft:{b}"),
                        format!("fill 323 {y1} -302 323 {y2} -298 minecraft:{b}"),
                        format!("fill 298 {y1} -323 302 {y2} -323 minecraft:{b}"),
                        format!("fill 298 {y1} -277 302 {y2} -277 minecraft:{b}"),
                    ]
                })
                .collect()
        };
        ArenaCfg {
            automatica: true,
            mundo: "minecraft:overworld".into(),
            min: [270, 190, -330],
            max: [330, 226, -270],
            nichos: vec![
                [274.5, 201.0, -299.5],
                [326.5, 209.0, -299.5],
                [300.5, 201.0, -325.5],
                [300.5, 209.0, -273.5],
                [326.5, 201.0, -299.5],
                [274.5, 209.0, -299.5],
                [300.5, 201.0, -273.5],
                [300.5, 209.0, -325.5],
            ],
            abrir: bars("air"),
            fechar: bars("iron_bars"),
            chamada_min: 5,
            limite_min: 30,
            saque_seg: 60,
            // MINEVATES PATCH: the chat channels of Basics too
            livres: ["cc", "g", "global", "p", "perto", "chats", "guerra", "msg", "tell", "w", "r", "m"].map(String::from).to_vec(),
        }
    }
}

impl ArenaCfg {
    pub fn dentro(&self, mundo: &str, pos: (f64, f64, f64)) -> bool {
        let b = [pos.0.floor() as i32, pos.1.floor() as i32, pos.2.floor() as i32];
        mundo == self.mundo && (0..3).all(|i| (self.min[i]..=self.max[i]).contains(&b[i]))
    }

    /// The command's first word, without `/` or a namespace, is one a fighter may use.
    pub fn livre(&self, comando: &str) -> bool {
        let w = comando.trim_start_matches('/').split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
        let w = w.rsplit(':').next().unwrap_or_default();
        self.livres.iter().any(|l| l.eq_ignore_ascii_case(w))
    }
}

/// Seconds since the epoch of this Friday's fight (22h local), if today is Friday.
pub fn luta_hoje(now: u64) -> Option<u64> {
    let t = now as i64 + FUSO;
    let dia = t.div_euclid(86_400);
    ((1 - dia).rem_euclid(7) == 0).then(|| (dia * 86_400 + LUTA_HORA * 3600 - FUSO) as u64)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fase {
    /// In the niches, bars closed.
    Chamada,
    Valendo,
    /// Over: the winners take the loot until then (secs).
    Saque(u64),
}

#[derive(Clone, Debug)]
pub struct Luta {
    pub fase: Fase,
    pub abre: u64,
    pub acaba: u64,
    /// Fighter key → clan tag, those still standing.
    pub vivos: BTreeMap<String, String>,
    /// Fighter key → name, everyone who was called.
    pub nomes: BTreeMap<String, String>,
    /// Clans out, in the order they fell.
    pub caidos: Vec<String>,
    /// Every clan that fought, in entry order.
    pub clas: Vec<String>,
}

impl Luta {
    /// `chamados`: (tag, [(key, name)]) of the clans with someone online. Niche index of each
    /// clan, turned every week so no clan keeps the same start.
    pub fn nova(chamados: &[(String, Vec<(String, String)>)], nichos: usize, semana: i64, abre: u64, limite_min: u32) -> (Luta, Vec<usize>) {
        let mut luta = Luta { fase: Fase::Chamada, abre, acaba: abre + u64::from(limite_min) * 60, vivos: BTreeMap::new(), nomes: BTreeMap::new(), caidos: Vec::new(), clas: Vec::new() };
        let mut onde = Vec::new();
        for (i, (tag, gente)) in chamados.iter().enumerate() {
            luta.clas.push(tag.clone());
            onde.push((i + semana.rem_euclid(nichos.max(1) as i64) as usize) % nichos.max(1));
            for (k, n) in gente {
                luta.vivos.insert(k.clone(), tag.clone());
                luta.nomes.insert(k.clone(), n.clone());
            }
        }
        (luta, onde)
    }

    /// A fighter is out (died, left, ran). Their clan if it has no one standing now.
    pub fn caiu(&mut self, key: &str) -> Option<String> {
        let tag = self.vivos.remove(key)?;
        if self.vivos.values().any(|t| *t == tag) {
            return None;
        }
        self.caidos.push(tag.clone());
        Some(tag)
    }

    /// The final order (1st first) when the fight is over: one clan or none standing, or the
    /// time is up (most fighters standing first).
    pub fn ordem(&self, now: u64) -> Option<Vec<String>> {
        let mut de_pe: Vec<(String, usize)> = Vec::new();
        for tag in &self.clas {
            let n = self.vivos.values().filter(|t| *t == tag).count();
            if n > 0 {
                de_pe.push((tag.clone(), n));
            }
        }
        if de_pe.len() > 1 && now < self.acaba {
            return None;
        }
        de_pe.sort_by(|a, b| b.1.cmp(&a.1));
        let mut ordem: Vec<String> = de_pe.into_iter().map(|(t, _)| t).collect();
        ordem.extend(self.caidos.iter().rev().cloned());
        Some(ordem)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gente(tag: &str, n: usize) -> (String, Vec<(String, String)>) {
        (tag.into(), (0..n).map(|i| (format!("{tag}{i}"), format!("{tag}-{i}"))).collect())
    }

    #[test]
    fn sexta_as_22() {
        // 2026-12-11 is a Friday; 22h local = 01h UTC on the 12th
        let sexta_22 = 1_797_037_200; // 2026-12-11 22:00 -03
        assert_eq!(luta_hoje(sexta_22 - 10 * 3600), Some(sexta_22));
        assert_eq!(luta_hoje(sexta_22 + 3600), Some(sexta_22), "23h is still that Friday");
        assert_eq!(luta_hoje(sexta_22 + 3 * 3600), None, "01h is Saturday");
        assert_eq!(luta_hoje(sexta_22 - 24 * 3600), None);
    }

    #[test]
    fn ultimo_cla_de_pe_vence() {
        let (mut l, onde) = Luta::nova(&[gente("AAA", 2), gente("BBB", 1), gente("CCC", 1)], 8, 0, 100, 30);
        assert_eq!(onde, vec![0, 1, 2]);
        assert_eq!(l.ordem(100), None);
        assert_eq!(l.caiu("AAA0"), None, "AAA still has one");
        assert_eq!(l.caiu("BBB0"), Some("BBB".into()));
        assert_eq!(l.caiu("BBB0"), None, "only once");
        assert_eq!(l.ordem(100), None);
        assert_eq!(l.caiu("CCC0"), Some("CCC".into()));
        assert_eq!(l.ordem(100), Some(vec!["AAA".into(), "CCC".into(), "BBB".into()]));
    }

    #[test]
    fn tempo_esgotado_e_nichos_girando() {
        let (mut l, onde) = Luta::nova(&[gente("AAA", 1), gente("BBB", 3), gente("CCC", 2)], 2, 1, 100, 30);
        assert_eq!(onde, vec![1, 0, 1]);
        l.caiu("CCC0");
        l.caiu("CCC1");
        assert_eq!(l.ordem(100 + 30 * 60 - 1), None);
        assert_eq!(l.ordem(100 + 30 * 60), Some(vec!["BBB".into(), "AAA".into(), "CCC".into()]));
    }

    #[test]
    fn caixa_e_comandos() {
        let a = ArenaCfg::default();
        assert!(a.dentro("minecraft:overworld", (300.0, 210.0, -300.0)));
        assert!(!a.dentro("minecraft:overworld", (300.0, 228.0, -300.0)), "stands are out");
        assert!(!a.dentro("minecraft:the_nether", (300.0, 210.0, -300.0)));
        assert!(a.livre("/cc vamo"));
        for canal in ["/g oi", "/p oi", "/global", "/perto", "/chats"] {
            assert!(a.livre(canal), "{canal}");
        }
        assert!(a.livre("minecraft:msg x oi"));
        assert!(!a.livre("spawn"));
        assert!(!a.livre("clan home"));
        assert_eq!(a.abrir.len(), 8);
        let cfg: ArenaCfg = toml::from_str("limite-min = 20").unwrap();
        assert_eq!((cfg.limite_min, cfg.saque_seg), (20, 60));
    }
}
