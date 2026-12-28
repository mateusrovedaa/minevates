# Performance do tick: o que os servidores Java fazem e o que dá para trazer ao Pumpkin

Pesquisa de 15/12/2026. Situação: 6 a 8 jogadores espalhados, tick médio em ~70 ms (alvo 50), constante e sem picos, ~5.700 chunks carregados, `view_distance = 10` e `simulation_distance = 10`. Hipótese: custo de simular o mundo (chunks ativos, entidades, block entities), não geração de terreno.

O código do Pumpkin citado aqui é o commit `5a392a8e4` (o do nosso binário, ver `pumpkin-patch/README.md`); os links apontam para ele. Onde o `master` de hoje (`ed57661`) muda algo, está dito.

## Resumo, em ordem de prioridade para o nosso caso

1. **Medir por fase antes de mexer.** O Pumpkin já escreve um log "Slow Tick" com o tempo de pacotes, chunks, jogadores, entidades e block entities, mas em nível `debug`. Ligar só esse alvo (`RUST_LOG=info,pumpkin_core::world=debug`) no próximo reinício diz em qual fase estão os 70 ms, sem recompilar. Para o detalhe por função, `perf` do Linux faz o papel do Spark. Depois, um `/perfil` nosso (seção 1).
2. **Destravar o tick paralelo de entidades.** O Pumpkin divide as entidades em "ilhas" e roda as ilhas em paralelo, mas desliga isso inteiro se algum plugin escuta `EntityBreedEvent` (entre outros), e o nosso `claims` escuta (limite de cruzamento). Também desliga se houver um único minecart comum ou uma entidade montada em outra nos chunks ativos. Hoje as entidades provavelmente tickam em série. Trocar o gatilho do limite de cruzamento no `claims` custa pouco e não muda nada no jogo (seção 2).
3. **Baixar só a `simulation_distance` (manter `view_distance = 10`).** É o mecanismo do próprio vanilla para isso: o jogador continua vendo 10 chunks, mas só os mais perto simulam. De 10 para 6, cada jogador ativa 169 chunks em vez de 441 (−62%). Efeito colateral: farms e mobs longe do jogador param (seção 3).
4. **Activation range (Spigot) e DAB (Pufferfish).** As duas técnicas que mais pesam nos servidores Java para "muitos mobs espalhados": entidades longe do jogador tickam menos. Não existe nada parecido no Pumpkin; dá para fazer um patch, de dificuldade média, e é o maior ganho em código (seções 4 e 5).
5. **Trazer os PRs de performance abertos no Pumpkin** (#4905, #4715, #4638): têm números publicados (−20% em 1.500 animais, −68% em itens e orbs parados) e são código pronto para aplicar como patch (seção 13).
6. **Block entities:** só percorrer as que realmente tickam e deixar dormir fornalha e funil parados (ideia do Lithium, sem mudar o jogo) (seção 8).
7. **Ajustes de spawn e despawn** (despawn ranges, `entity-lifespan` do Purpur, limite de entidades salvas por chunk): ganho menor, mexem no jogo, só se a medição apontar entidades (seções 6 e 7).
8. **Não vale para nós agora:** Folia (o Pumpkin já paraleliza dentro do tick), redstone alternativo, chunk system do Paper e otimização de explosões (o Pumpkin já tem as equivalentes ou o custo não está aí) (seções 9 a 12).

---

## Como o tick do Pumpkin funciona hoje (para situar as técnicas)

`World::tick` ([world/mod.rs#L1907](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/mod.rs#L1907)) roda as fases nesta ordem, e os mundos (overworld, nether, end) rodam em paralelo entre si (`Server::tick_worlds`, `worlds.par_iter()`):

| Fase | Paralela? | O que faz |
|---|---|---|
| Pacotes dos jogadores | sim (rayon) | processa o que chegou de cada cliente |
| `update_active_chunks` | não | recalcula o quadrado de `simulation_distance` em volta de cada jogador ([active_chunks.rs](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/active_chunks.rs)) |
| `tick_chunks` | em parte | ticks agendados de bloco e fluido e random ticks em paralelo; clima por chunk, spawn natural e spawners especiais em série ([mod.rs#L2542](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/mod.rs#L2542)) |
| Jogadores | sim, menos empurrões e toque em entidades | `player.tick`, depois `push_entities` e `touch_entities` em série |
| Entidades | em ilhas paralelas, **ou em série** (seção 2) | só entidades em chunks ativos |
| Tracker de entidades | sim | quem vê quem, pacotes de movimento |
| Block entities | sim (lotes de 16) | **todas** as block entities dos chunks ativos, inclusive baús e placas que não fazem nada |

Com `simulation_distance = 10`, cada jogador ativa um quadrado 21×21 = 441 chunks. Oito jogadores espalhados dão até ~3.500 chunks ativos; os ~5.700 carregados incluem a borda de `view_distance`, que não tickam (exceto o que já está na lista de entidades ou block entities).

O tick é uma sequência de fases paralelas com trechos em série entre elas. Com tick constante e sem picos, o que domina é o trecho em série mais longo, ou a fase paralela com mais trabalho. Por isso a medição por fase vem primeiro.

---

## 1. Medição: Spark, Timings e um `/perfil` para o Pumpkin

**O que os servidores Java usam.**
- **Timings (Paper/Spigot):** instrumentação. O código marca início e fim de cada área conhecida (cada tipo de entidade, cada listener de plugin) e soma o tempo. O Paper desligou por padrão no 1.21 e virou no-op no 1.21.3; foi substituído pelo Spark, que vem embutido no Paper desde o 1.21. A razão, nas palavras da documentação do Spark: o Timings só mede as áreas que alguém definiu à mão e "não diz qual parte do processamento é lenta"; o Spark grava tudo.
- **Spark:** profiler por amostragem. A cada 4 ms (padrão, `--interval`) tira uma foto da pilha de chamadas das threads e conta onde o tempo foi; o servidor roda quase em velocidade normal. No Linux e macOS usa o async-profiler, que não sofre o viés de safepoint do sampler Java. Comandos que importam para nós:
  - `/spark profiler --timeout 60 --only-ticks-over 55`: só guarda amostras de ticks que passaram de 55 ms;
  - `/spark tps` e `/spark health`: TPS, MSPT (média, mediana, p95), CPU, memória, disco;
  - `/spark tickmonitor --threshold-tick 60`: avisa cada tick acima do limite.
  - O resultado abre num visualizador web com a árvore de chamadas.

**O que o Pumpkin já tem.**
- Log "Slow Tick" por fase, em `debug`, para todo tick acima de 50 ms ([mod.rs#L2229-L2243](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/mod.rs#L2229-L2243)): `Slow Tick [Xms]: Packets | Chunks | Players(n) | Entities(n) | Block Entities(n)`. O filtro de log aceita `RUST_LOG` (EnvFilter em `pumpkin-core/src/lib.rs`), então `RUST_LOG=info,pumpkin_core::world=debug` liga só esse log. Precisa de reinício para pegar a variável.
- `/perf` (PR #2958) e `/debug start|stop`: só medem TPS num intervalo ([server/perf_profiler.rs](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/server/perf_profiler.rs)). Não dizem onde o tempo vai.
- Média dos últimos 100 ticks (`update_tick_times`) e o `ServerTickEndEvent`, que o nosso plugin `monitor` já usa para `/spark tps` e `/spark spikes` (`plugins/monitor/src/stats.rs`).
- Feature `console-subscriber` (tokio-console), útil para tarefas assíncronas, não para o tick.
- Perfil de build `profiling` no `Cargo.toml` (release com símbolos de debug).

**Equivalente ao Spark para Rust.** O `perf` do Linux é o sampler. O binário release do Pumpkin sai com `strip = "debuginfo"`: os nomes das funções ficam, a informação de debug não. Então:
- `perf top -p <pid>` ou `perf record -F 250 -p <pid> -- sleep 60` funciona já no binário atual e mostra as funções mais caras (perfil plano, sem árvore, e funções inlined aparecem dentro de quem as chamou);
- para a árvore de chamadas (flamegraph), compilar com `--profile profiling` e usar `perf record --call-graph dwarf`, ou `cargo flamegraph`/`samply`. Num container do painel, o `perf` precisa de `perf_event_paranoid` baixo ou `CAP_PERFMON`/`SYS_ADMIN`, como diz a doc do async-profiler.

**Como seria o `/perfil` no Pumpkin.** Duas camadas, como o Spark:
1. *Barato, sempre ligado (o equivalente a `/spark health`):* guardar o tempo de cada fase do `World::tick` num anel de 1.200 ticks (1 minuto) por mundo, mais as contagens (chunks ativos, entidades tickadas, block entities, ilhas usadas ou motivo do modo em série). `/perfil` mostra média, p95 e máximo por fase e por mundo. É mudar o `debug!` que já existe para gravar num struct; patch pequeno (~150 linhas), dificuldade baixa.
2. *Detalhe sob demanda (o equivalente a `/spark profiler`):* spans do `tracing` nas fases e nos tipos de entidade, com um subscriber que só soma tempos enquanto um `/perfil iniciar 60` estiver rodando (abordagem do Timings, mas com custo zero desligado). A alternativa por amostragem dentro do processo (crate `pprof` com saída flamegraph em `/perfil cpu 30`) dá a árvore completa sem marcar o código, mas exige frame pointers ou símbolos e mexe com sinais; deixar para depois. Dificuldade média.

**Efeito no jogo:** nenhum.

---

## 2. Destravar o tick paralelo de entidades (específico do Pumpkin)

**O que é.** O Pumpkin tem uma técnica própria, sem equivalente nos servidores Java: as "entity islands" ([entity_islands.rs](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/entity_islands.rs)). Antes de tickar, calcula o alcance de cada entidade (o que ela pode ler e escrever no tick), agrupa as que podem se afetar em ilhas e roda as ilhas em paralelo, cada uma em ordem. O resultado é igual ao de tickar tudo em série. Com jogadores espalhados, as ilhas são naturalmente separadas, então é exatamente o nosso caso (é a ideia da Folia, mas dentro de um tick).

**Por que provavelmente está desligado para nós.** Em [mod.rs#L2003](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/mod.rs#L2003) e [entity_islands.rs#L140](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/entity_islands.rs#L140), o tick inteiro de entidades volta para série quando:
- algum plugin tem handler de `EntityTargetEvent`, `EntityBreedEvent`, `PigZombieAngerEvent`, `EntityToggleSitEvent`, `EntityBlockFormEvent`, `StriderTemperatureChangeEvent`, `VehicleUpdateEvent`, `EntityMountEvent` ou `VehicleEnterEvent`;
- **qualquer** entidade tickável é um minecart comum, um minecart de comando (com `command_blocks_work`) ou está montada em outra (mob em barco, jogador não conta porque não está nessa lista);
- a dificuldade é Peaceful e há mob hostil;
- a maior ilha tem mais de 3/4 das entidades (aí ele testa de novo a cada 20 ticks);
- há menos de 16 entidades.

O nosso `claims` registra `EntityBreedEvent` (limite de cruzamento, `OnBreed` em `plugins/claims/src/plugin/events.rs`; o `claims-0.10.1-minevates.wasm` em `plugins-patch/` contém o evento). Com isso, `plugins_observe_entity_ticks` é sempre verdadeiro e as entidades dos 8 jogadores tickam uma a uma numa thread só. Além disso, basta um minecart parado num trilho ou um mob num barco em qualquer canto ativo para dar o mesmo resultado.

**Quanto ganha.** Não há número publicado para "série vs. ilhas" num servidor como o nosso. O PR #4905 dá a ordem de grandeza do que a parte de entidades custa (1.500 animais: ~20 a 25 ms por tick em série num benchmark sem jogadores). O "Slow Tick" (seção 1) diz quanto a fase Entities pesa no nosso caso; se for a maior parte dos 70 ms, isto é a primeira coisa a fazer.

**Efeito no jogo.** Nenhum, se o motivo do modo em série for removido sem mudar comportamento.

**Como trazer.**
- `claims`: trocar o gatilho do limite de cruzamento. Em vez de cancelar o nascimento no `EntityBreedEvent`, cancelar a alimentação (interação do jogador com o animal com o item de cruzamento) quando o curral estiver cheio. A interação roda no tick do jogador, fora do tick de entidades, e ainda dá para avisar o jogador na hora. Dificuldade baixa.
- Conferir os outros plugins (`pets`, `mobs`, `npcs` etc.) por handlers da lista acima.
- Para minecarts e mobs montados: patch no Pumpkin que, em vez de desligar tudo, junta numa ilha só (em série) as entidades com veículo e as que estão perto delas, e deixa o resto em paralelo. Dificuldade média; vale propor upstream.
- Incluir no `/perfil` o motivo de cada tick ter ido em série.

---

## 3. Simulation distance menor que view distance (vanilla)

**O que faz.** No vanilla, `view-distance` é o que o cliente recebe e desenha; `simulation-distance` é o quadrado de chunks onde entidades tickam (e, um chunk além, ticks de bloco e redstone). Fora disso, "nada se move nem muda" (wiki). Desde o 1.21.5 o vanilla dá random tick em todo chunk totalmente carregado; spawn natural e raio exigem jogador a até 8 chunks (128 blocos). O Pumpkin faz o mesmo: `ActiveChunkTracker` usa um quadrado de Chebyshev de raio `simulation_distance`, e entidades, block entities e random ticks só rodam nos chunks ativos.

**Quanto ganha.** Proporcional ao número de chunks ativos por jogador, `(2d+1)²`:

| `simulation_distance` | chunks por jogador | vs. 10 |
|---|---|---|
| 10 | 441 | — |
| 8 | 289 | −34% |
| 6 | 169 | −62% |
| 5 | 121 | −73% |

Random ticks, block entities e entidades caem quase na mesma proporção (o spawn natural já só ocorre a até 8 chunks).

**Efeito no jogo.** O jogador continua vendo 10 chunks. Mobs e animais além de 6 chunks (~96 blocos) ficam parados; plantações e farms longe do jogador não crescem; redstone longe para. Para quem está a 100+ blocos de uma farm, ela para. É o que todo servidor Java faz; o vanilla separou as duas distâncias no 1.18 justamente para isso.

**Como trazer.** Já existe: `simulation_distance` no `server/pumpkin.toml` (linhas 98 e 148, Java e Bedrock). Pede reinício. Dificuldade zero.

---

## 4. Entity activation range (Spigot, com melhorias do Paper)

**O que faz.** Divide as entidades por categoria e dá a cada uma um raio de "ativação" em volta dos jogadores. Fora do raio, a entidade não roda o tick completo (só um tick mínimo: idade, fogo, alguns contadores) e de tempos em tempos é "acordada" por alguns ticks. Padrões do `spigot.yml` (blocos): animais 32, monstros 32, raiders 64, misc 16 (itens etc.), aquáticos 16, aldeões 32, voadores 32. Acordar: animais a cada 1.200 ticks por 100 ticks (no máximo 4 por tick), monstros a cada 400, aldeões a cada 600, voadores a cada 200. `tick-inactive-villagers: true` mantém aldeões tickando fora do raio. Exceções que ficam sempre ativas: entidades em combate, com alvo, recém-atingidas, em movimento por pistão, projéteis, aldeões trabalhando (`villagers-work-immunity-after: 100`) ou em pânico.

**Quanto ganha.** Sem número oficial publicado. É a técnica responsável pela maior parte da diferença entre CraftBukkit e Spigot em servidores com muitos mobs; o ganho é proporcional à fração de entidades que ficam fora do raio. Com `simulation_distance = 10` (160 blocos) e raio 32, a maior parte das entidades de um jogador fica inativa.

**Efeito no jogo.** Não é vanilla: animais e monstros longe param de andar; farms automáticas que dependem de mobs longe do jogador (de ferro, de ovelha, cruzamento) ficam mais lentas; crescimento de filhotes fica mais lento longe do jogador. As exceções do Paper reduzem os casos quebrados.

**Como trazer.** Não existe no Pumpkin (nenhuma ocorrência de activation range no código). Patch em `World::tick` no filtro de `tickable` ([mod.rs, logo após `t_entities`](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/mod.rs#L1983)): calcular a distância ao jogador mais próximo (já há código parecido no `NaturalSpawner`), classificar pela categoria do `EntityType`, e para os inativos chamar um tick mínimo em vez de `tick_entity`. O ponto difícil é o "tick mínimo" e as exceções: cada mob tem estado (alvo, pânico, cavalgada) que precisa ser lido. Dificuldade média; é o maior ganho de código depois da seção 2. Com as ilhas funcionando, entidades inativas também deixam o planejamento das ilhas mais barato.

---

## 5. DAB, dynamic activation of brain (Pufferfish, herdado no Purpur)

**O que faz.** Em vez de liga/desliga, reduz a frequência de tick do cérebro/IA conforme a distância ao jogador: `freq = distância² / 2^activation-dist-mod`. Chaves: `dab.enabled`, `dab.start-distance` (perto disso nada muda), `dab.max-tick-freq` (teto: com 20, tica pelo menos uma vez por segundo), `dab.activation-dist-mod` (padrão 8; servidores grandes usam 7, a doc diz nunca abaixo de 6), `dab.blacklisted-entities`. Reduz o tick de cérebro de aldeões, axolotes, hoglins, piglins zumbis e cabras, e o goal selector de todos os mobs. `inactive-goal-selector-disable` impede mobs inativos de escolher novos objetivos de pathfinding (a doc avisa que pode quebrar algumas farms).

**Quanto ganha.** A doc do Pufferfish não publica número. O README cita "melhor performance de entidades pulando trabalho inútil e com mudanças de comportamento quase imperceptíveis".

**Efeito no jogo.** Mobs longe reagem mais devagar (demoram a decidir para onde ir, a fugir, a procurar trabalho). Perto do jogador, nada muda.

**No Minevates.** Patch 0085 (`[world.dab]`, desligado por padrão): pula os dois `GoalSelector` e o `tick_brain` do mob longe, com exceções para luta, pânico, ferido, corda, montaria, raid, domesticado e chefes. Medição e chaves no `pumpkin-patch/README.md`.

**Como trazer.** Combina bem com a seção 4. No Pumpkin a IA passou por um rework (PR #4092, `entity/ai/brain` e `goal_selector`); o tick de cérebro e de goals é chamado dentro do tick do mob (`entity/mob/mod.rs`). O patch: guardar no mob um "próximo tick de IA" calculado pela distância ao jogador mais próximo e pular `goal_selector.tick` / `brain.tick` até lá. Movimento e física continuam todo tick. Dificuldade média.

---

## 6. Tick-rates de sensores e comportamentos (Paper) e lobotomia de aldeões (Purpur)

**O que faz.**
- Paper `tick-rates.sensor` e `tick-rates.behavior`: muda de quantos em quantos ticks um sensor ou comportamento de um tipo de entidade roda. Padrão: `villager.secondarypoisensor: 40`, `villager.validatenearbypoi: -1` (vanilla).
- Paper `tick-rates.container-update` (1), `grass-spread` (1), `mob-spawner` (1), `wet-farmland`/`dry-farmland` (1): intervalos de checagens de bloco.
- Purpur `villager.lobotomize.enabled` (+ `check-interval`, `wait-until-trade-locked`): aldeão preso (sem caminho para sair do bloco) perde a IA, mas continua negociando. Feito para salões de troca.

**Quanto ganha.** Sem número publicado. Aldeões são o mob mais caro do vanilla (cérebro com dezenas de sensores e varredura de POI); num salão de troca com 50 aldeões, é onde mais aparece.

**Efeito no jogo.** Sensores mais lentos: aldeões demoram mais a achar cama ou bloco de trabalho. Lobotomia: aldeão preso não reabastece trocas por conta própria em algumas versões (por isso o `wait-until-trade-locked`) e não reage a zumbis.

**Como trazer.** Só se a medição mostrar aldeões no topo. O PR #4905 já mexe nos sensores e na varredura de POI dos aldeões (`world/poi_scan.rs`), sem mudar o jogo; vem antes. Lobotomia: patch pequeno no tick do aldeão (checar a cada N ticks se ele consegue sair do bloco e, se não, pular o cérebro). Dificuldade baixa a média.

---

## 7. Spawn e despawn (Paper, Spigot, Purpur)

**O que faz.**
- Paper `entities.spawning.per-player-mob-spawns` (padrão `true`): o limite de mobs é por jogador, como no vanilla desde o 1.18. O Pumpkin já faz isso (`SpawnState.player_mob_counts` em [natural_spawner.rs](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/natural_spawner.rs)), e o nosso patch 0031 corrige a contagem.
- Spigot `mob-spawn-range` (8 chunks): raio onde o spawn natural tenta posições. O Pumpkin usa os 8 chunks / 128 blocos do vanilla.
- Paper `despawn-ranges` (soft/hard por categoria, horizontal e vertical): vanilla é 32 (aleatório) e 128 (instantâneo). Baixar o hard (ex.: 96 para monstros) tira mais rápido o que está longe. O Pumpkin usa `MobCategory.despawn_distance` ([mob/mod.rs#L1383](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/entity/mob/mod.rs#L1383)).
- Purpur `gameplay-mechanics.entity-lifespan`: mob que fica N ticks sem interação com jogador some (0 desliga).
- Paper `chunks.entity-per-chunk-save-limit`: limita quantas entidades de um tipo são salvas por chunk (ex.: flechas, orbs). Evita chunk que volta com milhares de itens.

**Quanto ganha.** Pouco no nosso caso: o limite de mobs já é por jogador. Ajuda contra acúmulo (farms de item, flechas no chão), que aparece como fase Entities crescendo ao longo do dia.

**Efeito no jogo.** Despawn mais agressivo tira mobs que o jogador ainda poderia ver; `entity-lifespan` pode sumir com mobs nomeados se não houver exceção.

**Como trazer.** Valores em `pumpkin-data` (gerado) ou uma config nova lida em `check_despawn`. Limite por chunk: no salvamento de entidades do chunk (o patch 0032 já mexe nessa área). Dificuldade baixa. Só fazer se a medição mostrar entidades se acumulando.

---

## 8. Block entities: funis, fornalhas e "dormir" (Spigot, Paper, Lithium)

**O que faz.**
- Spigot `hopper-transfer: 8`, `hopper-check: 1`, `hopper-amount: 1`: intervalos e quantidade dos funis (8/1/1 é vanilla; servidores sobem para 24+ para aliviar).
- Paper `hopper.cooldown-when-full: true`: funil cheio espera antes de tentar puxar de novo; `hopper.ignore-occluding-blocks`; `hopper.disable-move-event` (desliga o evento de plugin, quebra plugins de proteção).
- Lithium `mixin.world.block_entity_ticking.sleeping`: block entity que não tem o que fazer (fornalha sem combustível ou sem item, funil travado por redstone) sai da lista de tick até algo acordá-la (mudança no inventário ou no bloco). `mixin.block.hopper`: cache dos inventários vizinhos e notificação em vez de procurar todo tick. O Lithium se propõe a não mudar o comportamento vanilla.
- Pufferfish: "funis 30% mais rápidos" que o Paper.

**Quanto ganha.** 30% nos funis (Pufferfish, sem metodologia publicada). O ganho de "dormir" depende de quantas block entities ociosas existem; em bases com dezenas de fornalhas e funis parados, é a maior parte da fase.

**Situação no Pumpkin.** A fase de block entities copia para um `Vec` **todas** as block entities dos chunks ativos, inclusive as que não tickam (placas, camas, baús), e chama `tick()` em cada uma ([mod.rs#L2193](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/mod.rs#L2193)). O `tick` padrão é vazio (`block/entities/mod.rs`), mas cada uma custa um clone de `Arc` (operação atômica) e uma chamada virtual por tick. O vanilla só põe na lista de tick quem tem `BlockEntityTicker`.

**Efeito no jogo.** Lista de "quem tica" e dormir: nenhum. Funil mais lento: farms e máquinas de classificação mudam de ritmo.

**Como trazer.**
1. Manter por mundo uma lista só das block entities que tickam (o trait ganha `fn ticks(&self) -> bool`), atualizada ao carregar, criar e remover. Dificuldade baixa.
2. "Dormir" fornalha/defumador/alto-forno sem combustível ou sem item e funil travado, acordando em mudança de inventário ou bloco. Dificuldade média (precisa achar todos os pontos que acordam).
3. Só se a medição mostrar funis no topo: `hopper-transfer` configurável.

---

## 9. Redstone alternativo (Paper `misc.redstone-implementation`)

**O que faz.** Troca o algoritmo do pó de redstone: `EIGENCRAFT` ou `ALTERNATE_CURRENT`. O Alternate Current calcula a potência da rede inteira de uma vez e só manda atualização quando cada fio chega ao valor final.

**Quanto ganha.** README do Alternate Current: "contribuição de MSPT do pó de redstone até 20 vezes menor"; 24 atualizações de bloco e 6 de forma por mudança, contra 42 e até 22 no vanilla.

**Efeito no jogo.** A ordem das atualizações deixa de ser a do vanilla (deixa de depender da posição); máquinas que dependem dessa ordem podem mudar de comportamento.

**Como trazer.** O Pumpkin tem a redstone em `block/blocks/redstone` e um PR recente de paridade (#4995). Reescrever o fio é trabalho grande (dificuldade alta). Só se a medição mostrar redstone; com 6 a 8 jogadores em sobrevivência, improvável.

---

## 10. Explosões (Paper `optimize-explosions`)

**O que faz.** Guarda em cache as consultas de entidades e blocos durante uma explosão, em vez de recalcular em cada raio.

**Situação no Pumpkin.** Já tem o equivalente: PR #4714 (cache das leituras de bloco compartilhadas pelos raios e pelo cálculo de exposição) está no nosso binário. Explosão gera pico, não tick constante. Nada a fazer.

---

## 11. Alcance de rastreamento de entidades (Spigot `entity-tracking-range`)

**O que faz.** Distância em que o servidor manda uma entidade para o cliente: jogadores 128, animais 96, monstros 96, misc 96, display 128, outros 64 (padrões do `spigot.yml`); escalada por `entity-broadcast-range-percentage`.

**Quanto ganha.** Menos pacotes e menos pares jogador-entidade no tracker. Ajuda rede e a fase do tracker, pouco o resto.

**Efeito no jogo.** Mobs somem de vista mais perto.

**Situação no Pumpkin.** Usa o `client_tracking_range` do vanilla por tipo ([entity_tracker.rs](https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/entity_tracker.rs)). O PR #4773 (aberto) faz a porcentagem do vanilla funcionar; o #4638, onde ele se apoia, junta os pacotes do tick num lote por cliente (200 jogadores: de 29,7 ms para 11,6 ms no benchmark do autor). Com 8 jogadores, o ganho do #4638 deve ser pequeno.

---

## 12. Chunk system, IO e auto-save (Paper/Moonrise)

**O que faz.** O Paper reescreveu o sistema de chunks (hoje no Moonrise, que também traz o Starlight para luz): carga, geração e IO em threads separadas (`chunk-system.io-threads`, `worker-threads`), limites por jogador (`player-max-chunk-load-rate: 100`, `player-max-chunk-send-rate: 75`), `chunks.max-auto-save-chunks-per-tick: 24` para espalhar o auto-save, `chunks.delay-chunk-unloads-by: 10s`, `prevent-moving-into-unloaded-chunks`. O Moonrise afirma "tempos de tick mensuravelmente menores" sem número publicado.

**Situação no Pumpkin.** Geração e IO já são assíncronos (`chunk_system/schedule.rs`, pool de IO `chunk_io_threads`, PR #4827 no nosso binário). O auto-save roda numa tarefa à parte. Isso afeta picos e carregamento, não um tick constante de 70 ms. Pré-gerar o mundo (o plugin `pregen` e a issue existente) ataca a geração, que não é o gargalo aqui.

**Efeito no jogo.** Nenhum relevante.

**Como trazer.** Nada agora. Se a medição mostrar a fase de pacotes ou o `update_active_chunks` alto, revisitar.

---

## 13. PRs de performance abertos no Pumpkin

Código pronto, com testes, que dá para aplicar como patch no nosso build (ou esperar entrar no `master`):

| PR | O que faz | Número publicado |
|---|---|---|
| [#4905](https://github.com/Pumpkin-MC/Pumpkin/pull/4905) (depende do #4904) | índice O(1) de entidades, ilhas menores agrupadas, cache de alcance por worker, reuso do conjunto de chunks ativos, pathfinding sem alocação, varredura de POI dos aldeões, itens e orbs parados pulam física enquanto o terreno não muda, colisão de blocos mais barata, tracker com menos trabalho | 1.500 animais: 25,6 → 20,1 ms (−22%); 300 aldeões: 14,2 → 11,5 ms (−19%); 2.000 itens + 2.000 orbs parados: 17,8 → 5,7 ms (−68%) |
| [#4715](https://github.com/Pumpkin-MC/Pumpkin/pull/4715) | índice de entidades atualizado no lugar; uma cópia da lista por tick em vez de uma por spawn/remoção | spawn e remoção deixam de ser quadráticos (farms, drops, flechas) |
| [#4638](https://github.com/Pumpkin-MC/Pumpkin/pull/4638) | pacotes do tick num lote por cliente; movimento sai do tracker | 200 jogadores: 29,7 → 11,6 ms |
| [#4788](https://github.com/Pumpkin-MC/Pumpkin/pull/4788) | `malloc_trim` a cada 10 s no glibc | memória: ~36% do RSS era memória já liberada; não muda o tick |

Efeito no jogo: nenhum (todos visam paridade). Dificuldade: aplicar e resolver conflitos com nossos patches; o #4905 é grande.

---

## 14. Folia (multithreading por regiões)

**O que faz.** Divide os chunks carregados em regiões independentes; cada região tem seu próprio loop de tick a 20 TPS, em paralelo. Regiões vizinhas se fundem; uma região não cresce enquanto tica. Uma "região global" roda a 20 TPS com regras de jogo, hora, clima, borda e comandos do console.

**O que exige.** O README pede "idealmente pelo menos 16 núcleos (não threads)", diz que servidores que espalham jogadores (SMP, skyblock) ganham mais, e que "a Folia quebra muitos plugins": só carrega plugins marcados com `folia-supported: true`, e todo acesso a entidade ou chunk precisa ir pelo scheduler da região dona. Não há main thread.

**Para nós.** O Pumpkin já paraleliza dentro do tick (rayon em quase todas as fases, mundos em paralelo, ilhas de entidades). O ganho que a Folia traria para jogadores espalhados é o que as ilhas da seção 2 já dão, sem quebrar plugins. Regiões de verdade no Pumpkin seriam uma reescrita do `World` e de toda a API de plugins. Dificuldade muito alta; não vale.

---

## 15. Alocador de memória

O Pumpkin usa o malloc do sistema (sem `global_allocator`). O PR #4788 mediu que o glibc retém memória liberada e testou `MALLOC_ARENA_MAX=2` (−11% de memória, tick 16% mais lento). O autor descartou o mimalloc porque quebra plugins nativos (caixa alocada num alocador e liberada em outro); os nossos plugins são WASM, então o problema não se aplicaria a nós. Trocar o alocador pode reduzir o custo das muitas alocações por tick (os `Vec` de block entities, ticks e entidades recriados todo tick), mas sem número publicado para o tick. Teste barato depois da medição: compilar com `mimalloc` e comparar o "Slow Tick". Dificuldade baixa.

---

## Fontes

Spigot e Paper
- Referência do `spigot.yml` (Paper docs): https://docs.papermc.io/paper/reference/spigot-configuration/
- Referência da configuração por mundo do Paper: https://docs.papermc.io/paper/reference/world-configuration/
- Referência da configuração global do Paper: https://docs.papermc.io/paper/reference/global-configuration/
- Anúncio do Paper 1.21 (Timings desligado por padrão, Spark embutido): https://papermc.io/news/1-21
- Anúncio do Paper 1.21.3 (Timings vira no-op): https://papermc.io/news/1-21-3
- Profiling no Paper: https://docs.papermc.io/paper/profiling/

Purpur, Pufferfish, Folia, Moonrise, Lithium, Alternate Current
- Configuração do Purpur: https://purpurmc.org/docs/purpur/configuration/
- Configuração do Pufferfish (DAB etc.): https://docs.pufferfish.host/setup/pufferfish-fork-configuration/
- README do Pufferfish: https://github.com/pufferfish-gg/Pufferfish
- README da Folia: https://github.com/PaperMC/Folia
- Visão geral da arquitetura da Folia: https://docs.papermc.io/folia/reference/overview/
- Moonrise: https://github.com/Tuinity/Moonrise
- Opções do Lithium: https://github.com/CaffeineMC/lithium/blob/develop/lithium-fabric-mixin-config.md
- Alternate Current: https://github.com/SpaceWalkerRS/alternate-current

Vanilla
- Simulation distance: https://minecraft.wiki/w/Simulation_distance
- Tick (ordem do tick, random tick sem jogador perto desde o 1.21.5): https://minecraft.wiki/w/Tick
- Spawn de mobs (128 blocos, limite por jogador): https://minecraft.wiki/w/Mob_spawning

Spark
- Comandos: https://spark.lucko.me/docs/Command-Usage
- Spark vs. Timings: https://spark.lucko.me/docs/misc/spark-vs-others
- async-profiler no Spark: https://spark.lucko.me/docs/misc/Using-async-profiler

Pumpkin (commit `5a392a8e4`, o do nosso binário)
- Tick do mundo: https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/mod.rs
- Ilhas de entidades: https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/entity_islands.rs
- Chunks ativos: https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-core/src/world/active_chunks.rs
- Random ticks e ticks agendados (`get_tick_data`): https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-world/src/level.rs
- Config de mundo (`entity_islands`, `chunk_io_threads`): https://github.com/Pumpkin-MC/Pumpkin/blob/5a392a8e4845d4111f002f17dbb454a8b8cd23bd/crates/pumpkin-config/src/world.rs
- `/perf`: https://github.com/Pumpkin-MC/Pumpkin/pull/2958
- PRs de performance: https://github.com/Pumpkin-MC/Pumpkin/pull/4905, https://github.com/Pumpkin-MC/Pumpkin/pull/4715, https://github.com/Pumpkin-MC/Pumpkin/pull/4638, https://github.com/Pumpkin-MC/Pumpkin/pull/4773, https://github.com/Pumpkin-MC/Pumpkin/pull/4788, https://github.com/Pumpkin-MC/Pumpkin/pull/4714, https://github.com/Pumpkin-MC/Pumpkin/pull/4827
- Issue sobre métricas (OpenTelemetry, fechada): https://github.com/Pumpkin-MC/Pumpkin/issues/3921
