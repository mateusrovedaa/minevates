# Debate: o que vender na `/shop`

Objetivo: a loja deve consumir pilas em **construção, estética e conveniência**, sem vender progresso. O mercado entre jogadores fica com equipamento, encantamentos e itens de estruturas; a loja tem estoque infinito, portanto não deve substituir isso.

Base: um jogador ganha cerca de 240 pilas/dia só jogando e pode vender até 400 em diamantes e 160 em ouro. No clique normal compra-se uma unidade; no shift+clique compra-se a pilha máxima. Os preços de blocos abaixo foram calibrados por **pilha de 64**: bloco de bioma comum 64--128, bloco colorido 160--192 e bloco decorativo especial 192--320. Preço de pilha para itens que não empilham é o preço de uma unidade.

## 1. Levantamento

### Fácil de obter: não vender, ou só como conveniência barata

| Grupo | Decisão | Motivo |
| --- | --- | --- |
| Pedra, pedregulho, madeira comum, vidro, tocha, pão e carne | Manter os itens já existentes e seus preços | Servem para emergência; coletar/craftar ainda é melhor para volume. |
| Tábuas, gravetos, escadas, lajes, cercas, baús e ferramentas básicas | Não adicionar | São receitas iniciais; vender tudo elimina a parte básica do survival. |
| Sementes, trigo, cana, cacto, bambu, abóbora e melancia | Não adicionar | Farms simples devem continuar tendo valor. |
| Corantes, lã e flores comuns | Não adicionar nesta rodada | Acrescentariam muitas entradas e são fáceis de produzir; concreto em pó e vidro colorido já atendem a paleta. |
| Carvão, ferro, ouro e diamante | Manter como estão | A compra cara é emergência; ampliar minérios enfraquece mineração e farms. |
| Etiqueta de nome | Já removida; manter fora | É craftável e não precisa ocupar espaço na loja. |
| Garrafa de experiência | Já existe por 40; manter | É uma utilidade cara e pontual, não uma nova proposta. |

### Difícil/demorado: não vender

