# Contexto Técnico: Plugin `claims` (Referência para Manutenção)

Este documento descreve a arquitetura, invariantes de plataforma, regras anti-exploit e orçamentos de desempenho do plugin `claims` em `plugins/claims/` (compilado para `wasm32-wasip2` no Pumpkin 0.2.2).

---

## 1. Mapa de arquivos

- `plugins/claims/src/land.rs` — lógica pura (sem API do Pumpkin), testável via `cargo test -p claims`:
  - `Config` (`view_radius = 16` clamp `8..=48`, `adjacent_margin = 4` clamp `1..=48`, `center_markers = false`, `claim_lines = true`, `border_always = false`, `pacifico_faixa = 16`; as linhas de vidro vêm ligadas no código, mesmo com um `config.toml` antigo que não fala delas; `claim-lines = false` é a chave de emergência: nenhuma linha, prévia ou marcador é desenhado; não há mais partículas).
  - `Line`, `Cell`, `line_cell` (desenho de cada relação contado a partir do canto), `square_around` (tamanho digitado em `/claim criar <n>`), `safe_for_border`, `menu_text` (menu do `/claim`), `max_fits_text` / `max_blocked_text` (textos do `/claim max`); `[[rótulo|/comando|explicação]]` vira botão em `commands::rich`.
  - `Pacifico` e `Book::pacifico_em` (clan pacífico, issue #103).
  - `Ledger` (`accrued`, `bonus`, `last_tool: u64` para cooldown persistente do `/claim pa`).
  - `Book::preview_create`, `Book::preview_resize`, `Book::max_square_radius` (retorna `blocking_claim`), `Book::nearby_indices` / `Book::nearby` (índice `HashMap<String, HashMap<(i32, i32), Vec<usize>>>` sem alocação de chave por busca), `Book::visible_claim_indices` / `Book::visible_claims` (busca adjacentes pelas faixas de chunks da borda do terreno atual, funcionando para terrenos >32 blocos) e `Book::version` para invalidação de cache.
  - `outline_rect(x1, z1, x2, z2, step, center, max_dist, cap)` — algoritmo `O(perímetro visível)` com janela `[centro ± max_dist]`.
- `plugins/claims/src/plugin/mod.rs` — `Claims` (`Plugin`), `STATE: Mutex<Option<State>>`, `Session` (inclui `radar_on` do `/claim ver` e cache `last_max_sq`), `State` (`ticks`, `secs`), scheduler a cada 10 ticks (0,5 s), helpers compartilhados (`try_lock`, `problem`, `short_problem`, `clan_tag`, `same_clan`, etc.).
- `plugins/claims/src/plugin/tool.rs` — criação e detecção da Pá de Terreno (`claim_shovel`, `is_exclusive_shovel`, `holding_exclusive_shovel`, `offhand_exclusive_shovel`, `has_exclusive_shovel`) e `tool_click` (com revalidação de existência, dimensão e posse no resize).
- `plugins/claims/src/plugin/visual.rs` — `Relation` (`Mine`, `Clan`, `Trusted`, `Other`, usando `direct_level_of` para não confundir `/trust public` com amigo e exibindo `[Admin]` à parte no modo `ignoreclaims`), `inspect_claim_fields`, `format_claim_bar`, `show` (fixa um terreno por 20 s; quem desenha é o `on_tick`), `on_tick`. Linhas de vidro: `BORDER_LINES`, `border_rect` (calcula as posições), `column` / `scan_column` (altura do chão, com memória), `ground_touched` / `ground_recheck` (a coluna onde um jogador mexeu é olhada de novo), `check_ground` (confere o chão em rodízio), `sync_center_marks` (envia só o que mudou), `touch_border` / `resend_border` (a linha volta depois de um clique). Não há partículas: o plugin não chama `spawn_particles`.
- `plugins/claims/src/plugin/commands.rs` — `run`, `Cmd` e `register` (árvore Brigadier com `CommandNode::literal`).
- `plugins/claims/src/plugin/events.rs` — `may` (fail-closed), `negar_pacifico`, `pacificos_tick`, `border_blocks_dig`, `OnBreak`, `OnPlace`, `OnInteract`, `OnDrop`, `OnInventoryClick`, `OnRespawn`, `OnWorldChange`, `OnHit`, `OnLaunch`, `OnUseEntity`, `OnFeed`, `OnLeave`, `register`.
- `server/plugins/data/claims/config.toml` — espelho da configuração do servidor.

As regras de jogo, com todos os números, estão em `docs/terrenos-visualizacao.md`, seção "Todas as regras". Mudou uma regra no código? Mude lá também.

---

## 2. Invariantes do Pumpkin 0.2.2 (críticos)

1. **API de plugins v0.1 (`pumpkin-plugin-api`):** thread única WASM. Nunca usar `.lock()` bloqueante; usar `try_lock()`. Em `may()`, se `try_lock()` retornar `None` (ex.: durante IPC com `clans`), **falhar fechado (`false`)** para não abrir brecha de proteção.
2. **Sem partículas:** as bordas já foram de partículas, e saíram: o cliente não as guarda, então tinham de ser mandadas de novo a cada 0,5 s para cada jogador. Não voltar a usar `spawn_particles` para as linhas. (Se um dia forem usadas para outra coisa: o patch 17 do Pumpkin descarta as que exigem dados extras, como `Dust` e `Block`.)
3. **Bug de `.suggest()` em console TTY:** chamar `.suggest(...)` em nós de comando faz o Pumpkin 0.2.2 entrar em pânico na thread readline do console. Usar apenas nós estáticos `CommandNode::literal(...)` + argumentos nomeados (`<tamanho>`, `<jogador>`).
4. **Pacotes visuais por jogador:** os blocos das linhas (`send_block_change`) são só de quem olha: o mundo não muda. O cliente descarta os que caem em chunk que ele ainda não tem, por isso tudo é reenviado 2 s depois de entrar ou teleportar (`Session::resend_at`), e limpo em `on_unload`.

---

## 3. Contratos de segurança e anti-exploit

### Pá de Terreno (`/claim pa`)
- Identificada por `minecraft:golden_shovel` + `stack.has_custom_data("claims", "tool")`.
- Componentes: `DataComponent::Unbreakable`, `DataComponent::EnchantmentGlintOverride = [1]`, nome `&6&lPa de Terreno` e lore.
- **Anti-farm de ouro / anti-duplicação:**
  - `has_exclusive_shovel` checa slots `0..36` e `Hand::Left` (mão secundária).
  - `OnDrop` (`PlayerDropItemEvent`) cancela o drop da pá na mão principal e apaga a pá: nenhum item chega a nascer no chão.
  - `OnInventoryClick` (`InventoryClickEvent`): `ClickType::Drop | ClickType::ControlDrop` sobre a pá cancela e apaga. Com a pá no cursor e `raw_slot == -999`, o clique segue (um plugin não consegue limpar o cursor) e `remove_thrown_shovel` remove, no tick seguinte, o primeiro item novo perto do jogador. Qualquer outro clique com a pá é cancelado quando `e.window_type.is_some()` ou na grade 2×2 (`raw_slot in 0..=4`).
  - `OnUseEntity`: com a pá na mão secundária e a principal vazia, moldura, suporte de armadura e allay (`land::takes_items`) não recebem a pá.
  - `OnDeath` (`PlayerDeathEvent`, prioridade `Normal`) remove a pá antes do `graves` (`Lowest`) se `keepInventory` estiver desligado.
  - `Ledger::last_tool` aplica cooldown persistente de **5 s** (`TOOL_SECS`) por jogador.
- **Comandos antigos** (`/trust`, `/abandonclaim`, `/claimslist`...): não são registrados, então não saem no `/help` nem no Tab. `OnOldCommand` (`PlayerCommandSendEvent`, `Lowest`) troca o texto por `claims <comando>` (`land::old_command`), e eles continuam valendo para quem digita.
- **Isolamento de uso:**
  - `OnBreak`: cancela quebra de bloco com a pá.
  - `OnHit`: cancela dano com a pá antes da verificação de PvP/entidades.
  - `OnUseEntity`: cancela interação com entidades com a pá.
  - `OnInteract`: bloqueia ações vanilla da pá na mão principal (`main_ex`). Na mão secundária (`off_ex && !main_ex`) a pá não faz nada, e isso só importa nos blocos que uma pá muda (`land::shovel_changes`: terra, grama, fogueira). O Pumpkin dispara um `PlayerInteractEvent` por mão e não diz qual: com a mão principal vazia, ou onde o jogador não pode construir, o clique é cancelado; com um item na mão principal ele passa (pode ser um bloco sendo colocado) e `undo_offhand_shovel` devolve o bloco 2 ticks depois, no mundo do clique (o jogador pode ter trocado), se a pá abriu caminho ou apagou a fogueira. Mineração, comida, baús e portas com outros itens não mudam.
  - `OnInventoryClick`: a tecla `F` sobre um slot chega como `hotbar_button == 40` (troca com a mão secundária) e conta como toque na pá quando ela está na mão secundária.
  - `OnInventoryClick` + `remove_thrown_shovel`: a API não deixa esvaziar o cursor nem ler o item de uma entidade, então a pá arrastada para fora da janela cai e some no tick seguinte. `land::thrown_from` desfaz o voo (gravidade 0,04 e arrasto 0,98 por tick, do `ItemEntity::tick`) e só aceita o item que saiu do ponto exato da mão. Nunca escolher por proximidade ou por ser o mais novo: isso apagava item de outro jogador (`tests/bots/claims-pa-arrasto.sh`). O início de um arrasto dentro da janela chega igual (slot -999, clique esquerdo), mas não joga nada: se o clique seguinte ainda tem a pá no cursor, a espera é esquecida. Se o Pumpkin mudar essa física, o teste acusa: a pá passa a ficar no chão.
  - **Não usar `EntitySpawnEvent` para isso:** medido em 20/12, custa cerca de 0,2 ms por item que nasce em qualquer lugar do servidor (40 rodadas de 1.024 itens: 65 s sem ele, 74 s com ele).
- **Proteção e mão secundária:** `OnInteract` lê as duas mãos (`held` e `held_off`): balde, enxada, machado, pá, isqueiro etc. na mão secundária exigem a mesma permissão que na principal. O balde depende só dessa checagem, porque o Pumpkin ignora o cancelamento de `PlayerBucketEmptyEvent`.
- **Clã na proteção:** `clan_tag` guarda a resposta do `clans`. O desenho (`CLAN_SHOWN_SECS`) e a permissão (`CLAN_TRUST_SECS`) aceitam até 30 s, como na `main`: cada pergunta é uma chamada ao `clans` feita com o estado do `claims` travado. Por isso quem acabou de entrar no clã pode ser barrado por até 30 s, e quem saiu pode construir por até 30 s. Um aviso do `clans` na hora da mudança resolveria isso sem perguntar mais vezes; não existe ainda.
- **Pá que cai sem evento:** fechar o inventário cheio com a pá no cursor dropa a pá sem avisar o plugin (`offer_or_drop_stack`), e a API não deixa ler o item de uma entidade no chão. Um funil pode levá-la: `OnSmelt` (`FurnaceSmeltEvent`) e `OnCrafter` (`CrafterCraftEvent`) a apagam, sem pepita nem conserto (`tests/bots/claims-pa-fornalha.sh`). A sacola ainda a aceita.
- **Clique do mouse com outros plugins:** o host do Pumpkin só entrega `clicked_item` e `cursor` ao primeiro plugin que escuta o `InventoryClickEvent`; os outros recebem `None`. `shovel_in_click` confere o inventário (`land::inventory_slot`) e guarda em `ON_MOUSE` quem está com a pá no mouse. Teste a pá sempre com outro plugin ligado (`servidor claims basics`).

### Outros guardas
- `tool_click` (resize): revalida existência do terreno, `cl.dim == dim` e `cl.owner == k || ignoring`.
- `/claim cancelar`: executa `first.take().is_some()` e `resize.take().is_some()` sem curto-circuito.
- `OnLaunch` (`arrows` map cap 4096): remove expirados e, se ainda cheio, remove a entrada com menor `until` antes de inserir.

---

## 4. Orçamentos de desempenho (anti-lag)

- **`on_tick` (2 Hz / 10 ticks):**
  - Visualização por proximidade roda **somente** quando `holding_exclusive_shovel(p)` ou `/claim ver` (`session.radar_on`) está ativo (o graveto só diz o dono, sem linha; `show` acende por 20 s só por comando: `/claim criar`, `/claim confirmar`, `/claim info` e os vizinhos do `/claim max`).
  - Mostra apenas o terreno atual + até 4 vizinhos adjacentes dentro de `adjacent_margin` (4 blocos), ou em área livre até 4 terrenos próximos dentro de `view_radius` (16 blocos), via `Book::visible_claim_indices` (sem clonar `Claim`/`BTreeMap`).
  - **Só trabalha quando algo muda:** de cada jogador guarda-se um resumo (`Session::drawn`) de tudo de que as linhas dele dependem: mundo, pá na mão, `/claim ver`, os terrenos que ele vê e o tamanho deles, prévia, saldo (com prévia da pá), terrenos fixados. Enquanto o resumo é o mesmo, o jogador é pulado. A posição só entra se a distância corta alguma linha: um terreno inteiro à vista é igual de qualquer lugar dele. A relação (seu, clã, amigo) fica em `Session::relations`. Não há redesenho periódico.
  - `max_square_radius` na HUD ao caminhar em área livre é recalculado no máximo a cada 1 s (`full_second`) ou quando `dim`, saldo ou `book.version` mudam.
  - **Disjuntor:** o desenho de todos os jogadores juntos para quando passa de `TICK_BUDGET_US` (8 ms). Quem não coube fica para o tick seguinte, que começa por ele (`State::draw_from`). O que já está na tela continua.
  - `center_markers = false` (padrão): não gasta nada com o marcador do centro. Quando ativado (`true`), usa concreto colorido e guarda anti-desync (`reset_center_at` + `suppressed_centers`).
  - Action bar (`send_hud` e enter/leave): só envia e atualiza `last_claim` se `now >= last_deny_at + 2`.
  - Linhas de vidro (`claim_lines = true`): terreno atual e prévia do `/claim max` até `(view_distance - 1) * 16` blocos (máximo 128), vizinhos até `NEAR_DIST = 32`, com teto de `MAX_BORDER_BLOCKS = 2048` por jogador. Só mudanças são enviadas.
  - **Chão sempre atualizado:** cada jogador guarda o chão com que a linha dele foi desenhada (`Session::cols`). A cada tick, `check_ground` olha de novo as próximas colunas de quem está parado (até `TICK_CHECKS = 2048` para todos juntos e `PLAYER_CHECKS = 64` por jogador) e redesenha na hora se algo mudou: é o que pega pistão, água e explosão, que não avisam. Uma borda de 800 blocos é percorrida em uns 7 s, e em uns 20 s com 100 jogadores. Quando é um jogador que quebra ou coloca um bloco na borda (`ground_touched`), a coluna é olhada `GROUND_RECHECK_MS` depois e só quem tem linha nela é redesenhado.
  - **Memória do chão (`border_y_cache`):** a altura de cada coluna vale de 10 a 25 s para todos os jogadores. Com `GROUND_COLUMNS` colunas guardadas sai o que venceu e, se não bastar, metade. Nunca tudo.
  - **Medição:** com `RUST_LOG=debug`, uma linha a cada 10 s: `linhas em 10 s: jogadores= com_linha= media_us= pior_us= colunas= enviados= memoria_apagada= desenhados= atrasados=`. `desenhados` conta quantas vezes a lista de um jogador foi refeita, e `atrasados`, quantas vezes um jogador (com ou sem linha ligada) ficou para o tick seguinte por causa do `TICK_BUDGET_US`. O `tests/bots/claims-carga.sh` lê essa linha, e o `tools/claims_carga.py` monta a tabela e o gráfico.
- **Comandos e cliques:**
  - Cooldown global de **200 ms** por jogador (`session.last_click_ms`) em `OnInteract` para pá/graveto.
  - `/claim max`: cooldown de **2 s** por jogador (`session.last_max_at`), prévia válida por 60 s (`PENDING_SECS`), limitado a **3 terrenos** (incluindo o vizinho que limita `blocking_claim` se estiver fora de `view_radius`) fixados com `show`.

---

## 5. Registro de decisões de desempenho (para revisão de FPS)

1. **`adjacent_margin = 4` (em vez de 16 ou raio aberto de 12 terrenos):** reduz o conjunto visível em vilas densas para o terreno atual e vizinhos praticamente encostados, mantendo o orçamento concentrado nas divisas reais.
2. **`center_markers = false` como padrão:** evita as consultas de bloco e altura e os pacotes do marcador do centro na thread única WASM (as das linhas de vidro continuam), mantendo o recurso configurável (concreto colorido) sem perda de código.
3. **Trabalho proporcional ao que mudou, não aos jogadores:** quem está em dia é pulado, e o chão é conferido em rodízio com um teto por tick para todos juntos. Antes, cada jogador com a linha ligada era redesenhado a cada 0,5 s, e a memória de 8.192 colunas era apagada toda vez que enchia. O(log N) não ajuda aqui: só se sabe quem andou perguntando a posição de cada jogador, que é a parte O(N) que sobra, e é barata.
4. **Disjuntor por tick e chave de emergência:** `TICK_BUDGET_US` limita o pior caso (logo depois de um reinício, quando nenhum chão é conhecido). O desenho seguinte começa por quem ficou de fora, guardado pela chave do jogador (`land::start_turn`), porque a lista muda quando alguém entra, sai ou troca de mundo. E `claim-lines = false` desliga todos os desenhos sem reiniciar.

---

## 6. Build, testes e deploy

```bash
cd plugins
cargo test -p claims
cargo build --release --target wasm32-wasip2 -p claims
```

Artefato gerado: `plugins/target/wasm32-wasip2/release/claims.wasm`.
Antes de subir em produção: atualizar `plugins-patch/claims-0.10.1-minevates.wasm` e seu `sha256` em `server/plugins/PLUGINS.txt` e `plugins-patch/LEIA-ANTES-DE-ATUALIZAR.md`.
