# Debate: o que o servidor deve comprar (`/sell`)

## Diagnóstico

Moeda entra por saldo inicial (100, uma vez), `/daily` (300 por semana na sequência), tempo jogado (50 na primeira hora e 10 a cada 30 min), `/sell`/venda na GUI, prêmios de `eventos` (o plugin está ativo; em geral 20--60 por prêmio) e intervenção de admin com `/eco give`. `jobs` e `quests` existem no código, mas não estão instalados/configurados; `/pay` apenas transfere.

As pias são compra na loja (93 itens; hoje só carvão, ouro e diamante têm `sell > 0`), homes, cor de nick, `/back` (30) e `/rtp` depois das três grátis (50). A loja de construção melhora a saída de dinheiro, mas é voluntária; sem taxa de market/clã, o risco de longo prazo é inflação, não falta de moeda.

## Implementação confirmada

Não há furo entre `/sell` e a GUI: ambos usam `PlayerData.sold`, o mesmo dia de Brasília e o mesmo limite de `worth.toml`. A GUI aceita apenas item simples; `/sell` e GUI recusam item com nome/encantamento. O botão só existe para item presente em `shop.toml` com `sell > 0`; item só em `worth.toml` funciona por `/sell`.

`/preco <item> vender` sincroniza o preço de `worth.toml` e `shop.toml` e impede `sell > buy` quando há item na loja. A política mais segura é mais forte: **`sell <= 20% de buy`**, sempre.

## Critério v2

Farms difíceis passam a poder render, mas em três condições: preço baixo, teto diário por item e teto total que não compre todo o catálogo em uma tarde. O limite é por jogador, não por IP; contas alternativas ainda multiplicam a renda e devem ser regra social/moderação até o Basics ter esse dado.

Ficam fora mesmo assim: ferro de golem, ouro de piglin, esmeralda de raid/aldeão, cana, bambu, cacto, abóbora, melancia, kelp, lã, honeycomb, quartz, netherite/sucata/`ancient_debris`, elytra, livros, totem e estrela do Nether. São fáceis de escalar, são progresso premium ou devem ter preço definido entre jogadores.

## Novo teto e relação com a loja

A tabela abaixo paga no máximo **1.348,80 pilas/dia por `/sell`** se alguém preencher *todos* os limites: 688 da mineração, 574,40 dos drops e 86,40 das plantações. É 96% acima do teto v1 de 688, mas exige várias farms/dimensões e não uma única farm AFK.

Em 28/12 entraram os drops dos spawners temporários (carne, creme de magma, pó de glowstone, açúcar, olho de aranha e cobre: +192/dia no teto) e o preço dos spawners caiu para 150 a 600 os 15 minutos. Antes, o servidor quase não comprava o que eles rendem e o spawner mais caro custava 2.500.

Com aproximadamente 240 por tempo jogado e 43/dia de média do `/daily`, o máximo teórico vai a cerca de 1.631 antes de eventos. Isso compra uma cor de nick (1.000) em um dia excepcional ou 4 homes iniciais (300 cada), mas não compra muitas stacks decorativas caras, uma home de 3.000 ou várias cores por dia. Na prática, poucos jogadores preencherão todas as categorias; se o saldo total subir duas semanas seguidas, reduzir primeiro os limites de drops, não diamante/ouro.

## Proposta final — `worth.toml`

Preço é por unidade; todo limite renova à meia-noite de Brasília. Os drops de farm têm valor diário baixo de propósito: uma farm ajuda com pilas, não vira a única atividade racional.

