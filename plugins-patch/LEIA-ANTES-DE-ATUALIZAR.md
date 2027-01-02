# Minevates: plugins modificados (leia antes de atualizar)

Nenhum plugin do servidor é o oficial puro. Dez são a versão 0.10.1 da coleção
https://github.com/artmasster/pumpkin-plugins com alterações nossas: `basics`, `claims`,
`clans`, `graves`, `login` e `skins` mudam de comportamento (marcado no código com `MINEVATES PATCH`),
e `blocklog`, `perms`, `regions` e `rewards` só foram
traduzidos. Três são nossos por inteiro: `oldpvp`, `eventos` e `spawners`. O `scripts` é o
oficial. O código de todos está na pasta `plugins/` do repositório do Minevates:
o commit `758fd35` é a coleção oficial sem mudanças, e os commits seguintes são as
nossas alterações.

## Manutenção

Terças e quintas, às 7h (Brasília). Reinícios, plugins novos e correções entram
nesse horário. Antes de reiniciar: `list` para ver quem está online, aviso no chat
com `broadcast`, `save-all`. Fora do horário, só correção urgente, com aviso.

## Binário do servidor (Pumpkin com correções nossas)

Desde 12/12/2026 o `pumpkin` do painel não é o Nightly oficial. É o commit
`5a392a8e4` (o mesmo `0.2.2+26.3-26.70` de antes) com correções aplicadas por
nós, listadas em `pumpkin-patch/` no repositório (um arquivo `.patch` por
commit): conteúdo de baús e fornalhas perdido ao descarregar o chunk (PR
#4857), baú ou fornalha sem conteúdo que não abria mais, armadura e escudo
sumindo ao morrer (PR #3395), portais do Nether duplicados (chunks seguros
durante a busca), ghast imune à bola rebatida, dragão que não tomava dano,
horário que voltava ao início ao reiniciar (#4406) e livro comum na mesa de
encantamento (#4703). Desde as 10h12 de 12/12/2026 também: portal novo do
Nether dentro do raio de busca de 16 blocos (antes saía até 32 e não era achado
na volta), creeper morto que ainda explodia (#4887), fogo que respeita
`fire_spread_radius_around_player` (#4886), dormir na tempestade de dia
(#4888), trocas dos aldeões (#4836), animação de displays (#4889) e origem do
dano (#4822). Backups no painel: `pumpkin.bak-12-12` (a primeira versão nossa)
e `pumpkin.bak-26.70` (o oficial). Para voltar, pare o servidor e troque os
nomes.

Não use "Reinstall" no painel: ele baixa o Nightly oficial por cima, e o
Nightly atual não roda os nossos plugins (a API v0.1 de plugins foi removida
no PR #4877). Por isso o servidor continua aceitando só o Minecraft 26.3.

## O que muda

- `clans`: o líder escolhe a cor da tag com `/clan color <cor>` (ou `/clan cor`).
  Sem cor, o comando lista as opções. A cor fica gravada em `clans.json`,
  campo `color` de cada clan. Preto e cinza-escuro ficaram de fora porque
  não dá para ler no chat.
- `clans`: a tag do clan aparece no tab e acima da cabeça, por times do placar
  (`/team`) que o plugin cria e atualiza quando o jogador entra e depois de
  cada `/clan`. Admins (permissão `basics:command.eco`) ficam com `[Admin]` ou
  `[Admin] [TAG]` e nome vermelho; isso substituiu o `scripts/equipe.sk`, que
  deve ser apagado do painel. O Pumpkin esquece os times ao reiniciar e o
  plugin refaz cada um quando o jogador entra (e, ao carregar, para quem já está online).
- `basics`: mostra a tag do clan no chat público, na cor escolhida (verde-água
  se o clan não escolheu). O `chat-format` em `plugins/data/basics/config.toml`
  usa a variável `{clan}`, que vira `[TAG] ` para quem está em um clan e fica
  vazia para quem não está.
- `basics`: categorias do `/shop` aceitam `lore` opcional e `highlight = true`, que aplica brilho
  e painéis decorativos apenas nos espaços livres da linha; ambos desligados por padrão. A categoria
  Mercado fica destacada no slot 31. Categorias podem executar um comando de console em vez de abrir uma página; botões de comando sem preço também são aceitos; o console pode abrir `shop <jogador>` para retornar do mercado.
- `basics`: limite diário de venda por item no `/sell`. A seção `[limits]` do
  `plugins/data/basics/worth.toml` diz quanto cada jogador vende por dia
  (hoje: 16 lingotes de ouro). O dia vira à meia-noite de Brasília. O
  `basics` oficial ignora essa seção, ou seja, sem o patch o ouro passa a ser
  vendido sem limite: tire o ouro do `worth.toml` se voltar ao oficial.
- `oldpvp`: tira a recarga do ataque (PvP como antes da 1.9). A cada meio
  segundo, aumenta a velocidade de ataque da arma ou ferramenta na mão do
  jogador. A mudança fica gravada no item: se o plugin for removido, os itens
  já alterados continuam sem recarga. Por isso, para desligar, use
  `/pvpantigo desligar` (admin, também no console) em vez de remover o plugin:
  desligado, ele devolve os valores normais às armas no inventário de quem
  está online. `/pvpantigo ligar` volta. O estado fica em
  `plugins/data/oldpvp/config.toml` (`ligado = true`) e vale após reiniciar.
  O plugin precisa de `fs.read.data` e `fs.write.data` no `pumpkin.toml`.

- `basics`: nome da moeda. `currency-format = "{n} pilas"` no `config.toml`
  mostra o dinheiro como `70 pilas`. O `basics` oficial ignora essa chave e
  volta a mostrar `currency-symbol` (`$70`).
- `basics`: o pedido de `/tpa` e `/tpahere` chega com os botões clicáveis
  `[Aceitar]` e `[Recusar]`, que rodam `/tpaccept <nome>` e `/tpdeny <nome>`.
- `basics`: todas as mensagens em português, no lugar do inglês, em `lang.rs`.
  Os nomes dos comandos continuam os mesmos.
  Numa versão nova, reaplique ou traduza de novo.
- `login`: a liberação vale por visita (a cada entrada no servidor, e de novo
  depois de recarregar o plugin). Numa versão nova, reaplique.
- Tradução: as mensagens em inglês de basics, blocklog, claims, clans, graves,
  login, perms, regions, rewards e skins foram trocadas por português (sem
  acento). Os nomes dos comandos, subcomandos, flags e permissões ficaram iguais,
  porque a página de ajuda já foi publicada. Os `.wasm` estão nesta pasta como
  `<plugin>-0.10.1-minevates.wasm`, e os originais ficam no servidor como
  `<plugin>.wasm.oficial-0.10.1.bak`.
- `basics`: os atalhos de `[aliases]` (como `/tutorial`) também são registrados
  como comandos, para o jogo não pintá-los de vermelho enquanto o jogador
  digita. Um atalho novo só aparece assim depois de reiniciar.
- `basics`: a venda pela loja (`/shop`, clique direito) respeita o mesmo limite
  diário de `worth.toml [limits]` que o `/sell`; os dois somam no mesmo contador.
  Com o `basics` oficial, não ponha `sell` no ouro do `shop.toml`, ou a loja
  compra ouro sem limite.
- Combate (`basics` e `clans`): um golpe de jogador em jogador marca os dois por
  15 s (`combat-tag-seconds` no `config.toml` do basics; no clans é fixo). Nesse
  tempo nenhum teleporte do basics (`/spawn`, `/home`, `/warp`, `/tpa`, `/back`,
  `/rtp`) nem o `/clan home` funciona, e um teleporte que estava esperando é
  cancelado. Morrer tira a marca. Admins com `basics:bypass.combat` passam.
  No `basics`, o plugin também guarda quem lançou flechas e tridentes
  (`ProjectileLaunchEvent`, até 30 s em voo) para que abates à distância contem
  no `/ranking kills` (até 15 s entre o acerto e a morte) e marquem combate,
  como no `clans`.
- `oldpvp`: além de tirar a espera do golpe, deixa o machado com o dano da 1.8
  (1 a menos que a espada do mesmo material), senão ele bateria mais forte que
  a espada sem custo nenhum.
- `basics`: sem dano de queda durante o `/rtp` e nos 5 s depois. O `/rtp`
  solta o jogador do alto enquanto o chunk carrega, e só ficar invulnerável não
  bastava.
- `graves`: abre o túmulo 1 segundo depois do clique, não no tick seguinte.
  Motivo: abrir o túmulo apaga as entidades dele, e o Pumpkin 0.2.2 trava o
  servidor inteiro ("entity not found", em `pumpkin-wasm-host-v0_1`
  `events/player.rs`) se outro plugin (claims, login) ainda estiver tratando o
  mesmo clique. Derrubou o servidor em 10/12/2026. Antes de voltar ao `graves`
  oficial, veja se o Pumpkin novo corrigiu isso.

- `clans`: PvP por escolha. `/pvp` liga ou desliga o PvP do jogador (começa
  desligado); fora dos terrenos e da arena, um golpe só pega se os dois estiverem
  com PvP ligado, flechas e tridentes incluídos (o plugin guarda quem atirou).
  Clan começa com PvP ligado para todos: `/clan pvp ligado|livre|desligado`,
  só o líder; ligar é na hora e de graça, sair do ligado só `pvp-espera-horas`
  (72) depois da última mudança e custa `pvp-custo` (500) do caixa. Ninguém muda
  em combate. Depois do nome (tab e acima da cabeça) aparece ⚔ vermelho (ligado)
  ou ☮ verde (desligado): todo jogador entra num time do placar (`sem`, `sem_p`,
  `cla_<tag>`, `cla_<tag>_p`, `adm…`). Poção arremessada e lobo ainda passam.
- `basics` e `clans`: três canais de chat (issue #60), com marca e cor próprias: `[G]` Global
  (`/g`, `/global`), `[P]` Perto (`/p`, `/perto`; mesmo mundo, até `local-chat-radius` blocos,
  padrão 100) e `[C]` Clan (`/cc`). O comando sozinho troca o canal em que o jogador fala, até
  ele sair; com mensagem, envia só aquela. `/chats` explica os canais. Todos recebem os três.
  Nas 3 primeiras mensagens no Perto depois de entrar, quem não escolheu canal é avisado de que
  está no Perto e do `/g`; quando ninguém ouve, o aviso sai sempre.
  `default-channel` no `config.toml` do `basics` é o canal de quem entra: `"perto"` (o nosso) ou
  `"global"`; vazio (o padrão) deixa o chat normal global e sem `[G]`, como antes.
  O `/cc` saiu do `clans` e é do `basics`, que pede ao `clans` a linha pronta e os membros
  (`kind: "chat"`). Por isso `/mute`, `/mutechat`, `/ignore` e o filtro agora valem também no chat do clan.
  Ele continua pedindo a permissão `clans:use`.
  O `/clan c` vira `/cc` antes de rodar. Só o `[G]` vai para o Discord; o blocklog guarda os outros como `[perto]` e `[clan TAG]`.
  `livres`, da arena, libera os canais durante a guerra. (`/s` é do `/tphere`.)
  Teste: `tests/bots/canais-chat.sh`.
- `blocklog`: com o nosso Pumpkin (patch 0075), grava pela pasta `fila`, em memória, que o
  servidor oferece a um plugin cujos dados ficam no disco: cada gravação vira um arquivo
  `.lote` lá, e o servidor o acrescenta aos arquivos de `plugins/data/blocklog` em cerca de 1 s.
  Assim o disco parado (o backup da hospedagem, a cada 4 horas) não segura o blocklog nem a
  trava que todos os plugins dividem (issue #95). Uma consulta só vê o que o servidor já
  gravou, então o que aconteceu no último segundo (ou enquanto o disco está parado) aparece um
  pouco depois. Sem a pasta `fila` (Pumpkin sem o 0075), grava direto no disco como antes, agora
  sem esperar o `fsync` da tabela de nomes.
- `basics` e `clans`: se o `basics` não consegue gravar o saldo (disco cheio, sem permissão),
  recusa o `withdraw` de outros plugins com `"error": "could not save"` e volta o saldo em
  memória, e a falha aparece no log (issue #74). `deposit` e `set` continuam valendo em memória
  e são gravados no próximo save que der certo, só com a falha no log: quem paga (rewards,
  quests, crates, `/clan disband`) ignora a recusa e o dinheiro sumiria. O `clans` lê a recusa
  do `withdraw` como "o Basics não respondeu", não como "sem dinheiro".
  Teste: `tests/bots/saldo-sem-gravar.sh`.
- `clans`: fora de guerra a arena é aberta para visita; durante a guerra, quem não luta
  recebe um aviso e um `/spawn` a cada 10 s (antes, a cada segundo, sempre, o que dava
  flood porque o `/spawn` espera 3 s parado).
- `clans`: o clan que vence a guerra é o campeão até a próxima guerra com resultado: a tag
  aparece com ★ dourada no chat (`campeao` em `clans.json`). `guerra-premio-itens` (lista,
  como no `/give`, ex.: `["minecraft:enchanted_golden_apple 1"]`) é dado a cada lutador do
  clan vencedor, vivo ou não. Os comandos `abrir`/`fechar` da arena também ligam e desligam o
  PvP da região `arena` (`rg flag arena pvp allow|deny`), que fica negado fora da luta para a
  visita. Teste: `tests/bots/guerra.sh`.
- `clans`: na hora da chamada, se a guerra não tem o mínimo de clans inscritos, ela é
  cancelada ali mesmo e as taxas voltam ao caixa, com aviso no chat (antes ficava parada até
  alguém usar `/guerra` depois da sexta).
- `clans`, regras da guerra no código: o lutador é posto no sobrevivência e perde voo e god
  (`/fly`, `/god`, `/admin` do basics) enquanto está na luta, checado a cada segundo. Só é
  chamado quem entrou no clan antes das 20h do dia da luta (`desde` de cada membro em
  `clans.json`; membros antigos valem como de antes). Durante a luta, lutador e quem não luta
  não se ferem (flecha ou tridente da arquibancada) e `/warp arena` é negado a quem não é
  admin.
- `graves`: quem não é o dono abre o túmulo como um baú (45 espaços) e pega só o
  que quiser; o resto fica. Só se tira da janela, não se põe. Um jogador por vez
  em cada túmulo (senão um item sairia duas vezes); a janela fecha a mais de 6
  blocos ou quando o túmulo some. O dono continua recebendo tudo direto, cada
  item no espaço em que estava.
- `graves`: seta e feixe até o túmulo (issue #194), no `src/guia.rs`. Quem morreu vê na
  barra acima dos itens para que lado virar, a distância e quantos blocos
  acima ou abaixo está o seu último túmulo; perto o
  bastante para o chunk estar carregado, um sinalizador falso (só o dono recebe, nenhum
  bloco do mundo muda) acende um feixe na superfície, acima do túmulo. O feixe some
  antes de o dono alcançar um bloco falso (uns 7 blocos do sinalizador). A seta para quando
  o dono abre o túmulo (passa para o anterior, se houver) ou usa `/tumulo esconder` (`/tumulo` é o
  `/graves` em português, com as opções no Tab), e isso
  fica no `graves.json` (`sem_guia`); o plugin anterior ignora esse campo, então dá para
  voltar sem perder nada. No Nether e embaixo de um telhado largo de uma camada não há
  feixe, só a seta. A barra é uma só para todos os plugins: a seta volta a cada 2 s (1 s perto do
  túmulo) e pode cobrir um aviso do `claims`, do `clans` ou do `eventos` antes disso; com a
  Pá de Terreno na mão, a barra é do `claims` e o feixe não muda, para não furar as linhas
  do terreno (se a seta acabar com a pá na mão, até 4 blocos da linha somem da tela; guardar
  e pegar a pá redesenha). Com `/claim ver` ligado, ou logo depois de criar o terreno, o feixe
  em cima da divisa também some com até 4 blocos da linha ao apagar; afastar-se e voltar
  redesenha. Quando o tempo do túmulo acaba, o dono recebe uma mensagem. Quem clica no
  crânio e morre antes de ele abrir (1 s) não perde mais os itens: eles ficam no
  túmulo. **O deploy automático só troca o `.wasm`:** no
  painel, o plugin grava `guia = false` no `plugins/data/graves/config.toml` ao subir. Para
  ligar, troque por `guia = true` e rode `/graves reload`; `false` desliga tudo.
- `eventos`: nosso. Eventos relâmpago sorteados (corrida do chat, febre do
  minério, drop em dobro; desde 12/12/2026 também pescaria, primeiro a chegar,
  encomenda, baú perdido e estrela cadente, fora do sorteio até `sorteio = true`
  no `config.toml`). Também cuida do sono: ao ligar, põe a regra
  `players_sleeping_percentage` no valor de `dormir-porcentagem` do `config.toml`
  (padrão 50); quem deita na cama avisa o mundo normal ("Fulano quer dormir
  (1/2 para passar a noite)") e a barra de ação mostra quantos estão deitados, eventos agendados em `plugins/data/eventos/agenda.toml`
  com avisos no jogo e no Discord, prêmios em pilas pelo `basics`. Desenho e
  limites em `docs/eventos.md` do repositório. Comando `/evento` (admin:
  `testar`, `iniciar`, `parar`, `sortear`, `status`, `discord`, `recarregar`).
  O webhook do Discord vai em `plugins/data/eventos/config.toml`
  (`discord-webhook`), só no painel: é segredo. Precisa de `fs.read.data`,
  `fs.write.data`, `http.outbound` e `network.dns` no `pumpkin.toml`. Instalado
  em 11/12/2026 com `relampago-ligado = false` (só testes).
  Temporada de Natal e Ano Novo (`[natal]` no `config.toml`, de 23/12 a 1/1): pinheiros,
  presentes e neve no spawn, bonecos de neve, pisca-pisca no muro, Papai Noel (um presente
  por dia), corrida do chat de Natal, "Presente perdido", fogos e sete ondas na virada; tudo
  sai sozinho no fim.
  Desenho em `docs/eventos.md`. Os cliques e as quebras do baú perdido e dos presentes
  passaram a ser tratados na hora (antes o cancelamento era ignorado e o baú abria e
  quebrava).
  Clan pacífico (issue #103): `/clan pacifico confirmar`, só o líder, de graça;
  trava o PvP em desligado, tira o clan da guerra (a taxa volta ao caixa) e só
  pode ser desfeito `pacifico-dias` (7) depois. O `claims` pergunta ao `clans`
  quais clans são pacíficos a cada 10 s e protege os terrenos dos membros e
  `pacifico-faixa` (16) blocos em volta contra quem é de fora (quebrar, colocar,
  balde, ferir animais, explosões), com aviso ao entrar e alerta para a staff
  (no jogo, para quem tem `claims:admin`, e no canal da administração pelo
  `eventos`). O holograma fica 2 blocos acima da casa do clan, feito pelo
  `basics` quando alguém passa a até 128 blocos (pedido `holo` por IPC). Pisar na plantação
  também é bloqueado, mas precisa do Pumpkin com o patch 0054.
  Espera para entrar em clan (issue #76): com `espera-entrar-min` acima de 0
  (padrão 0, o servidor usa 60), quem sai com `/clan leave` só entra em outro
  clan, ou cria um, depois desse tempo. O `/clan leave` avisa e pede
  `/clan leave confirmar`. Quem é expulso espera só para voltar ao mesmo clan;
  no `/clan disband`, só o líder espera. A espera fica em `clans.json`, campo
  `saidas` (o `clans` oficial ignora o campo). A administração libera antes
  com `/clan liberar <jogador>` (também no console).
- `basics`: o `/help` sozinho mostra uma ajuda curta por assunto. O texto padrão vem no
  código; `help-text` no `config.toml` troca, e `help-text = []` volta para a lista do
  Pumpkin. `/help <comando>` e `/help <página>` continuam sendo os dele.
- `basics`: o `/kit terreno` não entrega mais nada e ensina o `/claim pa`, mesmo que o
  `kits.toml` do painel ainda tenha o kit.
- `claims` (issue #73): terrenos visíveis e comandos mais claros. O `plugin.rs` foi
  dividido em `plugin/{mod,commands,events,tool,visual}.rs`.
  - Linhas no chão (`claim-lines = true`, o padrão mesmo num config antigo): blocos que só quem olha vê
    (`send_block_change`), vidro com uma lanterna do mar embaixo e concreto nos
    cantos. O bloco real não muda, e não quebra enquanto a linha aparece. Um desenho
    por relação, para não depender da cor: inteira (seu), tracejada (clan),
    pontilhada (amigo), zebrada com preto (outro). Aparecem com a pá na mão, com
    `/claim ver` ou sempre (`border-always = false`). O terreno atual sai inteiro,
    até onde há chunks carregados; os vizinhos, até 32 blocos. Não há partículas.
    `claim-lines = false` é a chave de emergência: com `/claims reload`, todas as
    linhas somem sem reiniciar e a proteção continua igual.
  - Pá de Terreno (`/claim pa`), a única que marca cantos e mostra as linhas: indestrutível, não quebra
    blocos, não dá dano, não pode ser guardada em baú ou fornalha, e some ao ser
    jogada fora ou na morte sem `keepInventory`. Se um funil a levar até uma fornalha, a fornalha a apaga, sem
    pepita. O `/claim pa` dá outra (espera de 5 s). A pá de ouro comum deixa de demarcar, e
    clicar no chão com ela mostra um aviso na barra (a cada 30 s). O
    graveto continua mostrando o dono.
  - `/claim` sozinho mostra o menu (antes criava o terreno); `/claim criar <n>` usa o
    tamanho (antes `/claim <n>` era o raio); `/claim max` mostra uma prévia e espera
    `/claim confirmar` (o botão leva o código da prévia, e o do `/claim apagar` leva o id
    do terreno, para um botão antigo não agir em outro); mais `info`, `lista`, `amigo`, `remover`, `apagar`, `ver` e
    `cancelar`. Os comandos antigos (`/trust`, `/abandonclaim`...) ainda funcionam
    para quem digita, mas não aparecem no `/help` nem no Tab.
  - Mão secundária: o `PlayerInteractEvent` não diz qual mão clicou, então a proteção
    olha as duas (balde, enxada, isqueiro...). A Pá de Terreno ali não faz nada: se
    abrir caminho ou apagar fogueira, o bloco volta 2 ticks depois, no mundo do clique.
  - `save` mantém `dirty` e escreve no log quando um dos arquivos não grava.
  - A linha procura o chão pela colisão do bloco (passa por capim, folha e neve).
  - Permissão de clan: a resposta do `clans` vale 30 s na proteção e no desenho.
    Com o estado do plugin ocupado, a ação é recusada (antes, liberada).
  - Com `RUST_LOG=debug`, o log diz por que cada ação foi liberada ou bloqueada. A cada 10 s
    sai também `linhas em 10 s: ...`, com o custo do desenho: `atrasados=` conta quantas vezes um
    jogador, com ou sem linha ligada, ficou para a vez seguinte porque o teto de 8 ms acabou
    (0 = ninguém ficou de fora).
  - Todas as regras e números: `docs/terrenos-visualizacao.md`, "Todas as regras".

- `market` (mercado entre jogadores, issue #16; entra no servidor agora): em português, sem imposto
  nem taxa (quem vende recebe tudo). Os pilas saem pelas licenças: sem licença, 2 anúncios no ar ao
  mesmo tempo; licenças por 30 dias acrescentam 5, 10 ou 15 vagas (total 7, 12 ou 17), vendidas na tela de licenças do mercado
  (a mesma de novo soma 30 dias, outra troca a atual). O preço é por unidade, com faixa por item no
  `config.toml` (`[prices]`) para ir regulando. A primeira tela lista os itens à venda com o menor
  preço por unidade; um clique mostra os anúncios daquele item do mais barato ao mais caro.
  Livros encantados, poções, poções de arremesso e persistentes e flechas com efeito ficam
  separados pelo encantamento ou efeito (`defs::kind`), cada um com o seu ícone e a sua menor oferta;
  a faixa de preço continua a do item.
  A categoria Mercado abre o mercado diretamente; as telas voltam à loja e à tela anterior,
  e a tela de licenças mostra preços e pede confirmação. Anúncios próprios aparecem em cinza e
  não podem ser comprados e permitem confirmar o cancelamento. Compras parciais escolhem a
  quantidade; preços por unidade aceitam até dois decimais. A venda pela interface agrupa pilhas
  com os mesmos componentes e limita cada anúncio ao máximo de uma pilha do item. Sem oferta nem
  faixa específica, a sugestão vem de `suggested-price` (padrão 10 pilas); os botões ajustam o
  preço até 100 pilas por clique. Meus anúncios pede confirmação antes de cancelar, e a retirada
  de devolvidos gera uma linha no log. A API não expõe
  componentes padrão explicitamente removidos, que podem não ser preservados no anúncio.
  Vendas com vendedor offline
  geram avisos no próximo login; ao voltar para uma versão anterior, entregue os avisos pendentes
  do campo `notices` de `market.json` antes de reiniciar com a versão antiga. Antes de reverter,
  copie também o objeto `licenses` de `market.json`; com o servidor parado, antes de iniciar a versão
  nova, restaure apenas esse objeto no arquivo atualizado, sem sobrescrever anúncios ou outras
  alterações feitas no intervalo. A lista soma as unidades e mostra a quantidade de ofertas; operações
  geram logs com id, jogadores, item, quantidade e preço para recuperação manual. Inventário,
  saldo e anúncios não são transacionais em uma interrupção do processo.
  `market abrir <jogador>` (botão do `/shop`) abre a tela no tick seguinte. Precisa de
  `[plugins.overrides.market]` no `pumpkin.toml` (sem ela o Pumpkin não carrega o plugin) e do
  `config.toml` em `plugins/data/market/`: o deploy automático só troca os `.wasm`, então os dois e
  a categoria nova do `shop.toml` sobem à mão. Teste: `tests/bots/mercado.sh`.

- `regions` e `claims`: o claims pergunta ao regions antes de criar ou aumentar um Terreno (pelo
  `/claim criar`, pelo `/claim max`, pela Pá de Terreno ou ao redimensionar) e recusa se ele encosta numa região onde construir
  é proibido para o jogador ("Isso invade uma area protegida do servidor: spawn"). O `/claim`
  criava o Terreno direto, sem passar pelo regions, e um ficou no meio do spawn (-8..2, 5..15),
  travando um presente de Natal e as portas e botões dali para todo mundo. O regions responde
  `{"kind":"area","flag","world","x1","z1","x2","z2","player"}` com as regiões que recusam. Sem
  resposta (regions não instalado), o Terreno é criado como antes. Teste: `tests/bots/terreno-spawn.sh`.

- `regions` e `claims`: explosão, pistão e fogo só olham a região ou o Terreno do mundo onde
  aconteceram (issue #89). Antes os eventos não diziam o mundo e a proteção valia nas mesmas
  coordenadas em todos: a região do spawn do overworld (-36..36) barrava explosões no End perto
  de 0,0 (o End Crystal não explodia, sem som nem dano) e um Terreno do overworld barrava TNT e
  pistão no Nether. O mundo vem do Pumpkin com o patch 0066 (`server.get_world_by_name("minevates:event")`
  no handler, por `event_dimension` do `common`); num Pumpkin sem ele, os plugins fazem como
  antes (protegem em todos os mundos). No overworld nada muda. Teste: `tests/bots/explosao-mundo.sh`.

- `tools/mcbot` (ferramenta dos testes com bots, não vai para o servidor): a linha `MAP` mostra
  também a direção de cada ícone do mapa em `rots=[...]` (0 a 15, 0 = sul), na mesma ordem de
  `list=[...]`. Os testes que leem `list=` continuam iguais. Teste: `tests/bots/mapa-flecha.sh`
  (issue #166, patch 0092 do Pumpkin).

- `skins`: a skin de uma conta original é buscada de novo na Mojang a cada entrada e a
  cada `/skin <nick>` (só não repete em menos de 5 segundos), sem segurar a entrada de
  ninguém. Antes valia o `cache-hours` do `config.toml` (720 = 30 dias), e quem trocava a
  skin da conta continuava com a velha. O `cache-hours` agora só vale para skin de link.
  Se a skin mudou, a tela do jogador recarrega uma vez, depois do `/login`, e todos veem a
  nova, ele também. Quem não trocou não é renascido. Precisa do patch 0090 do Pumpkin: sem
  ele, quem já estava online continua vendo a velha. Testes: `tests/bots/skin-nova.sh` e
  `tests/bots/skin-integridade.sh`.

- `spawners`: nosso (issue #47), **ainda não instalado no painel**. Spawners temporários:
  o jogador mata o mob um número de vezes (estatística `Killed` do jogo), paga em
  pilas em `/spawners` ou pela `/shop` e coloca um spawner que some sozinho em 15,
  30, 45 ou 60 minutos. O tempo corre sempre, com o dono fora e com o chunk
  descarregado. Só o dono coloca e quebra; quebrar encerra, sem item nem XP, e
  explosão não tira: o bloco volta. Limites por jogador e por clan (pergunta a tag ao
  `clans`, porque o nome pode se repetir), preços, abates e ritmo em `plugins/data/spawners/config.toml`. Cobra e
  devolve pelo `basics`. O estado fica em `plugins/data/spawners/spawners.json`, com
  uma cópia em `spawners.copia.json` (se os dois se estragarem, o plugin não liga, para
  não apagar itens pagos: restaure um deles de um backup):
  não apague esse arquivo nem tire o plugin com spawner ativo, senão o bloco fica para
  sempre (antes, `/spawners listar` e `remover`, com alguém perto do lugar). Precisa do
  `clans` ligado: sem resposta dele, ninguém coloca. Cancela o pistão que moveria um
  spawner, porque o Pumpkin deixa empurrar e cada empurrão faria uma cópia. Os números dos mobs
  em `src/ids.rs` são os do registro do jogo (a API de plugins usa outra ordem):
  confira ao trocar de versão do Pumpkin, o teste `ids_dos_abates_sao_os_do_jogo`
  acusa. Comandos da administração: `/spawners listar`, `remover <jogador>`,
  `recarregar`, `abrir <jogador>` e `compra <código> <vale|cancela>`, para uma compra
  interrompida por uma queda (aparece no `listar` e no log; confira o saldo). O
  `/spawners admin` muda a venda pelo jogo: `listar`, `adicionar <mob> <classe> [nome]`,
  `remover <mob>` e `classe <classe> preco <15|30|45|60> <pilas>`, `abates <n>` ou
  `ritmo <min s> <máx s> <quantos>`. Ele grava o `config.toml` (sem os comentários), vale
  na hora e recusa chefe, mob que não existe e valor ruim; com uma entrada com erro no
  arquivo, não grava por cima. Começa com um mob por classe (vaca, cubo de magma, bruxa
  e afogado) e sem a classe Lendário; o catálogo inteiro está em `Config::catalog()`. Limite conhecido:
  o `basics` confirma a cobrança mesmo quando não consegue gravar o saldo (vale para toda a loja). Precisa de `fs.read.data` e `fs.write.data` no
  `pumpkin.toml`. Para instalar: o `.wasm`, o `config.toml`, o `pumpkin.toml` e o item
  `minecraft:spawner` da `shop.toml`, na mesma vez.

- `tools/mcbot` (ferramenta dos testes com bots, não vai para o servidor): o passo
  `recipe <número> [1 = máximo]` clica numa receita do livro de receitas (da janela aberta, ou do
  inventário sem janela), e a receita fantasma que chega aparece como `GHOST <janela> <tipo>
  [<largura>x<altura>]` (0 = sem forma, 1 = com forma, 2 = fornalha). Teste:
  `tests/bots/receita-fantasma.sh` (issue #181, patch 0093 do Pumpkin).
- `tools/mcbot`: a explosão que o servidor mostra aparece como `BURST x y z`, e `PUSHED` quando o
  servidor muda a velocidade do próprio bot. Teste: `tests/bots/wind-charge.sh` (issue #220, patches
  0097 a 0099 do Pumpkin).
- `tools/mcbot`: os dados de bloco que o servidor manda (placa, nome do baú, pistão em movimento)
  aparecem como `BEDATA x y z <tipo>`. Teste: `tests/bots/pistao-reinicio.sh` (issue #222, patch
  0100 do Pumpkin).

O `basics` oficial não pergunta ao `clans` qual é a tag, e o `clans` oficial
não tem cor de tag.

Arquivos nesta pasta (o nome no servidor é só `<plugin>.wasm`):

- `basics-0.10.1-minevates.wasm`
  sha256 `d0496c5092845379dedbac67772b0ab7b63f84435ad94589cfd693c5da9da146`
- `blocklog-0.10.1-minevates.wasm`
  sha256 `c440d66b8ca3e48708858e8edf218554cd8628d84cd85ac2f10977293624b793`
- `claims-0.10.1-minevates.wasm`
  sha256 `3d2d3b9c62cc46ac2a9edf4282432509a6dc4c63bda070d45ceb9b4b0499f08a`
- `clans-0.10.1-minevates.wasm`
  sha256 `882a2745862c7af1d26d81f649355de65f9ecc7a58e54aae6a4a643738c14313`
- `eventos-minevates.wasm`
  sha256 `274a3c44f91482c404982641e5309f7a1716c0364272c7688bf2ff38205fa960`
- `graves-0.10.1-minevates.wasm`
  sha256 `3755790eb6cf48ffc6bf29323ef07fb5cbcd9298793cc8e0e82c2de6d24103e6`
- `login-0.10.1-minevates.wasm`
  sha256 `3a5fb95d8f99250431c8cf912b2f0e026bf99156077dd93bcb80f8753ac01e4e`
- `oldpvp-minevates.wasm`
  sha256 `35929bf63fe8cdecc83179a324c9d46aba07d8e0f8ec1a7d93c95aede0768f7a`
- `perms-0.10.1-minevates.wasm`
  sha256 `11b6a021638c7c0897aca0dcbde9809c898f794d4ad8f36833e84495d8fce8ac`
- `market-0.10.1-minevates.wasm` — SHA-256 `ae089ca25e1cae072cac2da790cd7f96f171b8a4423dde2699524436707bad87`
- `regions-0.10.1-minevates.wasm`
  sha256 `baeef8120f8d9aa969565dd49adbe075689a6105f0bdac52f261cc95ea41ab99`
- `rewards-0.10.1-minevates.wasm`
  sha256 `6711ac04b65c51a459b159360f5c0f0a95d88fa424ee842b9316475efe7712cd`
- `skins-0.10.1-minevates.wasm`
  sha256 `f519dda5c9c09256eaf1497cc0b724841f71a6bed48697393fca37b903b13eed`
- `spawners-minevates.wasm`
  sha256 `752ea3fa4e4fdf109661cccf74294ccd41d8317157b29340e0bf4e3659faa497`

Na pasta `plugins/` do servidor fica um backup de cada plugin: o anterior à
última mudança (`<plugin>.wasm.bak-antes-…`) ou, nos que só foram traduzidos, o
original (`<plugin>.wasm.oficial-0.10.1.bak`). Os originais de `basics`, `clans`
e `graves` foram apagados em 12/12/2026: estão no commit `758fd35`. Um backup
só é ignorado pelo Pumpkin se o nome não terminar em `.wasm`.

## Ao atualizar a coleção

1. Veja se a versão nova já faz isso sozinha (tag do clan no chat, cor da tag).
   Se fizer, use os oficiais e troque `{clan}` no `chat-format` pelo que a
   versão nova pedir.
2. Se não, leve as nossas alterações para a versão nova e compile. Na raiz do
   repositório do Minevates:

       git diff 758fd35 HEAD -- plugins > /tmp/minevates.patch   # nossas alterações
       # troque o conteúdo de plugins/ pelo da versão nova (sem a pasta .git)
       git add -A plugins && git commit -m "vendor: pumpkin-plugins <versão nova>"
       git apply --3way /tmp/minevates.patch
       cd plugins
       rustup target add wasm32-wasip2
       cargo test -p clans -p basics -p graves -p login -p oldpvp -p market
       RUSTFLAGS="--remap-path-prefix=$HOME=/build" cargo build --release --target wasm32-wasip2 -p basics -p clans -p graves -p login -p oldpvp -p market
       # resultado: plugins/target/wasm32-wasip2/release/{basics,clans,graves,login,oldpvp,market}.wasm

   Depois do commit, troque `758fd35` neste texto pelo hash do novo commit
   "vendor".

3. Atualize sempre `basics` e `clans` juntos (sem o par, o `/cc` some ou fica com dois donos). O `oldpvp` só depende da API de
   plugins do Pumpkin: recompile se uma versão nova do Pumpkin não carregá-lo.
4. Se voltar ao `basics` oficial, tire `{clan}` do `chat-format`, senão o
   texto `{clan}` aparece literalmente no chat. Se voltar ao `clans` oficial,
   as cores escolhidas são ignoradas (o campo `color` em `clans.json` sobra,
   sem efeito).

Uma cópia deste aviso fica na raiz do servidor, em `LEIA-ANTES-DE-ATUALIZAR.txt`.
