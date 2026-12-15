//! O que o plugin guarda: itens vendidos e ainda não usados, spawners ativos e os que faltam tirar.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::defs::Config;

pub type Pos = (i32, i32, i32);

/// Entre quantos segundos depois do aviso uma nova quebra confirma. O jogo continua cavando com o botão
/// apertado, por isso o começo: cada tentativa antes dele recomeça a conta.
const CONFIRM: std::ops::RangeInclusive<u64> = 4..=15;

/// Alcance de um pistão em blocos: empurra até 12 e, ao recolher, puxa o que está depois da cabeça.
pub const PUSH: i32 = 13;
pub const PULL: i32 = 2;

/// Por quantos segundos um lugar continua vigiado depois que o bloco saiu. O chunk é salvo a cada 5
/// minutos: numa queda antes disso, o spawner volta do disco e tem que sair de novo.
const WATCH: u32 = 900;

/// Um item vendido. O código fica no item e só vale uma vez.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Issued {
    /// uuid em hexadecimal.
    pub owner: String,
    pub mob: String,
    pub minutes: u32,
}

/// Uma compra gravada antes da cobrança; sai daqui assim que termina. Se estiver aqui ao ligar, uma
/// queda a interrompeu, e a administração decide: o saldo pode ter mudado por outro motivo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pending {
    pub code: String,
    pub item: Issued,
    /// Nome do jogador, como o `basics` conhece.
    pub player: String,
    /// Saldo antes da cobrança.
    pub before: f64,
    pub price: f64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Active {
    pub owner: String,
    pub owner_name: String,
    /// Nome do clan do dono quando colocou.
    pub clan: Option<String>,
    pub mob: String,
    pub dim: String,
    pub pos: Pos,
    /// Segundos que faltam.
    pub left: u32,
    pub warned: bool,
}

/// Um lugar de onde o spawner tem que sair.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Leaving {
    pub dim: String,
    pub pos: Pos,
    /// Segundos desde que o bloco saiu; 0 = ainda não saiu (chunk descarregado).
    pub gone: u32,
}

/// Todos os campos são obrigatórios no arquivo: um `{}` é um arquivo estragado, não um estado vazio.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Book {
    pub issued: BTreeMap<String, Issued>,
    pub pending: Vec<Pending>,
    pub active: Vec<Active>,
    pub removing: Vec<Leaving>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    UnknownCode,
    NotOwner,
    Occupied,
    PlayerLimit,
    ClanLimit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Falta 1 minuto para `active[i]`.
    Minute(usize),
    Ended(Active),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Break {
    NotOurs,
    NotOwner,
    /// Já encerrado; o bloco sai no próximo segundo.
    Leaving,
    Confirm,
    Yes,
}

impl Book {
    /// Ao ligar: depois de uma queda, o disco pode ter um spawner que já tinha saído. Confere todos os
    /// lugares de novo, quando o chunk de cada um carregar.
    pub fn restarted(&mut self) {
        self.removing.iter_mut().for_each(|l| l.gone = 0);
    }

    /// Atualiza o clan de cada dono, que pode ter mudado depois de colocar.
    pub fn reclan(&mut self, clan_of: &dyn Fn(&str) -> Option<String>) {
        self.active.iter_mut().for_each(|a| a.clan = clan_of(&a.owner));
    }

    pub fn can_place(&self, code: &str, owner: &str, clan: Option<&str>, dim: &str, pos: Pos, cfg: &Config) -> Result<&Issued, Refusal> {
        let item = self.issued.get(code).ok_or(Refusal::UnknownCode)?;
        if item.owner != owner {
            return Err(Refusal::NotOwner);
        }
        if self.at(dim, pos).is_some() || self.leaving(dim, pos) {
            return Err(Refusal::Occupied);
        }
        let count = |test: &dyn Fn(&Active) -> bool| self.active.iter().filter(|a| test(a)).count() as u32;
        if count(&|a| a.owner == owner) >= cfg.max_per_player {
            return Err(Refusal::PlayerLimit);
        }
        if clan.is_some() && count(&|a| a.clan.as_deref() == clan) >= cfg.max_per_clan {
            return Err(Refusal::ClanLimit);
        }
        Ok(item)
    }

    /// Faz uma mudança que só vale se ficar gravada; senão volta tudo como estava e devolve `None`.
    pub fn try_change<T>(&mut self, save: impl FnOnce(&Book) -> bool, change: impl FnOnce(&mut Book) -> T) -> Option<T> {
        let before = self.clone();
        let out = change(self);
        if save(self) {
            return Some(out);
        }
        *self = before;
        None
    }