| Item id | Preço | Limite/dia | Máx./dia | Motivo |
| --- | ---: | ---: | ---: | --- |
| `minecraft:coal` | 1 | 128 | 128 | Mineração básica; teto cobre futura farm de wither skeleton. |
| `minecraft:diamond` | 30 | 8 | 240 | Minério valioso; mantém a renda atual. |
| `minecraft:gold_ingot` | 10 | 16 | 160 | Mantém a renda atual; ouro é automatizável. |
| `minecraft:lapis_lazuli` | 1.5 | 64 | 96 | Mineração/Fortune e trocas de aldeão, portanto com teto. |
| `minecraft:redstone` | 0.5 | 128 | 64 | Mineração, bruxa e aldeão; complemento barato. |
| `minecraft:gunpowder` | 0.5 | 64 | 32 | Creeper farm exige montagem; cap baixo. |
| `minecraft:bone` | 0.25 | 64 | 16 | Spawner/esqueleto é acessível; só renda residual. |
| `minecraft:string` | 0.5 | 64 | 32 | Spawner de aranha ou farm de mob; rendimento pequeno. |
| `minecraft:rotten_flesh` | 0.1 | 64 | 6.4 | Evita lixo sem premiar farm de zumbi. |
| `minecraft:ender_pearl` | 3 | 8 | 24 | Enderman/End é investimento maior; não vender pérola na loja. |
| `minecraft:blaze_rod` | 4 | 8 | 32 | Nether fortress/farm exige acesso e infraestrutura. |
| `minecraft:slime_ball` | 2 | 16 | 32 | Resolve slime chunks difíceis; a loja compra a 12, mantendo 16,7%. |
| `minecraft:phantom_membrane` | 4 | 8 | 32 | Requer noite/risco ou farm específica. |
| `minecraft:feather` | 0.25 | 64 | 16 | Galinha/mob farm: só complemento. |
| `minecraft:leather` | 0.5 | 32 | 16 | Criação ou mob farm, com cap pequeno. |
| `minecraft:ghast_tear` | 6 | 4 | 24 | Nether e drop raro; farm é cara. |
| `minecraft:shulker_shell` | 15 | 2 | 30 | End City existe; recompensa pequena sem destruir seu valor de mercado. |
| `minecraft:trident` | 20 | 1 | 20 | Drop raro de drowned; um por dia não sustenta farm sozinho. |
| `minecraft:turtle_scute` | 3 | 8 | 24 | Reprodução lenta; cap impede criação industrial. |
| `minecraft:wither_skeleton_skull` | 15 | 2 | 30 | Fortress/wither farm é investimento alto; teto preserva combate e mercado. |
| `minecraft:prismarine_shard` | 0.5 | 32 | 16 | Monumento/guardian farm é cara, mas muito produtiva. |
| `minecraft:beef` | 0.25 | 64 | 16 | Vaca de criação ou spawner; só renda residual. |
| `minecraft:magma_cream` | 2 | 32 | 64 | Spawner de cubo de magma ou Nether; o creme também sai de slime + pó de blaze. |
| `minecraft:glowstone_dust` | 0.5 | 64 | 32 | Bruxa e Nether; o bloco da loja (3) rende no máximo 4 pós, então comprar e revender não lucra. |
| `minecraft:sugar` | 0.25 | 64 | 16 | Bruxa; cana é fácil de plantar, por isso o preço é baixo. |
| `minecraft:spider_eye` | 0.5 | 64 | 32 | Bruxa e aranha. |
| `minecraft:copper_ingot` | 0.5 | 64 | 32 | Afogado e mineração; cobre é comum, cap baixo. |
| `minecraft:wheat` | 0.1 | 128 | 12.8 | Fazenda simples ou de aldeão; o pão da loja (5) leva 3 trigos, que rendem só 0,30. |
| `minecraft:carrot` | 0.1 | 128 | 12.8 | Fazenda simples ou de aldeão. |
| `minecraft:potato` | 0.1 | 128 | 12.8 | Fazenda simples ou de aldeão. |
| `minecraft:beetroot` | 0.1 | 64 | 6.4 | Menos usada; limite menor. |
| `minecraft:sugar_cane` | 0.1 | 128 | 12.8 | Farm AFK fácil; abaixo do açúcar (0,25), que sai de uma cana. |
| `minecraft:melon_slice` | 0.05 | 256 | 12.8 | Um bloco dá de 3 a 7 fatias e a farm é AFK; preço por fatia bem baixo. |
| `minecraft:pumpkin` | 0.25 | 64 | 16 | Farm AFK; um bloco por colheita. |

Para aplicar, a tabela corresponde a estas seções de `worth.toml`:

