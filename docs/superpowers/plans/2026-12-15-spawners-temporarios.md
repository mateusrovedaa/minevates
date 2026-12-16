# Spawners temporários: plano de construção

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** plugin `spawners`, que vende por pilas spawners de 15 a 60 minutos a quem já matou o mob o bastante.

**Architecture:** regras puras em `defs.rs` (config, preço, validação) e `book.rs` (itens emitidos, spawners ativos, tempo, limites), testadas no host. `plugin.rs` e `menu.rs` ligam isso ao Pumpkin e só compilam para wasm. O bloco é o spawner do jogo, configurado por `data merge block` no console. Dinheiro e clan passam por IPC com `basics` e `clans`.

**Tech Stack:** Rust 2024, `pumpkin-plugin-api` (versão fixada no workspace), `mcsv-common`, serde, toml, bots em bash com `mcbot`.

**Spec:** `docs/superpowers/specs/2026-12-15-spawners-temporarios-design.md`

## Global Constraints

- Branch `feat/spawners-temporarios`, a partir da `main`. **Não commitar nem dar push sem o Rafael pedir**: cada tarefa termina com um ponto de conferência, não com um commit.
- Não mudar versões do Pumpkin nem o código do `basics`. Não rodar `tools/painel.py`.
- Compilar e testar no WSL com `CARGO_TARGET_DIR=~/minevates-target`. Bots rodam da cópia `~/mv`, com arquivos em LF.
- Nada de `unwrap`/`expect`/`panic` em dado de jogador, arquivo ou config.
- Mensagens para jogadores em português com acento e códigos `&`. Sem assinatura do Claude em commits ou PR.
- 1 spawner ativo por jogador, 3 por clan. Durações: 15, 30, 45 e 60 minutos.
- O tempo corre com o dono offline e para com o servidor desligado.

## Review Focus

1. Dois cliques rápidos em comprar: uma cobrança e um item por compra, nunca cobrança sem item (Tarefa 4).
2. Item copiado ou guardado em baú e usado de novo: o código já usado é recusado (Tarefas 2 e 5).
3. Queda do servidor logo depois de colocar: o spawner ativo volta e termina no prazo (Tarefa 5).
4. Tempo que acaba com o chunk descarregado: bloco e texto somem quando ele carrega (Tarefas 2 e 5).
5. Config com mob desconhecido, preço negativo ou classe inexistente: a entrada é ignorada com aviso no log e o resto funciona (Tarefa 1).

## Arquivos

| Arquivo | Papel |
| --- | --- |
| `plugins/spawners/Cargo.toml` | Pacote, nos moldes de `plugins/oldpvp/Cargo.toml`, mais `serde` e `serde_json`; `toml` para testes |
| `plugins/spawners/src/lib.rs` | Declara os módulos |
| `plugins/spawners/src/defs.rs` | Config, classes, preços, ritmo, validação |
| `plugins/spawners/src/book.rs` | Estado salvo e suas regras |
| `plugins/spawners/src/plugin.rs` | Comandos, eventos, relógio, IPC |
| `plugins/spawners/src/menu.rs` | Menus e compra |
| `server/plugins/data/spawners/config.toml` | Config comentada |
| `tests/bots/spawners.sh`, `spawners-mobs.sh`, `spawners-reinicio.sh` | Testes no jogo |

---

### Tarefa 0: provar o spawner do jogo (decide se o plano continua)

**Files:** Create `tests/bots/spawners-mobs.sh`

**Interfaces:** Produces: a forma exata do comando usado na Tarefa 5 e a lista de mobs aprovados usada na Tarefa 1.

- [ ] **1.** Escrever o teste sem plugin nenhum (`servidor` sem argumentos). Para cada um dos 21 mobs da spec, em área de pedra fechada de 9x9x5, com um bot a menos de 16 blocos: `setblock` de `minecraft:spawner`, depois

```
data merge block X Y Z {SpawnData:{entity:{id:"minecraft:<mob>"}},Delay:20s,MinSpawnDelay:100s,MaxSpawnDelay:200s,SpawnCount:1s}
```

  e `confere "<mob> nasce" tem "execute if entity @e[type=minecraft:<mob>,distance=..]"` com posição explícita. Guardian e Drowned: repetir dentro d'água. Limpar com `kill` entre mobs. `doMobSpawning` natural desligado, para o teste não aceitar mob natural.
