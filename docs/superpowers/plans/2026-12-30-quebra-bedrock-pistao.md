# Quebrar bedrock com pistão e TNT — plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** com `world.vanilla_piston_block_events = true`, os eventos de pistão do Pumpkin rodam na
fase e com as regras do Java, e as montagens oficiais de quebra de bedrock funcionam (issue #200).

**Architecture:** patch novo em `pumpkin-patch/` sobre `5a392a8e4` + série atual. Uma fila só de
eventos de pistão (tipo puro, testado) guarda o bloco e não repete evento igual; o `World` a
esvazia logo depois de `tick_chunks`, repetindo até acabar, e só entrega se o bloco na posição
for o guardado. `try_move` ganha a condição completa do tipo 2. Chave desligada = caminho atual.

**Tech Stack:** Rust (Pumpkin, `pumpkin-core`, `pumpkin-config`), bash + `mcbot` (`tests/bots/`), WSL Ubuntu.

**Spec:** `docs/superpowers/specs/2026-12-30-quebra-bedrock-pistao-design.md`

## Global Constraints

- Base: Pumpkin `5a392a8e4` + todos os `pumpkin-patch/*.patch` atuais, em ordem; não mudar versões.
- Tudo de código novo/alterado no Pumpkin leva `// MINEVATES PATCH: <por quê>` citando o método do
  jogo oficial seguido (`ServerLevel.blockEvent`, `ServerLevel.runBlockEvents`,
  `ServerLevel.doBlockEvent`, `PistonBaseBlock.checkIfExtend`).
- Chave `vanilla_piston_block_events` na seção `[world]`, padrão `false` no código, lida só ao
  ligar; documentada em `server/pumpkin.toml` com `false`.
- Com a chave `false`, nenhum caminho de código novo roda (comportamento atual idêntico).
- Nada por tick por pistão; custo só quando há evento de pistão na fila.
- Binário com `CARGO_PROFILE_RELEASE_STRIP=none`.
- Todo trabalho de compilação no WSL: `CARGO_TARGET_DIR=~/minevates-target`, patches e `.sh` com LF.
- Commits no repositório minevates só quando o Rafael pedir. No checkout `~/Pumpkin` o commit
  local é necessário para gerar o patch com `git format-patch` (Task 6) — avisar antes de fazê-lo.

## Review Focus

- Evento de pistão para um chunk descarregado entre a fila e o esvaziamento: não pode carregar o
  chunk nem dar `panic`; o evento espera um tick em que o chunk esteja carregado (Java:
  `blockEventsToReschedule`).
- Bloco à frente com entidade de bloco (end gateway): removido por inteiro, sem entidade órfã
  nem queda do servidor.
- Plugin cancela `BlockPistonRetractEvent` (terreno/regiões, #89): a bedrock fica.
- Evento que gera evento na mesma passada sem fim: limite de segurança de 65 536 entregas por
  tick, com aviso no log, para não travar o tick (o Java não tem limite; só pega caso patológico).
- Extender e recolher no mesmo tick na mesma posição (pulso de 1 tick): os dois eventos são
  diferentes, ficam na ordem e os dois são entregues.

---

### Task 1: Checkout do Pumpkin com a série atual e binário de referência

**Files:** nenhum no repositório; `~/Pumpkin` (WSL), `~/mv` (cópia do repositório com LF).

- [ ] **Step 1:** `~/mv` atualizado a partir da `main` (`git -C ~/mv pull` ou clone novo, para LF).
- [ ] **Step 2:** em `~/Pumpkin`: `git checkout -b minevates-200 5a392a8e4 && git am ~/mv/pumpkin-patch/*.patch`.
  Esperado: todos aplicam sem conflito.
- [ ] **Step 3:** binário de referência (sem o patch novo), em background (~16 min):
  `CARGO_TARGET_DIR=~/minevates-target CARGO_PROFILE_RELEASE_STRIP=none cargo build --release -p pumpkin`
  e copiar para `~/pumpkin-antes`. Esperado: compila.
- [ ] **Step 4:** `cargo test -p pumpkin-core --lib` passa (linha de base).

### Task 2: Chave de config

**Files:**
- Modify: `crates/pumpkin-config/src/world.rs` (Pumpkin)
- Modify: `server/pumpkin.toml` (minevates)

**Interfaces:**
- Produces: `WorldConfig::vanilla_piston_block_events: bool` (padrão `false`, `#[toml(default = Self::default().vanilla_piston_block_events)]`, no mesmo estilo de `group_dropped_items` do patch 0049).

- [ ] **Step 1:** teste em `world.rs`: `WorldConfig::default().vanilla_piston_block_events == false`
  e um TOML `[world]` sem a chave lê `false`.
- [ ] **Step 2:** rodar, ver falhar (campo não existe).
- [ ] **Step 3:** adicionar o campo e o padrão.
- [ ] **Step 4:** teste passa.
- [ ] **Step 5:** em `server/pumpkin.toml`, na seção `[world]`, comentário `# MINEVATES (patch NNNN):`
  explicando em português (true = eventos de pistão na ordem do jogo oficial; permite quebrar
  bedrock, moldura e portal do End e end gateway com pistão e TNT; proteger os pontos antes) e
  `vanilla_piston_block_events = false`.

### Task 3: Fila pura de eventos de pistão

**Files:**
- Create: `crates/pumpkin-core/src/world/piston_block_events.rs` (Pumpkin)
- Modify: `crates/pumpkin-core/src/world/mod.rs` (`mod piston_block_events;`)

**Interfaces:**
- Produces:
  - `pub struct PistonBlockEvent { pub pos: BlockPos, pub block_id: u16, pub r#type: u8, pub data: u8 }` (`Clone, Copy, PartialEq, Eq, Hash`)
  - `pub struct PistonBlockEvents` (fila com ordem de chegada e sem repetidos; `Default`)
  - `fn push(&mut self, event: PistonBlockEvent) -> bool` — `false` se idêntico já está na fila
  - `fn pop_front(&mut self) -> Option<PistonBlockEvent>`
  - `fn is_empty(&self) -> bool`
  - `pub const MAX_PISTON_EVENTS_PER_TICK: usize = 65_536;`

- [ ] **Step 1:** testes:
  - `push_ignora_evento_identico`: dois `push` iguais → segundo retorna `false`, um `pop_front`.
  - `mesmo_lugar_tipo_diferente_entra`: `(p, PISTON, 0, 1)` e `(p, PISTON, 1, 1)` → os dois, nessa ordem.
  - `ordem_de_chegada`: três posições → `pop_front` na ordem do `push`.
  - `depois_de_sair_pode_entrar_de_novo`: `push`, `pop_front`, mesmo `push` → `true`.
- [ ] **Step 2:** rodar `cargo test -p pumpkin-core --lib piston_block_events`, ver falhar.
- [ ] **Step 3:** implementar com `VecDeque` + `FxHashSet` (remove do conjunto no `pop_front`).
- [ ] **Step 4:** testes passam.

### Task 4: Ligação no `World` (fase do Java e conferência do bloco)

**Files:**
- Modify: `crates/pumpkin-core/src/world/mod.rs` (Pumpkin)

**Interfaces:**
- Consumes: Task 2 (`vanilla_piston_block_events`), Task 3 (`PistonBlockEvents`).
- Produces:
  - campo `piston_block_event_queue: std::sync::Mutex<PistonBlockEvents>` no `World`
  - `pub fn flush_piston_block_events(self: &Arc<Self>)`

- [ ] **Step 1:** `add_synced_block_event`: com a chave ligada e o bloco em `pos` sendo
  `Block::PISTON` ou `Block::STICKY_PISTON`, `push` na fila nova com o `block_id` atual e
  retornar; senão, caminho atual sem mudança.
- [ ] **Step 2:** `flush_piston_block_events`: enquanto a fila não esvaziar (tirando um por vez,
  soltando o `Mutex` antes de entregar, porque o evento pode criar outros), guardar para outro
  tick se o chunk de `pos` não estiver carregado, descartar se `get_block(pos).id != block_id`;
  senão chamar
  `block_registry.on_synced_block_event` e, se `true`, mandar `CBlockEvent`/`CBedrockBlockEvent`
  como `flush_synced_block_events` faz (extrair essa parte para uma função usada pelos dois, sem
  mudar o caminho antigo). Ao passar de `MAX_PISTON_EVENTS_PER_TICK`, `log::warn!` uma vez e
  deixar o resto para o próximo tick.
- [ ] **Step 3:** chamar `flush_piston_block_events()` em `World::tick` logo depois de
  `self.tick_chunks()` (antes de `player.tick`), só com a chave ligada.
- [ ] **Step 4:** testes no `mod tests` de `world/mod.rs` se o módulo já monta um `World` de
  teste; senão, só a Task 7 cobre (anotar no PR). `cargo test -p pumpkin-core --lib` passa.

### Task 5: Condição completa do tipo 2 em `try_move`

**Files:**
- Modify: `crates/pumpkin-core/src/block/blocks/piston/piston.rs`
- Modify: `crates/pumpkin-core/src/block/entities/piston.rs`
- Modify: `crates/pumpkin-core/src/world/mod.rs` (flag de "tratando ticks")

**Interfaces:**
- Produces: `PistonBlockEntity::last_ticked: AtomicU64` (tempo de jogo do último tick da entidade,
  gravado no `tick`); `World::handling_tick: AtomicBool` (true durante os ticks agendados de
  `tick_chunks`, como `ServerLevel.handlingTick`).

- [ ] **Step 1:** com a chave ligada, trocar a condição do `TODO` por
  `piston.extending && (progress < 0.5 || world_time == piston.last_ticked || world.handling_tick)`;
  com a chave desligada, manter `progress < 0.5`.
- [ ] **Step 2:** todo construtor de `PistonBlockEntity` inicializa `last_ticked` com o tempo atual.
- [ ] **Step 3:** `cargo test -p pumpkin-core --lib` e `cargo clippy -p pumpkin-core` sem aviso novo.

### Task 6: Binário novo e patch

**Files:**
- Create: `pumpkin-patch/NNNN-minevates-piston-block-events-run-in-the-vanilla-phase.patch` (NNNN = próximo número livre; conferir `ls pumpkin-patch` e os PRs abertos, ex. #192 usa 0093)

- [ ] **Step 1:** compilar o binário (comando da Task 1, Step 3) e copiar para `~/pumpkin-depois`; anotar o sha256.
- [ ] **Step 2:** avisar o Rafael e fazer o commit local em `~/Pumpkin` (mensagem em inglês no
  estilo dos patches: `minevates: piston block events run in the vanilla phase (config world.vanilla_piston_block_events)`), sem Co-Authored-By.
- [ ] **Step 3:** `git format-patch -1 --start-number NNNN -o ~/mv/pumpkin-patch/` e copiar para o
  repositório do Windows. Conferir que `git am` da série inteira aplica num checkout limpo.

### Task 7: Testes com bots

> **Mudança na execução (30/12, com o Rafael):** a Wiki só mostra a montagem automática com
> repetidores em vídeo, sem as posições dos blocos, e a manual depende de clicar no tick certo.
> Por isso a prova da bedrock virou teste de unidade em `world/mod.rs`: a montagem manual da Wiki
> passo a passo, na ordem do `World::tick`. Fica só o `pistao-comum.sh` com bots. Ele troca a
> chave com `AJUSTE`, porque a chave já está no `server/pumpkin.toml` e o `CONFIG` a repetiria.
>
> **Depois da revisão da PR (31/12):** a regra 3 de `docs/principios.md` pede o teste com bots, e
> ele foi feito: `tests/bots/bedrock-pistao.sh` monta a manual com o bot clicando a cada 20 ms no
> lugar do autoclicker e repete a montagem, porque a explosão quebra os blocos em ordem sorteada.
> Ele cobre o Step 2: bedrock, moldura e end gateway com a chave ligada, e a bedrock com ela desligada.

**Files:**
- Create: `tests/bots/bedrock-pistao.sh`
- Create: `tests/bots/pistao-comum.sh`
- Modify: `tests/bots/todos.sh` (se ele lista os testes)

- [ ] **Step 1 (Rafael):** escolher a montagem automática conhecida (a do zohael, se existir, ou
  uma de quebra de bedrock com observador conhecida) e conferir no cliente oficial em um jogador
  que ela quebra bedrock. Passar as coordenadas/blocos ou o schematic.
- [ ] **Step 2:** `bedrock-pistao.sh`: montar com `/setblock`/`/fill` sobre bedrock em
  `0 120 0`, disparar com um `setblock` de bloco de redstone, esperar e conferir:
  - `AJUSTE="s/^vanilla_piston_block_events = .*/vanilla_piston_block_events = true/" servidor` → `confere "bedrock some" nao bloco "0 120 0" minecraft:bedrock`
  - o mesmo com moldura do portal do End (`minecraft:end_portal_frame`) e `minecraft:end_gateway`
  - `AJUSTE="s/^vanilla_piston_block_events = .*/vanilla_piston_block_events = false/" servidor` → `confere "desligado: bedrock fica" bloco "0 120 0" minecraft:bedrock`
- [ ] **Step 3:** `pistao-comum.sh`, com a chave ligada e desligada: pistão estende e empurra pedra
  (`bloco` na nova posição), recolhe; pistão grudento puxa; pulso de 1 tick no grudento solta o
  bloco (Java: o bloco fica na frente). Resultados iguais nas duas.
- [ ] **Step 4:** rodar os dois com `PUMPKIN_BIN=~/pumpkin-antes`: `bedrock-pistao` falha no caso
  ligado; `pistao-comum` passa.
- [ ] **Step 5:** rodar com `PUMPKIN_BIN=~/pumpkin-depois`: os dois passam; e `tests/bots/todos.sh`
  sem regressão (anotar os que já falhavam antes).

### Task 8: Lag, conferência manual e registro

**Files:**
- Modify: `pumpkin-patch/README.md`

- [ ] **Step 1:** `/perfil` no lab com uma farm de pistões (relógio com 20 pistões) com o binário
  antes e depois, chave ligada; anotar ms de tick das duas.
- [ ] **Step 2 (Rafael):** conferir no lab a montagem manual (alavanca + TNT) e a automática, e que
  a mesma montagem manual no cliente oficial se comporta igual.
- [ ] **Step 3:** `pumpkin-patch/README.md`: o que o patch faz, a chave e o padrão, os pontos a
  proteger antes de ligar, testes, medição do `/perfil` e sha256 do binário novo.
- [ ] **Step 4:** checagens finais: `cargo test --workspace` em `plugins/` (não deveria mudar),
  `git diff` sem segredo/IP; recomendar os commits e sugerir `/codex:review`. Site só quando a
  equipe ligar (perguntar na PR).