```toml
[items]
"minecraft:coal" = 1.0
"minecraft:diamond" = 30.0
"minecraft:gold_ingot" = 10.0
"minecraft:lapis_lazuli" = 1.5
"minecraft:redstone" = 0.5
"minecraft:gunpowder" = 0.5
"minecraft:bone" = 0.25
"minecraft:string" = 0.5
"minecraft:rotten_flesh" = 0.1
"minecraft:ender_pearl" = 3.0
"minecraft:blaze_rod" = 4.0
"minecraft:slime_ball" = 2.0
"minecraft:phantom_membrane" = 4.0
"minecraft:feather" = 0.25
"minecraft:leather" = 0.5
"minecraft:ghast_tear" = 6.0
"minecraft:shulker_shell" = 15.0
"minecraft:trident" = 20.0
"minecraft:turtle_scute" = 3.0
"minecraft:wither_skeleton_skull" = 15.0
"minecraft:prismarine_shard" = 0.5
"minecraft:beef" = 0.25
"minecraft:magma_cream" = 2.0
"minecraft:glowstone_dust" = 0.5
"minecraft:sugar" = 0.25
"minecraft:spider_eye" = 0.5
"minecraft:copper_ingot" = 0.5
"minecraft:wheat" = 0.1
"minecraft:carrot" = 0.1
"minecraft:potato" = 0.1
"minecraft:beetroot" = 0.1
"minecraft:sugar_cane" = 0.1
"minecraft:melon_slice" = 0.05
"minecraft:pumpkin" = 0.25

[limits]
"minecraft:coal" = 128
"minecraft:diamond" = 8
"minecraft:gold_ingot" = 16
"minecraft:lapis_lazuli" = 64
"minecraft:redstone" = 128
"minecraft:gunpowder" = 64
"minecraft:bone" = 64
"minecraft:string" = 64
"minecraft:rotten_flesh" = 64
"minecraft:ender_pearl" = 8
"minecraft:blaze_rod" = 8
"minecraft:slime_ball" = 16
"minecraft:phantom_membrane" = 8
"minecraft:feather" = 64
"minecraft:leather" = 32
"minecraft:ghast_tear" = 4
"minecraft:shulker_shell" = 2
"minecraft:trident" = 1
"minecraft:turtle_scute" = 8
"minecraft:wither_skeleton_skull" = 2
"minecraft:prismarine_shard" = 32
"minecraft:beef" = 64
"minecraft:magma_cream" = 32
"minecraft:glowstone_dust" = 64
"minecraft:sugar" = 64
"minecraft:spider_eye" = 64
"minecraft:copper_ingot" = 64
"minecraft:wheat" = 128
"minecraft:carrot" = 128
"minecraft:potato" = 128
"minecraft:beetroot" = 64
"minecraft:sugar_cane" = 128
"minecraft:melon_slice" = 256
"minecraft:pumpkin" = 64
```

## Proposta final — alterações em `shop.toml`

Lápis e redstone aparecem na categoria existente `ores` (“Minérios”), separada dos blocos de construção. Para ambos, a GUI mostra o botão de vender e partilha o mesmo teto do `/sell`. A última linha altera a entrada existente de slimeball em `utils`; não criar uma segunda entrada.

| Categoria | Item id | `buy` | `sell` | Ação |
| --- | --- | ---: | ---: | --- |
| `ores` | `minecraft:lapis_lazuli` | 8 | 1.5 | Nova entrada; venda é 18,75% da compra. |
| `ores` | `minecraft:redstone` | 3 | 0.5 | Nova entrada; venda é 16,67% da compra. |
| `utils` | `minecraft:slime_ball` | 12 | 2 | Alterar a entrada existente; venda é 16,67% da compra. |

Os demais drops ficam intencionalmente só no `/sell`: evita acrescentar 16 botões/itens à GUI e impede que a loja vire fonte barata de material de farm.

## Verificação de laboratório antes de ligar

1. Em cópia do mundo, construir ou localizar uma fonte de cada grupo: spawner (osso/string/flesh), mob/creeper, Nether fortress (blaze/skull), End/End City (pérola/shulker), monumento (prismarine), drowned (trident), ghast e turtle/slime.
2. Com os bots de `tests/bots`, deixar cada fonte operar por 30 e 60 min, registrar itens/hora, e comparar com o teto diário: nenhuma fonte isolada deve atingir mais de dois limites rentáveis sem trabalho adicional.
3. Para cada item, testar `/sell all`, clique direito e shift+direito na GUI, depois relog, morte, portal, descarregamento de chunk e reinício: conferir que não duplica item nem crédito e que o contador compartilhado bloqueia a venda restante.
4. Só então habilitar por uma semana. Somar `sold` e saldos; se um item encostar no teto em vários dias, reduzir primeiro seu limite pela metade.

## Rodada 2: respostas

1. **Concordo:** lápis e redstone entram na GUI em `ores`, com `buy/sell` de 8/1,5 e 3/0,5; não poluem as categorias de construção.
2. **Concordo com controle:** farms difíceis podem vender; a tabela move 16 drops para venda com teto baixo por item, em vez de classificá-los todos como “nunca”.
3. **Slimeball:** entra a 2, limite 16; como a loja o vende a 12, respeita a margem de 20%. Os demais drops não aparecem na GUI, mas vendem por `/sell`.
4. **Risco Pumpkin:** o laboratório acima é condição de ativação, pois o rendimento real de spawners/farms e qualquer duplicação ainda não foram medidos neste servidor.