| Item/grupo | Por que fica fora |
| --- | --- |
| Netherite, sucata, lingote e equipamento | Elimina a busca por detritos ancestrais e desvaloriza o melhor equipamento. |
| Elytra e caixa/casco de shulker | São a recompensa de End City. A End City existe e os shulkers foram corrigidos: não há motivo para a loja pular essa exploração. |
| Totem, beacon, estrela do Nether, cabeça de Wither, maçã dourada encantada | Removem risco, chefes e metas de combate. |
| `mending` e livros fortes (Fortuna III, Toque de Seda, Proteção IV, Afiação V, Inquebrável III) | São progressão e uma futura mercadoria de jogador; livros prontos anulam aldeões, pesca e encantamento. |
| Ovos de mobs, spawners permanentes, villagers, blaze rod e nether wart | Iniciam farms ou pulam partes essenciais do Nether. Exceção (issue #47): o spawner **temporário** do plugin `spawners`, que some em até 60 minutos, exige matar o mob antes e custa de 500 a 13.600 pilas. |
| Pérola do Ender e olho do Ender | Sem limite de compra, dão acesso infinito e direto ao End; melhor deixar para o jogo e para o mercado. |

### Candidatos seguros, mas só alguns entram agora

| Item/grupo | Decisão | Motivo |
| --- | --- | --- |
| Sela | Manter a 300 | É útil e rara, mas não pula uma progressão central. |
| Discos, cabeças decorativas e moldes de ferraria cosméticos | Deixar para uma rodada futura/eventos | São bons luxos, mas multiplicam o catálogo e não são necessários para a primeira pia de pilas. Não vender molde de aprimoramento de netherite. |
| Casco de tartaruga e concha de náutilo | Mercado entre jogadores, por enquanto | Sem limite de compra, a loja infinita reduz demais coleta/criação; não vale programar limite só para eles agora. |
| Coração do mar | **Entrar agora por 600** | Mapas de tesouro não funcionam no Pumpkin. O item é a única rota prática para conduíte; custa 2,5 horas de jogo sem `/sell`, não empilha e ainda exige 8 conchas, que continuam obtidas jogando. |
| Slimeball | **Entrar agora por 12** | Jogadores não têm `/seed` e reclamam de não achar slime chunks. Sem limite, serve a redstone e a leads; 12/unidade (192 por 16; 768 pela pilha máxima) não torna projetos grandes baratos. |
| Rocket | **Entrar agora por 4** | Só ajuda quem já conquistou uma elytra; a pilha de 64 custa 256. Não vender elytra preserva a recompensa da End City. |
| Fragmento de eco, sniffer e itens de arqueologia | Não adicionar até teste | Não se sabe se geração/loot/receitas funcionam no Pumpkin; não usar a loja para mascarar uma mecânica sem veredito. |

## 2. Regras práticas

### Não há limite de compra hoje

`ShopItem` só tem `item`, `category`, `buy`, `sell`, `slot`, `command`, `name` e `lore`. Limite diário existe apenas para venda em `worth.toml`; qualquer limite de compra exige código novo no `basics`.

Decisão: **não fazer esse código nesta rodada**. Entram sem limite apenas blocos de construção, coração do mar, slimeball e rocket nos preços abaixo. Os itens que precisariam de limite para serem aceitáveis (pérola/olho, concha, casco, discos raros, moldes e livros) ficam fora ou vão para o futuro mercado entre jogadores.

### Riscos

1. **Arbitragem:** nenhum item da loja pode aparecer em `worth.toml` por valor igual ou maior que seu `buy`. Ao ampliar o `/sell`, conferir também receitas que convertam itens da loja em algo vendável.
2. **Farms e exploração:** não vender iniciadores de farm, recursos de chefes, itens de End City, netherite ou livros fortes. Blocos de paleta são seguros: explorar/farmar ainda vence em volume.
3. **Preço baixo demais:** acompanhar por duas semanas saldo total e itens mais comprados. Se um bloco virar compra de muitas pilhas por pessoa, subir 25--50%; não criar limite antes de confirmar que há problema.
4. **Pumpkin:** mapas de tesouro estão confirmadamente quebrados; por isso o coração entra. Shulker foi corrigido e End City existe; portanto shulker/elytra ficam fora. Arqueologia, sniffer, eco e slime chunks não estão confirmados; o slimeball entra como compensação de redstone, os demais aguardam teste.

## 3. Catálogo enxuto e categorias

Manter as categorias atuais `blocks`, `food`, `ores`, `utils` e `vantagens`, e acrescentar quatro. Cada nova categoria cabe em uma página de 45 slots; não adicionar terracota, lã, corantes, discos e cabeças agora.

| Categoria | Conteúdo novo | Entradas novas | Decisão de escopo |
| --- | --- | ---: | --- |
| `cores` — Cores | 16 concretos em pó + 16 vidros coloridos | 32 | Duas paletas que realmente resolvem build; concreto pronto é redundante. |
| `biomas` — Biomas | Madeira, raízes, musgo, folhas, dripleaf, gelo e vegetação | 16 | Blocos específicos que poupam procurar bioma; sem recursos de farm. |
| `dimensoes` — Nether e End | Paleta estrutural do Nether e End | 14 | Não inclui blaze, wart, shulker, elytra ou chorus. |
| `decoracao` — Decoração | Amethyst, calcita, tuff, vidro fumê e lanterna do mar | 5 | Só blocos versáteis; discos/cabeças ficam para evento ou próxima rodada. |
| `utils` — Utilidades | Coração do mar, slimeball e rocket | 3 | Itens pontuais com justificativa prática acima. |

As 70 entradas novas não estão numa categoria única: são 32 cores, 16 biomas, 14 dimensões, 5 decoração e 3 utilidades. Cada categoria pode ser entendida em uma visita e a versão inicial evita mais 48+ entradas de terracota, lã e corantes.

## 4. Proposta final v2 — pronta para `shop.toml`

Todos os valores são `buy`; `sell = 0.0`. A coluna “pilha” usa a pilha máxima de 64 para os itens empilháveis e 1 para o coração; não é um pacote novo nem exige código.

| Categoria | Item id | Preço/un. | Preço da pilha |
| --- | --- | ---: | ---: |
| cores | `minecraft:white_concrete_powder` | 3 | 192 |
| cores | `minecraft:orange_concrete_powder` | 3 | 192 |
| cores | `minecraft:magenta_concrete_powder` | 3 | 192 |
| cores | `minecraft:light_blue_concrete_powder` | 3 | 192 |
| cores | `minecraft:yellow_concrete_powder` | 3 | 192 |
| cores | `minecraft:lime_concrete_powder` | 3 | 192 |
| cores | `minecraft:pink_concrete_powder` | 3 | 192 |
| cores | `minecraft:gray_concrete_powder` | 3 | 192 |
| cores | `minecraft:light_gray_concrete_powder` | 3 | 192 |
| cores | `minecraft:cyan_concrete_powder` | 3 | 192 |
| cores | `minecraft:purple_concrete_powder` | 3 | 192 |
| cores | `minecraft:blue_concrete_powder` | 3 | 192 |
| cores | `minecraft:brown_concrete_powder` | 3 | 192 |
| cores | `minecraft:green_concrete_powder` | 3 | 192 |
| cores | `minecraft:red_concrete_powder` | 3 | 192 |
| cores | `minecraft:black_concrete_powder` | 3 | 192 |
| cores | `minecraft:white_stained_glass` | 2.5 | 160 |
| cores | `minecraft:orange_stained_glass` | 2.5 | 160 |
| cores | `minecraft:magenta_stained_glass` | 2.5 | 160 |
| cores | `minecraft:light_blue_stained_glass` | 2.5 | 160 |
| cores | `minecraft:yellow_stained_glass` | 2.5 | 160 |
| cores | `minecraft:lime_stained_glass` | 2.5 | 160 |
| cores | `minecraft:pink_stained_glass` | 2.5 | 160 |
| cores | `minecraft:gray_stained_glass` | 2.5 | 160 |
| cores | `minecraft:light_gray_stained_glass` | 2.5 | 160 |
| cores | `minecraft:cyan_stained_glass` | 2.5 | 160 |
| cores | `minecraft:purple_stained_glass` | 2.5 | 160 |
| cores | `minecraft:blue_stained_glass` | 2.5 | 160 |
| cores | `minecraft:brown_stained_glass` | 2.5 | 160 |
| cores | `minecraft:green_stained_glass` | 2.5 | 160 |
| cores | `minecraft:red_stained_glass` | 2.5 | 160 |
| cores | `minecraft:black_stained_glass` | 2.5 | 160 |
| biomas | `minecraft:mangrove_log` | 2 | 128 |
| biomas | `minecraft:cherry_log` | 2 | 128 |
| biomas | `minecraft:pale_oak_log` | 2 | 128 |
| biomas | `minecraft:bamboo_block` | 2 | 128 |
| biomas | `minecraft:mangrove_roots` | 2 | 128 |
| biomas | `minecraft:muddy_mangrove_roots` | 2 | 128 |
| biomas | `minecraft:moss_block` | 1.5 | 96 |
| biomas | `minecraft:moss_carpet` | 1 | 64 |
| biomas | `minecraft:big_dripleaf` | 3 | 192 |
| biomas | `minecraft:small_dripleaf` | 2 | 128 |
| biomas | `minecraft:glow_berries` | 2 | 128 |
| biomas | `minecraft:lily_pad` | 2 | 128 |
| biomas | `minecraft:spore_blossom` | 8 | 512 |
| biomas | `minecraft:packed_ice` | 2 | 128 |
| biomas | `minecraft:blue_ice` | 6 | 384 |
| biomas | `minecraft:flowering_azalea_leaves` | 2 | 128 |
| dimensoes | `minecraft:netherrack` | 1 | 64 |
| dimensoes | `minecraft:soul_sand` | 2 | 128 |
| dimensoes | `minecraft:soul_soil` | 2 | 128 |
| dimensoes | `minecraft:basalt` | 2 | 128 |
| dimensoes | `minecraft:blackstone` | 2 | 128 |
| dimensoes | `minecraft:polished_blackstone_bricks` | 2.5 | 160 |
| dimensoes | `minecraft:crimson_stem` | 2 | 128 |
| dimensoes | `minecraft:warped_stem` | 2 | 128 |
| dimensoes | `minecraft:nether_bricks` | 2 | 128 |
| dimensoes | `minecraft:glowstone` | 3 | 192 |
| dimensoes | `minecraft:shroomlight` | 4 | 256 |
| dimensoes | `minecraft:end_stone` | 2 | 128 |
| dimensoes | `minecraft:purpur_block` | 3 | 192 |
| dimensoes | `minecraft:end_rod` | 8 | 512 |
| decoracao | `minecraft:amethyst_block` | 3 | 192 |
| decoracao | `minecraft:calcite` | 1.5 | 96 |
| decoracao | `minecraft:tuff` | 1.5 | 96 |
| decoracao | `minecraft:tinted_glass` | 4 | 256 |
| decoracao | `minecraft:sea_lantern` | 5 | 320 |
| utils | `minecraft:heart_of_the_sea` | 600 | 600 (1) |
| utils | `minecraft:slime_ball` | 12 | 768 |
| utils | `minecraft:firework_rocket` | 4 | 256 |

## Top 15 para adicionar já

1. As 16 cores de concreto em pó — 3/unidade, 192/pilha.
2. As 16 cores de vidro colorido — 2,5/unidade, 160/pilha.
3. Madeira de mangue, cerejeira, carvalho pálido e bambu — 2/unidade, 128/pilha.
4. Raízes de mangue e raízes enlameadas — 2/unidade, 128/pilha.
5. Musgo e tapete de musgo — 1,5 e 1/unidade.
6. Dripleaf grande e pequena — 3 e 2/unidade.
7. Glow berries e lily pad — 2/unidade.
8. Spore blossom — 8/unidade.
9. Gelo compactado e gelo azul — 2 e 6/unidade.
10. Blackstone, basalto e tijolos de blackstone — 2--2,5/unidade.
11. Madeira crimson e warped — 2/unidade.
12. Glowstone e shroomlight — 3 e 4/unidade.
13. End stone, purpur e end rod — 2, 3 e 8/unidade.
14. Amethyst, calcita, tuff, vidro fumê e lanterna do mar — 1,5--5/unidade.
15. Coração do mar (600), slimeball (12) e rocket (4), além da sela já existente (300).

## Rodada 2: respostas

1. **Concordo.** A etiqueta já saiu; a tag de 2.000 não existe mais como serviço. Removi a sugestão de renomear item (a bigorna já resolve) e de trocar cor por 250 (a cor atual já custa 1.000), e registrei a garrafa de experiência existente a 40.
2. **Concordo.** Não há limite de compra na estrutura atual; não recomendo programá-lo agora. Os itens que dependiam dele foram cortados ou deixados para o mercado, e a v2 só põe itens aceitáveis sem limite.
3. **Concordo.** Reprecifiquei blocos pelo custo da pilha de shift+clique: 64--128 para bioma comum e 160--192 para cores; os especiais ficam mais caros por serem detalhes, não material de parede inteira.
4. **Concordo.** Ficou só concreto em pó; vender também o concreto pronto cobra duas vezes pela mesma conveniência.
5. **Concordo.** Cortei terracota, lã, corantes, discos e cabeças da primeira versão. As quatro categorias novas têm no máximo 32 itens e cabem em uma página cada.
6. **Concordo.** Coração do mar entra já por 600 porque mapa de tesouro não funciona e ele não dispensa as 8 conchas; slimeball entra por 12 como saída prática para redstone sem `/seed`. Arqueologia, sniffer e eco ficam fora até teste.
7. **Concordo.** Rocket entra por 4 porque pressupõe uma elytra obtida jogando; pérola e olho do Ender ficam fora, pois sem limite virariam atalho para o End.

## Perguntas para fechar no grupo

- Os preços por pilha de cor (160--192) são atraentes o suficiente para uma casa média, ou o grupo prefere testar 25% abaixo por uma semana?
- Coração do mar a 600 parece uma meta desejável ou alto demais para a única rota funcional de conduíte?
- O grupo quer reservar discos e cabeças como prêmio de evento, em vez de colocá-los em uma próxima expansão da loja?
- Depois de duas semanas, quais itens tiveram compra em volume suficiente para ajustar preço?
