# Guia de Terrenos: Pá de Terreno, Linhas no Chão e Comandos

Este guia explica de forma simples como funciona a nova visualização de terrenos no servidor e quais cuidados existem para evitar bugs e abusos.

---

## O que mudou para quem joga

1. **Pá de Terreno exclusiva (`/claim pa`):** agora existe uma pá de ouro própria só para terrenos, indestrutível e que não quebra blocos nem dá dano.
2. **Linha de vidro no chão (só você vê):** a borda do terreno vira uma linha de vidro colorido, com um desenho para cada tipo de terreno, com uma luz embaixo (aparece de noite) e concreto nos cantos. Não há partículas. O bloco real não muda, e a linha não quebra enquanto está aparecendo; para mexer nesses blocos, guarde a pá **e** desligue o `/claim ver`, se ele estiver ligado (com a pá na mão, a linha aparece mesmo com ele desligado). Se houver uma prévia do `/claim max` na tela, use também `/claim cancelar`. A linha acesa pelo `/claim info`, pelo graveto ou ao criar um terreno some sozinha em 20 segundos.
3. **O que aparece:** o terreno onde você está, inteiro (até onde os chunks estão carregados), e os vizinhos a até 4 blocos; em área livre, os terrenos a até 16 blocos.
4. **Prévia ao vivo:** ao clicar no primeiro canto (ou ao redimensionar um terreno), você vê a área mudar em tempo real enquanto anda até o segundo canto.
5. **Maior terreno possível (`/claim max`):** desenha no chão, em branco, o maior terreno que cabe onde você está, mostra o custo e o que impede um maior, e só cria depois do botão **[CRIAR]** no chat (ou de `/claim confirmar`), em até 60 segundos.
6. **Barra de ação com dono e clã:** ao entrar em um terreno, a barra acima dos corações mostra quem é o dono, a tag do clã e se o terreno é seu, do seu clã, de amigo ou de outro jogador.
7. **Autocomplete no Tab:** `/claim` sozinho mostra um menu curto, com botões: passe o mouse para ver o que cada um faz. `/claim ajuda` começa com três passos para quem nunca usou e depois explica todos os comandos, um por linha. As opções de amigo e de apagar só aparecem dentro do seu terreno. Digitar `/claim ` e apertar `Tab` completa os subcomandos.

---

## Cores e formatos (acessível para daltônicos)

Cada tipo de terreno tem um **desenho de linha** próprio, para dar para reconhecer sem enxergar a cor. A cor e o rótulo na barra de ação reforçam. Vale para todo mundo, sem modo especial para ligar:

| Situação | Desenho | Cor | Barra de ação |
|---|---|---|---|
| **Seu terreno** | `■■■■■■■■` inteira | Azul-claro | `[Seu] Seu terreno` |
| **Mesmo clã** | `■■■ ■■■` tracejada | Azul-escuro | `[Cla TAG] Terreno de <dono>` |
| **Amigo (`/claim amigo`)** | `■ ■ ■ ■` pontilhada | Amarelo | `[Amigo] Terreno de <dono>` |
| **Terreno de outro jogador** | `■□■□■□■□` zebrada, sem falhas | Laranja e preto | `[Outro] Terreno de <dono>` (ou `(acesso)` se `public`) |
| **Prévia válida** | `■■■■■■■■` inteira | Branco | `Previa: ... \| OK` |
| **Prévia inválida** (invade vizinho, pequena demais ou sem saldo) | `■ ■ ■ ■` pontilhada | Preto | `Previa: ... \| <motivo>` |

Nas falhas aparece o chão de verdade, que pode ser quebrado por quem tem permissão.

Não há mais partículas. Com `claim-lines = false` (a chave de emergência da administração) nenhuma linha aparece.

