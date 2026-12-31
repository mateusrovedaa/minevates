# Quebrar bedrock com pistão e TNT (issue #200) — design

## Intenção
Fazer a quebra de bedrock (e de moldura/bloco do portal do End e end gateway) com pistão e TNT
funcionar como no Java oficial, para as farms do teto do Nether e a de wither rose (zohael e clã).
Nem mais nem menos que o Java: o que funciona no oficial funciona aqui; o que não funciona lá,
não funciona aqui.

## Como o Java faz (o que precisamos reproduzir)
1. Pistão perde a energia → `checkIfExtend` põe um evento de bloco "recolher" na fila
   (`level.blockEvent(pos, bloco, tipo, direção)`); nada se move ainda.
2. A fila de eventos (`runBlockEvents`) roda dentro do tick do mundo **depois** dos pacotes dos
   jogadores e dos ticks agendados (observador, repetidor) e **antes** das entidades (TNT). Ela
   repete até esvaziar (eventos criados durante a fila rodam no mesmo tick) e não aceita dois
   eventos iguais (é um conjunto).
3. Ao rodar, o evento só é entregue se o bloco na posição ainda for **o mesmo tipo** guardado no
   evento (pistão ou pistão grudento); a orientação não é conferida.
4. O pistão que recebe "recolher" sem energia vira bloco em movimento e apaga o bloco à frente
   **da sua própria direção atual**, sem olhar dureza. É isso que remove a bedrock quando o
   pistão original foi destruído pela TNT e outro, virado para outro lado, ocupou o lugar.

## O que o Pumpkin faz hoje
- `World::flush_synced_block_events` roda no **começo** do `World::tick`, antes dos pacotes e do
  `tick_chunks`: um evento criado pela explosão no tick N roda no N+1 antes de qualquer pistão
  novo chegar. Esse é o motivo principal de não funcionar.
- `BlockEvent` não guarda o bloco; o evento vai para o que estiver na posição.
- Não há deduplicação nem repetição até esvaziar.
- `try_move` tem `TODO: more stuff...` no teste do tipo 2 (Java:
  `progress < 0.5 || gameTime == lastTicked || isHandlingTick`).
- O passo 4 já está certo (`handle_synced_block_event` apaga `pos + facing atual`).

## Abordagens
- **A (escolhida):** fila separada para eventos de pistão, na fase do Java, só com a chave ligada.
  Outros blocos inalterados; chave desligada = comportamento atual byte a byte.
- B: só guardar o bloco e completar o TODO, sem mudar a ordem. Descartada: não resolve a ordem,
  a quebra continua impossível.
- C: mover a fila inteira para a fase do Java. Descartada pelo Rafael: mexe em baú, bloco
  musical, sino etc. e aumenta o risco para contraptions que já funcionam.

## Design (A)
- **Patch novo** em `pumpkin-patch/` (próximo número livre na hora do PR; conferir os PRs abertos
  que reservam números), sobre o `5a392a8e4` com a série atual, com `// MINEVATES PATCH:`
  dizendo que segue `ServerLevel.blockEvent`/`runBlockEvents`/`doBlockEvent` e
  `PistonBaseBlock.checkIfExtend` do jogo oficial.
- **Chave** `[world] vanilla_piston_block_events` (nome final no patch), lida só ao ligar,
  padrão `false` no código. Documentada no `server/pumpkin.toml` com `false`. A equipe liga no
  painel depois de proteger os pontos.
- **Com a chave ligada:**
  - `add_synced_block_event` de pistão/pistão grudento vai para uma fila própria que guarda o
    bloco e ignora evento idêntico já na fila.
  - Essa fila roda logo depois de `tick_chunks` (ticks agendados) e antes dos jogadores/entidades,
    repetindo até esvaziar; cada evento só é entregue se o bloco na posição for o guardado.
    Duas exceções deixam eventos na fila para o tick seguinte: o limite de 65 536 entregas por
    tick e o evento de um chunk descarregado, que espera o chunk voltar.
  - `try_move` completa a condição do tipo 2 como no Java (o que for possível com o que o
    `PistonBlockEntity` guarda; se faltar o "último tick", adicionar o campo).
- **Com a chave desligada:** caminho atual, sem nenhuma checagem nova.
- **Lag:** nada por tick por pistão; a fila extra só custa quando há evento de pistão. Medir com
  `/perfil` antes e depois numa farm de pistões.
- **Proteção (princípio 7):** fora deste PR. O evento de recolher continua disparando o
  `BlockPistonRetractEvent` para plugins; terreno/regiões já bloqueiam pistão e explosão (#89).
  A equipe protege portal da fortaleza, ilha principal do End e spawn antes de ligar.

## Testes
- **Bots** (`tests/bots/`), binário com o patch e a chave ligada no lab:
  - `bedrock-pistao.sh`: montagem automática (pistão novo empurrado para o lugar do destruído,
    TNT por `/summon` com pavio fixo, tudo por `/setblock`, determinístico) → bedrock some.
    Falha no binário antigo, passa no novo.
  - `pistao-comum.sh`: pistão e pistão grudento comuns (estender, recolher, puxar bloco, pulso
    curto que solta o bloco) iguais com a chave ligada e desligada.
  - Com a chave desligada, a montagem de bedrock não quebra nada.
- **Manual:** a montagem manual conhecida (alavanca + TNT, pistão posto pelo jogador) e a
  automática conferidas no cliente oficial em um jogador e no lab.
- **Unidade:** a deduplicação/conferência do bloco, se ficar numa função pura.

## Fora do escopo
- Fila de eventos dos outros blocos; proteção das regiões; ligar a chave no painel; portar para
  o Pumpkin 26.4.1 (PRs #173/#174).

## Registro
- `pumpkin-patch/README.md` (o que o patch faz, chave, sha256 do binário novo).
- `site/index.html` (texto e Novidades) só quando a equipe ligar no painel — perguntar na PR.