- [ ] **2.** Repetir com `execute in minecraft:the_nether run data merge block ...` e `execute in minecraft:the_end run ...`, um mob em cada, com o bot nessa dimensão.
- [ ] **3.** Rodar: `PUMPKIN_BIN=<binário> MCBOT=~/minevates-target/release/mcbot tests/bots/spawners-mobs.sh`.
- [ ] **4.** Se o comando não mudar o mob em nenhum caso: **parar e voltar ao Rafael**. Mob que falhar sai da config inicial e da spec, e o Rafael é avisado.

### Tarefa 1: config, preços e ritmo

**Files:** Create `Cargo.toml`, `lib.rs`, `defs.rs`, `server/plugins/data/spawners/config.toml`. Modify `plugins/Cargo.toml` (membro `spawners`).

**Interfaces — Produces (`defs.rs`):**

```rust
pub const MINUTES: [u32; 4] = [15, 30, 45, 60];
pub struct Pace { pub min_seconds: u32, pub max_seconds: u32, pub count: u32 }
pub struct Class { pub name: String, pub color: String, pub kills: u32, pub prices: [f64; 4], pub pace: Pace }
pub struct Mob { pub id: String, pub name: String, pub class: String, pub pace: Option<Pace> } // id sem "minecraft:"
pub struct Config { pub enabled: bool, pub max_per_player: u32, pub max_per_clan: u32,
                    pub classes: BTreeMap<String, Class>, pub mobs: Vec<Mob> }
impl Config {
    pub fn checked(self, known: &dyn Fn(&str) -> bool) -> (Config, Vec<String>); // config limpa e avisos
    pub fn mob(&self, id: &str) -> Option<(&Mob, &Class)>;
    pub fn price(&self, id: &str, minutes: u32) -> Option<f64>;
    pub fn pace(&self, id: &str) -> Option<Pace>; // o do mob vence o da classe
}
/// Comando sem barra, com `execute in <dimensão> run`
pub fn merge_command(dim: &str, pos: (i32, i32, i32), mob: &str, pace: Pace) -> String;
```

`Config::default()` traz a tabela da spec, com Evoker em 120 a 240 s, 1 por vez. `enabled = true`.

- [ ] **1.** Testes que falham: `price("zombie", 15) == Some(500.0)`; `price("shulker", 60) == Some(13600.0)`; `price("zombie", 20) == None`; `pace("evoker")` é 120/240/1 e `pace("shulker")` é 30/60/1; `pace("zombie")` é 10/40/4; `merge_command` começa com `execute in minecraft:the_nether run data merge block 1 -2 3 ` e traz `MinSpawnDelay:600s` para 30 s.
- [ ] **2.** Testes de `checked`: mob desconhecido, classe inexistente, preço negativo ou não finito, ritmo com mínimo acima do máximo ou zero: cada entrada ruim sai com um aviso, e `zombie` continua à venda. Mobs vetados (`wither`, `ender_dragon`, `warden`, `elder_guardian`) saem sempre.
- [ ] **3.** Teste de que `server/plugins/data/spawners/config.toml` (via `include_str!`) é lido e é igual a `Config::default()`.
- [ ] **4.** Implementar. Rodar `cargo test -p spawners`: passa.

### Tarefa 2: estado, tempo e limites

**Files:** Create `book.rs`

**Interfaces — Produces:**

```rust
pub type Pos = (i32, i32, i32);
pub struct Issued { pub owner: String, pub mob: String, pub minutes: u32 }       // owner = uuid hex
pub struct Active { pub owner: String, pub owner_name: String, pub clan: Option<String>, pub mob: String,
                    pub dim: String, pub pos: Pos, pub left: u32, pub text: Option<String>, pub warned: bool }
pub struct Book { pub issued: BTreeMap<String, Issued>, pub active: Vec<Active>, pub removing: Vec<Active> }
pub enum Refusal { UnknownCode, NotOwner, PlayerLimit, ClanLimit, Occupied }
pub enum Event { Minute(usize), Ended(Active) } // usize = índice em `active`
pub enum Break { NotOurs, NotOwner, Confirm, Yes }
impl Book {
    pub fn can_place(&self, code: &str, owner: &str, clan: Option<&str>, dim: &str, pos: Pos, cfg: &Config) -> Result<&Issued, Refusal>;
    pub fn activate(&mut self, code: &str, active: Active); // apaga o código e põe em `active`
    pub fn tick(&mut self, seconds: u32) -> Vec<Event>;     // o que termina vai para `removing`
    pub fn at(&self, dim: &str, pos: Pos) -> Option<usize>;
    pub fn try_break(&self, dim: &str, pos: Pos, who: &str, asked: Option<u64>, now: u64) -> Break;
}
pub fn clock(seconds: u32) -> String; // "14:05"
```