- **Membros do mesmo clã:** terrenos de colegas do mesmo clã já aparecem automaticamente na categoria de clã (visualmente diferenciados e identificados na barra de ação). A permissão de construir ou abrir baús continua dependendo do `/claim amigo cla`.
- **Debaixo da terra:** a linha fica na superfície, então a mais de 8 blocos de profundidade ela não aparece; a barra de ação continua dizendo de quem é o terreno.
- **Capim, flor, árvore e neve:** a linha fica no chão de verdade, por baixo de capim, flor, plantação e copa de árvore, e a planta continua lá. Onde há uma camada de neve, a linha vira um tapete colorido no lugar da neve. Em água, laje, baú e plantação (terra arada) a coluna fica sem linha.
- **E o graveto?** O graveto (`stick`) continua funcionando como antes: clique direito em um bloco para ver no chat de quem é o terreno e acender a linha dele por 20 segundos.

---

## Como usar no dia a dia

1. **Pegar a ferramenta:** deixe a **mão principal vazia** e digite `/claim pa` (também aceita `/claim ferramenta`).
2. **Ver os terrenos ao redor:** basta segurar a Pá de Terreno na mão ou ligar manualmente com `/claim ver` (digite `/claim ver` novamente para desligar). A barra acima dos corações mostra se o local está livre, qual o maior terreno que cabe ali e quantos blocos você ainda tem.
3. **Criar um terreno:**
   - Jeito rápido: pare no centro da área e use `/claim max`, ou `/claim criar <tamanho>` (`/claim criar 20` faz 20×20; antes o número era o raio).
   - Com a pá: clique direito no 1º canto, caminhe vendo a prévia ao vivo e clique direito no canto oposto.
   - Quer desistir no meio? Clique direito de novo no 1º canto ou digite `/claim cancelar`.
4. **Aumentar ou diminuir um terreno:** clique direito exatamente em um dos cantos do seu terreno, ande até a nova posição (acompanhando a prévia) e clique direito para confirmar.

5. **Outros comandos:**

| Comando | O que faz |
|---|---|
| `/claim info` | De quem é o terreno e quem pode mexer |
| `/claim lista` | Seus terrenos e seu saldo |
| `/claim amigo <nome>` | Deixa construir (`bau` ou `porta` no fim limita a baús ou portas) |
| `/claim remover <nome>` | Tira a permissão (`todos` tira de todo mundo) |
| `/claim apagar` | Apaga o terreno onde você está, depois do botão **[CONFIRMAR]** |
| `/claim apagar todos` | Apaga todos os seus terrenos, depois de digitar a confirmação |

---

## Avisos importantes (para evitar problemas)

- **A Pá de Terreno não serve para mais nada:** ela não quebra blocos, não machuca ninguém, não abre caminho na terra e não apaga fogueira. Na mão esquerda (secundária) ela não faz nada: não mostra linhas nem barra, não marca cantos e não mexe no chão. Também não atrapalha você de minerar, comer ou abrir baús com a mão principal.
- **A pá é descartável:** jogou fora, ela some na hora e não fica no chão para ninguém pegar. Precisou de novo, é só usar `/claim pa`. Por isso ela também não pode ser guardada em baú, ender chest, fornalha, funil ou bigorna, e some ao morrer (se `keepInventory` estiver desligado). Assim ninguém junta pás para derreter e farmar ouro.
- **Sem poluição nem lag:** a visualização por proximidade só liga quando você segura a Pá de Terreno (ou ativa `/claim ver`), mostra apenas o terreno atual e os vizinhos adjacentes (ou terrenos até 16 blocos em área livre), atualiza de forma contínua e fatiada por jogador e mostra tudo só para você. Ao guardar a pá (com `/claim ver` desligado), a tela limpa sozinha.

---

## Todas as regras

Os números entre parênteses com nome de opção podem ser mudados no `config.toml`; os outros estão fixos no código.

### Pá de Terreno