    /// O item foi usado: o código deixa de valer e o tempo começa.
    pub fn activate(&mut self, code: &str, active: Active) {
        self.issued.remove(code);
        self.removing.retain(|l| l.dim != active.dim || l.pos != active.pos);
        self.active.push(active);
    }

    /// O jogo não pôs o bloco: o item volta a valer.
    pub fn undo(&mut self, code: &str, item: Issued, dim: &str, pos: Pos) {
        self.active.retain(|a| a.dim != dim || a.pos != pos);
        self.issued.insert(code.to_owned(), item);
    }

    /// A administração decide uma compra interrompida. Devolve se ela existia.
    pub fn judge(&mut self, code: &str, paid: bool) -> bool {
        let Some(i) = self.pending.iter().position(|p| p.code.eq_ignore_ascii_case(code)) else { return false };
        let p = self.pending.remove(i);
        if paid {
            self.issued.insert(p.code, p.item);
        }
        true
    }

    fn leave(&mut self, a: &Active) {
        self.removing.push(Leaving { dim: a.dim.clone(), pos: a.pos, gone: 0 });
    }

    /// Encerra antes da hora os spawners de um dono. Devolve quantos.
    pub fn end(&mut self, owner: &str) -> usize {
        let (out, stay): (Vec<_>, Vec<_>) = std::mem::take(&mut self.active).into_iter().partition(|a| a.owner == owner);
        self.active = stay;
        out.iter().for_each(|a| self.leave(a));
        out.len()
    }

    /// Encerra antes da hora o spawner de um lugar.
    pub fn end_at(&mut self, dim: &str, pos: Pos) {
        if let Some(i) = self.at(dim, pos) {
            let a = self.active.remove(i);
            self.leave(&a);
        }
    }

    /// Passa o tempo. Os que acabam vão para `removing`.
    pub fn tick(&mut self, seconds: u32) -> Vec<Event> {
        let mut events = Vec::new();
        self.removing.retain_mut(|l| {
            if l.gone > 0 {
                l.gone = l.gone.saturating_add(seconds);
            }
            l.gone < WATCH
        });
        for a in std::mem::take(&mut self.active) {
            let a = Active { left: a.left.saturating_sub(seconds), ..a };
            if a.left == 0 {
                self.leave(&a);
                events.push(Event::Ended(a));
            } else {
                self.active.push(a);
            }
        }
        for (i, a) in self.active.iter_mut().enumerate() {
            if a.left <= 60 && !a.warned {
                a.warned = true;
                events.push(Event::Minute(i));
            }
        }
        events
    }

    pub fn at(&self, dim: &str, pos: Pos) -> Option<usize> {
        self.active.iter().position(|a| a.dim == dim && a.pos == pos)
    }

    /// O bloco deste lugar ainda tem que sair?
    fn leaving(&self, dim: &str, pos: Pos) -> bool {
        self.removing.iter().any(|l| l.gone == 0 && l.dim == dim && l.pos == pos)
    }

    /// `asked` é quando este jogador tentou quebrar este spawner pela última vez.
    pub fn try_break(&self, dim: &str, pos: Pos, who: &str, asked: Option<u64>, now: u64) -> Break {
        match self.at(dim, pos) {
            None if self.leaving(dim, pos) => Break::Leaving,
            None => Break::NotOurs,
            Some(i) if self.active[i].owner != who => Break::NotOwner,
            Some(_) if asked.is_some_and(|t| CONFIRM.contains(&now.saturating_sub(t))) => Break::Yes,
            Some(_) => Break::Confirm,
        }
    }
}

/// O pistão em `from`, virado para `dir`, moveria o bloco de `spot`? Um bloco grudento na fila leva os
/// vizinhos junto; aí vale qualquer lugar ao alcance.
pub fn piston_moves(from: Pos, dir: Pos, reach: i32, spot: Pos, air: &dyn Fn(Pos) -> bool, sticky: &dyn Fn(Pos) -> bool) -> bool {
    let far = [spot.0 - from.0, spot.1 - from.1, spot.2 - from.2].into_iter().map(i32::abs).max().unwrap_or(0);
    if far > PUSH + 1 {
        return false;
    }
    for i in 1..=reach {
        let p = (from.0 + dir.0 * i, from.1 + dir.1 * i, from.2 + dir.2 * i);
        if p == spot || sticky(p) {
            return true;
        }
        if air(p) {
            return false;
        }
    }
    false
}

/// `m:ss`
pub fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
