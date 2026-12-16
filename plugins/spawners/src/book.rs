//! O que o plugin guarda: itens vendidos e ainda não usados, spawners ativos e os que faltam tirar.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::defs::Config;

pub type Pos = (i32, i32, i32);

/// Entre quantos segundos depois do aviso uma nova quebra confirma. O jogo continua cavando com o botão
/// apertado, por isso o começo: cada tentativa antes dele recomeça a conta.
const CONFIRM: std::ops::RangeInclusive<u64> = 4..=15;

/// Alcance de um pistão em blocos: empurra até 12.
pub const PUSH: i32 = 13;
const MASS: usize = 64;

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
    /// Tag do clan do dono quando colocou.
    pub clan: Option<String>,
    pub mob: String,
    pub dim: String,
    pub pos: Pos,
    /// Segundos que faltam.
    pub left: u32,
    pub warned: bool,
    pub notice: Notice,
}

/// Um lugar de onde o spawner tem que sair.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Leaving {
    pub dim: String,
    pub pos: Pos,
    /// Segundos desde que o bloco saiu; 0 = ainda não saiu (chunk descarregado).
    pub gone: u32,
}

/// Um spawner que não ligou, e o dono ainda não sabe.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    pub owner: String,
    pub mob: String,
    pub dim: String,
    pub pos: Pos,
    /// O tempo já acabou.
    pub ended: bool,
}

/// Todos os campos são obrigatórios no arquivo: um `{}` é um arquivo estragado, não um estado vazio.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Book {
    pub issued: BTreeMap<String, Issued>,
    pub pending: Vec<Pending>,
    pub active: Vec<Active>,
    pub removing: Vec<Leaving>,
    pub failures: Vec<Failure>,
}

/// O que um passo do `setup` mudou nos avisos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Step {
    /// Uma falha nova, para o log.
    pub failed: bool,
    /// Precisa gravar.
    pub changed: bool,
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

    /// Acompanha o `setup` do spawner deste lugar.
    pub fn step(&mut self, dim: &str, pos: Pos, step: Setup) -> Step {
        let Some(i) = self.at(dim, pos) else { return Step::default() };
        let before = self.active[i].notice;
        let failed = self.active[i].notice.step(step);
        if failed {
            let a = self.active[i].clone();
            self.fail(&a);
        }
        let recovered = step == Setup::Done && self.recovered(dim, pos);
        Step { failed, changed: recovered || self.active[i].notice != before }
    }

    /// O spawner deste lugar parou, sem passar pelo `setup`. Devolve se precisa gravar.
    pub fn stopped(&mut self, dim: &str, pos: Pos) -> bool {
        let Some(i) = self.at(dim, pos) else { return false };
        let before = self.active[i].notice;
        self.active[i].notice.stopped();
        self.active[i].notice != before
    }

    /// Os spawners que ligaram e cujos donos, no jogo agora, ainda não sabem.
    pub fn tell_works(&mut self, online: &dyn Fn(&str) -> bool) -> Vec<Active> {
        self.active.iter_mut().filter_map(|a| (a.notice.works && a.notice.deliver(online(&a.owner))).then(|| a.clone())).collect()
    }

    /// O spawner não ligou: o aviso espera o dono, mesmo depois do fim do tempo ou de um reinício.
    pub fn fail(&mut self, a: &Active) {
        if !self.failures.iter().any(|f| !f.ended && f.dim == a.dim && f.pos == a.pos) {
            self.failures.push(Failure { owner: a.owner.clone(), mob: a.mob.clone(), dim: a.dim.clone(), pos: a.pos, ended: false });
        }
    }

    /// O spawner deste lugar funciona. Havia uma falha que o dono ainda não sabia?
    pub fn recovered(&mut self, dim: &str, pos: Pos) -> bool {
        let before = self.failures.len();
        self.failures.retain(|f| f.ended || f.dim != dim || f.pos != pos);
        self.failures.len() < before
    }

    /// Tira as falhas dos donos que estão no jogo, para avisar.
    pub fn tell_failures(&mut self, online: &dyn Fn(&str) -> bool) -> Vec<Failure> {
        let (tell, keep) = std::mem::take(&mut self.failures).into_iter().partition(|f| online(&f.owner));
        self.failures = keep;
        tell
    }

    fn leave(&mut self, a: &Active) {
        self.failures.iter_mut().filter(|f| f.dim == a.dim && f.pos == a.pos).for_each(|f| f.ended = true);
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

/// O pistão em `from`, virado para `dir`, moveria o bloco de `spot`? Segue as regras do servidor: a fila
/// anda até o ar, e slime e mel levam os vizinhos. Não confere o limite de 12 blocos nem os que não se
/// movem; nesses casos, o próprio pistão costuma não andar.
pub fn piston_moves(from: Pos, dir: Pos, push: bool, spot: Pos, air: &dyn Fn(Pos) -> bool, sticky: &dyn Fn(Pos) -> bool) -> bool {
    let add = |a: Pos, b: Pos, n: i32| (a.0 + b.0 * n, a.1 + b.1 * n, a.2 + b.2 * n);
    let far = |p: Pos| [p.0 - from.0, p.1 - from.1, p.2 - from.2].into_iter().any(|d| d.abs() > PUSH + 1);
    let head = add(from, dir, 1);
    let (start, way) = if push { (head, 1) } else { (add(from, dir, 2), -1) };
    let mut seen = BTreeSet::new();
    let mut todo = vec![start];
    while let Some(p) = todo.pop() {
        if p == from || (!push && p == head) || far(p) || seen.contains(&p) || air(p) {
            continue;
        }
        // Uma massa de slime desse tamanho não se move mesmo: não vale ler o mundo por ela
        if p == spot || seen.len() >= MASS {
            return true;
        }
        seen.insert(p);
        todo.push(add(p, dir, way));
        if sticky(p) {
            todo.extend([(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)].map(|side| add(p, side, 1)));
        }
    }
    false
}

/// Quantas vezes seguidas, uma por segundo, o plugin tenta pôr o bloco com o mob certo.
pub const SETUP_TRIES: u8 = 10;
/// Depois disso, quantos segundos espera entre uma tentativa e outra.
pub const REST: u8 = 60;

/// Em que pé está o bloco de um spawner ativo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setup {
    /// Mandar o bloco, se faltar, o mob e o ritmo; é a tentativa deste número.
    Send(u8),
    Done,
    /// As tentativas falharam; há quantos segundos espera. Em 0, é hora de avisar.
    Rest(u8),
}