- `/claim pa` só entrega com a **mão principal vazia** e para quem ainda não tem uma pá. Entre um pedido e outro há **5 segundos** de espera.
- A pá não quebra blocos, não dá dano, não interage com animais nem entidades, não abre caminho na terra e não apaga fogueira.
- Jogar fora (`Q` na mão, `Q` no inventário ou arrastar para fora da janela) apaga a pá. Quando ela é arrastada para fora, o servidor a remove no tick seguinte (0,05 s), e só ela: o item que outra pessoa jogar ali perto, no mesmo instante, continua no chão. Não dá para guardar em baú, ender chest, fornalha, funil ou bigorna, pôr na grade 2×2 nem pendurar em moldura ou suporte de armadura.
- Ao morrer, a pá some. Com `keepInventory` ligado, ela fica.
- **Só a pá do `/claim pa` marca cantos e mostra as linhas.** A pá de ouro comum não marca mais, e nenhuma opção muda isso. Por isso o `/kit terreno`, que dava uma, foi retirado. Quem clica no chão com a pá comum vê um aviso na barra ensinando o `/claim pa`, no máximo a cada **30 segundos**; a pá continua abrindo caminho normalmente.
- **Mão secundária:** a pá não faz nada ali. Com a mão principal vazia, o clique em terra, grama ou fogueira é recusado, mesmo em área livre. Com outro item na mão principal, o caminho aberto ou a fogueira apagada volta ao normal 2 ticks (0,1 s) depois.

### Linhas no chão

- Aparecem com a pá na mão principal ou com `/claim ver`. O `/claim ver` volta a ficar desligado quando a pessoa sai do servidor.
- Dentro de um terreno: ele inteiro, até a distância de visão (no máximo 128 blocos), e até 4 vizinhos que estejam a no máximo 4 blocos da divisa (`adjacent-margin`). Em área livre: até 4 terrenos a no máximo 16 blocos (`view-radius`). De cada vizinho, só aparece o pedaço a até 32 blocos do jogador. São no máximo **5 terrenos** desenhados: o atual nunca perde a vaga, e um terreno aceso pelo graveto, pelo `/claim info` ou pela pá toma a vaga de um vizinho.
- O limite é de 2.048 blocos desenhados por jogador, contando a luz embaixo do vidro.
- **Quem está vendo a linha não quebra os blocos dela, nem o dono.** Para quebrar, desligue as linhas: guarde a pá **e** use `/claim ver`, se ele estiver ligado. A prévia do `/claim max` continua aparecendo por até 60 segundos: `/claim cancelar` tira na hora. A linha acesa pelo `/claim info`, pelo graveto ou pela pá some em **20 segundos**; para tirar antes, ligue e desligue o `/claim ver`. Quem não está vendo a linha segue as regras normais do terreno.
- A linha não aparece em água, laje, baú e terra arada, nem quando o jogador está a mais de 8 blocos abaixo do chão.
- Graveto, `/claim info` e clique com a pá acendem a linha daquele terreno por 20 segundos.

### Comandos

- `/claim criar` sem número faz 11×11 (`claim-radius`). `/claim criar 20` e `/claim 20` fazem 20×20: o número é o tamanho, não o raio. O maior lado é **1.024**: acima disso, o plugin avisa e não cria nem cobra nada.
- Uma palavra desconhecida depois de `/claim` mostra "Não entendi". Antes, criava um terreno.
- `/claim max` só funciona em área livre. A prévia vale **60 segundos**, e há **2 segundos** de espera entre um uso e outro. `/claim confirmar` cria no lugar da prévia, mesmo que a pessoa tenha andado, mas não em outro mundo. O botão **[CRIAR]** só vale para a prévia da própria mensagem, no mundo dela: o de uma mensagem antiga avisa e não cria nada.
- `/claim max` também acha tamanhos pares: com 100 blocos de saldo, oferece 10×10.
- `/claim amigo <nome>` deixa construir; com `bau` no fim, só baús e portas; com `porta`, só portas, botões e camas. `/claim amigo cla` libera o clã inteiro, e `/claim amigo publico`, todo mundo.
- `/claim remover <nome>` tira a permissão, e `/claim remover todos` tira de todo mundo.
- `/claim apagar` pergunta antes, com os botões **[CONFIRMAR]** e **[CANCELAR]**. A pergunta vale **60 segundos** e só para o terreno mostrado: se a pessoa estiver fora dele, ou se ele mudou de tamanho depois da pergunta, nada é apagado. `/claim apagar confirmar` digitado segue a mesma regra. O que foi construído fica, mas **qualquer pessoa passa a poder mexer**. Os blocos voltam para o saldo.
- O terreno precisa ter pelo menos 5 blocos de lado (`min-width`) e 100 de área (`min-area`). Isso não mudou.

### Proteção