Clan identificado pelo nome, não pela tag, porque a tag do campeão ganha uma estrela. `removing` só esvazia quando o `plugin.rs` confirma que bloco e texto saíram.

- [ ] **1.** Testes que falham: código usado por `activate` dá `UnknownCode` depois; outro dono dá `NotOwner`; o 2º do jogador dá `PlayerLimit`; o 4º do clan, com donos diferentes, dá `ClanLimit`; sem clan, só vale o limite do jogador.
- [ ] **2.** Testes de tempo: `left` 61 e `tick(1)` gera `Minute` uma única vez; `left` 1 e `tick(5)` gera `Ended`, sem estouro, e deixa a entrada em `removing`; `Book` salvo e relido em JSON mantém `left` e `removing`.
- [ ] **3.** Testes de quebra: de outro jogador, `NotOwner`; a primeira do dono, `Confirm`; de novo em até 10 s, `Yes`; depois de 10 s, `Confirm`.
- [ ] **4.** Implementar. `cargo test -p spawners`: passa.

### Tarefa 3: plugin mínimo, comandos e abates

**Files:** Create `plugin.rs`. Modify `server/pumpkin.toml` (`[plugins.overrides.spawners]` com `fs.read.data` e `fs.write.data`, e a seção `environment`, como as dos outros).

**Interfaces — Produces:** `fn kills(p: &Player, mob: &str) -> u32`; comandos `/spawners` (menu, permissão `spawners:use`, liberada a todos) e `/spawners abrir <jogador>`, `recarregar`, `listar`, `remover <jogador>` (só operador ou console).

- [ ] **1.** `kills` usa `get_statistic(StatisticCategory::Killed, id)`, com `id` vindo de `mcsv_common::tables::entity_type`. **Confirmar que o número do enum da API é o id do registro**, que é o que o servidor grava. Se não for, usar o id do registro.
- [ ] **2.** Começar `tests/bots/spawners.sh` com `servidor basics clans claims spawners`. O bot mata 1 zumbi com golpe próprio e `/spawners` responde com 1/50. Um abate de esqueleto não conta como zumbi.
- [ ] **3.** Implementar. Sem `.suggest()` nos comandos (derruba o console TTY no 0.2.2, ver `oldpvp`). Recusar quem está em `c::awaiting_login`.
- [ ] **4.** `cargo build --release --target wasm32-wasip2 -p spawners` compila e o teste com bots passa.

### Tarefa 4: menu e compra

**Files:** Create `menu.rs`. Modify `plugin.rs`, `tests/bots/spawners.sh`, `server/plugins/data/basics/shop.toml`.

**Interfaces — Consumes:** `Config::price`, `kills`, `Book::issued`. **Produces:** item `minecraft:spawner` com custom data `spawners`/`code`.

- [ ] **1.** Testes com bots que falham: com 0 abates, a compra é recusada e o saldo não muda; com 50 abates de zumbi e 499 pilas, recusa; com 500, saldo vai a 0 e há 1 spawner no inventário; com inventário cheio, recusa sem cobrar; dois cliques seguidos com 500 pilas dão 1 item e saldo 0. Para os testes, usar por `DADOS` uma config com `kills = 1` na classe Comum.
- [ ] **2.** Menu principal: um item por mob, agrupado por classe, com classe, preços e `&aLiberado` ou `&cAbates: 12/50`. O clique abre as 4 durações, e o clique na duração compra. Janela travada, no padrão de `new_gui` em `plugins/basics/src/gui.rs`.
- [ ] **3.** Ordem da compra: abates, espaço livre, `withdraw` por `c::ipc("basics", {"kind":"withdraw","player":<nome>,"amount":<preço>})`, gravar o código em `issued`, entregar. Só `"ok": true` conta como pago. Se gravar ou entregar falhar, apagar o código e fazer `deposit` do mesmo valor; se o `deposit` falhar, registrar jogador e valor no log.
- [ ] **4.** Botão em `shop.toml`, categoria `vantagens`, item `minecraft:spawner`, `command = "spawners abrir {player}"`. Como esse comando ignora o `confirmar` do shift+clique, os dois cliques abrem o menu. Rodar também `tests/bots/vantagens.sh`, já que a ordem dos slots pode mudar: pôr o item no fim da categoria.
- [ ] **5.** Testes passam.