/// O próximo passo, uma vez por segundo. `there`: o bloco está no lugar? `right`: com o mob e o ritmo certos?
pub fn setup(state: Option<Setup>, there: bool, right: &dyn Fn() -> bool) -> Setup {
    match state {
        Some(Setup::Done) if there => Setup::Done,
        None | Some(Setup::Done) => Setup::Send(1),
        Some(_) if there && right() => Setup::Done,
        Some(Setup::Send(n)) if n < SETUP_TRIES => Setup::Send(n + 1),
        Some(Setup::Send(_)) => Setup::Rest(0),
        Some(Setup::Rest(n)) if n < REST => Setup::Rest(n + 1),
        Some(Setup::Rest(_)) => Setup::Send(SETUP_TRIES),
    }
}

/// O aviso de que um spawner ligou, guardado até o dono estar no jogo. Vai para o arquivo com o
/// spawner, para valer depois de um reinício. O aviso de uma falha fica em `Book::failures`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    /// O dono espera saber quando ligar: acabou de colocar, ou houve uma falha.
    waiting: bool,
    failing: bool,
    /// Ligou, e o dono ainda não sabe.
    works: bool,
}

impl Notice {
    /// De um spawner que acabou de ser colocado.
    pub fn fresh() -> Self {
        Notice { waiting: true, ..Notice::default() }
    }

    /// Acompanha o `setup`. Devolve true quando é uma falha nova.
    pub fn step(&mut self, step: Setup) -> bool {
        match step {
            Setup::Done if self.waiting => *self = Notice { works: true, ..Notice::default() },
            Setup::Done => {}
            Setup::Send(_) => self.stopped(),
            Setup::Rest(_) => {
                let new = !self.failing;
                *self = Notice { waiting: true, failing: true, works: false };
                return new;
            }
        }
        false
    }

    /// Parou de funcionar: um "ligado" ainda não dito deixa de valer.
    pub fn stopped(&mut self) {
        self.waiting |= std::mem::take(&mut self.works);
    }

    /// É hora de dizer que ligou? Sem o dono no jogo, o aviso continua guardado.
    pub fn deliver(&mut self, online: bool) -> bool {
        online && std::mem::take(&mut self.works)
    }
}

/// `m:ss`
pub fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