- O que está na mão secundária conta igual ao da principal: balde, enxada, machado, isqueiro e outros itens que mudam o mundo são recusados no terreno dos outros. Enxada, machado e pá não atrapalham abrir um baú ou uma porta que a pessoa já pode usar, porque não mudam esses blocos (menos machado em cobre e pá em fogueira).
- Balde também é recusado em blocos encostados na divisa de um terreno onde a pessoa não pode construir, porque o líquido cai no bloco ao lado.
- Entrar ou sair do clã muda a permissão, o desenho da linha e a barra em até 30 segundos.
- Se o plugin estiver ocupado no momento da ação, ela é recusada. Antes, era liberada.

### Para a administração

- Se `claims.json` ou `players.json` não puder ser gravado, o log mostra `could not write ...` e o plugin tenta de novo a cada 30 segundos.
- `/ignoreclaims` continua liberando tudo para a staff, e a barra passa a mostrar `[Admin]`.
- Com `RUST_LOG=debug`, o log diz por que cada ação foi liberada ou bloqueada.

### Problemas conhecidos

- Fechar o inventário cheio com a pá no cursor derruba a pá no chão: o Pumpkin não avisa o plugin nesse caso. Arrastada para fora por alguém rastejando, ela pode bater no chão antes de ser reconhecida e ficar ali.
- Se um pistão ou comando trocar um bloco embaixo da linha por outro da mesma altura, pode ficar um buraco nela até a pessoa entrar de novo, se teleportar ou clicar ali. Só muda o desenho: a proteção continua.
- Se a altura do chão mudar por pistão, água, explosão ou comando, a linha se acerta sozinha em segundos (até uns 20 com 100 jogadores com a linha ligada).
- Num Pumpkin sem o patch 0066, a proteção contra explosões e pistões olha os terrenos de todos os mundos, porque o evento não diz em qual aconteceu. Com o patch, só conta o mundo do evento (issue #89).

---

## Configurações para a administração (`server/plugins/data/claims/config.toml`)

- `view-radius = 16` — raio em blocos para exibição de terrenos próximos em área livre ao segurar a pá ou com `/claim ver` (de cada vizinho e da prévia, só aparece o pedaço a até 32 blocos do jogador).
- `claim-tool = "golden_shovel"` — item antigo de marcar. Clicar no chão com ele só mostra o aviso que ensina o `/claim pa`.
- `adjacent-margin = 4` — distância máxima (em blocos) a partir das bordas do terreno atual para exibir vizinhos adjacentes.
- `claim-lines = true` — as linhas de vidro no chão. É o padrão, mesmo num `config.toml` antigo, sem esta opção. **É a chave de emergência: se as linhas pesarem no servidor,** ponha `false` e use `/claims reload`. Todas as linhas, prévias e marcadores somem na hora, sem reiniciar, e o servidor fica como era antes delas. A proteção dos terrenos, a pá e os comandos continuam; o `/claim ver` avisa que as linhas estão desligadas.
- `border-always = false` — com `true`, as linhas já começam ligadas para todo mundo; `/claim ver` desliga.
- `center-markers = false` — marcador visual opcional no centro de cada terreno (desligado por padrão para preservar FPS e evitar desync/confusão no meio da base).

---

## Por que essas decisões foram tomadas

- **Adjacência curta (`adjacent-margin = 4`):** em regiões com muitos terrenos próximos, exibir apenas o terreno atual e os vizinhos a até 4 blocos evita poluição visual e concentra o desenho onde realmente importa (não invadir a divisa do vizinho).
- **Marcador central opcional (`center-markers = false`):** mantém o foco 100% nas extremidades (*outlined*), evita chamadas extras de `get_top_block_y`/`get_block` e pacotes `send_block_change` no tick, e impede que jogadores confundam blocos falsos (como diamante/ouro) com minérios reais no meio da base — mas preserva a opção no `config.toml` caso a administração queira reativar.
- **Sem partículas:** elas foram a primeira versão das bordas e saíram. O jogo do jogador não guarda partículas, então o servidor tinha de mandar tudo de novo a cada meio segundo, para cada jogador. O vidro é mandado uma vez e fica na tela.