### Tarefa 5: colocar, contar o tempo e remover

**Files:** Modify `plugin.rs`, `tests/bots/spawners.sh`. Create `tests/bots/spawners-reinicio.sh`.

**Interfaces — Consumes:** todo o `Book`, `merge_command`.

- [ ] **1.** Testes com bots que falham, com config de laboratório que permita encurtar o tempo (`seconds-per-minute = 1`, padrão 60, documentado como só para testes; acrescentar a `Config`):
  - colocar cria o bloco, o mob certo nasce e o texto aparece; no fim, bloco e texto somem;
  - outro jogador não coloca o item nem quebra o bloco; o dono quebra na segunda vez, sem item e sem XP;
  - em terreno alheio, o bloco não fica e o item continua na mão;
  - `setblock ... air` pelo console com tempo restante: o bloco volta com o mesmo mob;
  - um segundo spawner do mesmo jogador é recusado.
- [ ] **2.** `BlockPlaceEvent` com prioridade alta, bloqueante; ignorar se já cancelado. Se o bloco é `minecraft:spawner`, ler o código do item na mão. Spawner sem código segue como no jogo. `can_place` recusou: cancelar e dizer o motivo. Aceitou: guardar como pendente, o que também bloqueia o mesmo código, e deixar o jogo colocar.
- [ ] **3.** No tick seguinte, com o estado solto (`execute_command` roda na hora, ver `After` em `plugins/basics/src/plus.rs`): se o bloco é spawner, `activate`, gravar, rodar `merge_command` e criar o texto como em `plugins/basics/src/holo.rs`. Se em 5 ticks não houver bloco, descartar o pendente sem gastar o código.
- [ ] **4.** A cada segundo, `Book::tick(1)` e atualização do texto: `&e<Mob> &7de &f<dono>` e `&a14:05`. Só mexer em chunk com `is_chunk_loaded`. Bloco que sumiu com tempo restante é recolocado. Gravar a cada 30 s e em toda mudança; no `on_unload` também.
- [ ] **5.** `BlockBreakEvent`: em spawner nosso, sempre cancelar e seguir `try_break`. No `Yes`, o plugin põe ar.
- [ ] **6.** `spawners-reinicio.sh`, nos moldes de `fornalha-reinicio.sh`: reinício normal e `kill -9` logo depois de colocar. O spawner continua, o tempo não volta ao início e não passa do prazo; com o chunk descarregado no fim, o bloco some quando o jogador volta.
- [ ] **7.** Todos os testes do plugin passam.

### Tarefa 6: documentação e entrega

**Files:** Modify `plugins-patch/LEIA-ANTES-DE-ATUALIZAR.md`, `server/plugins/PLUGINS.txt`, `docs/loja-debate.md`, `site/index.html`, `tests/bots/README.md`. Create `plugins-patch/spawners-0.10.1-minevates.wasm`.

- [ ] **1.** `cargo test --workspace` e os três testes de spawner passam; rodar também `vantagens.sh` e `todos-plugins.sh`.
- [ ] **2.** Copiar o `.wasm` e registrar o mesmo sha256 em `PLUGINS.txt` e no `LEIA` (plugin "nosso"). Conferir com `sha256sum`.
- [ ] **3.** `loja-debate.md`: spawner permanente continua vetado; o temporário entra com abates, preço e ritmo, citando a issue #47. Guia: seção Economia, comando `/spawners` e Novidades.
- [ ] **4.** Conferir `git diff`: sem segredo, IP ou dado de jogador. Sugerir ao Rafael `/codex:adversarial-review`, porque mexe com pilas, e listar os commits recomendados.

A publicação no painel fica com a administração.
