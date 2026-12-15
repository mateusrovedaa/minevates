# Minevates: plugins modificados (leia antes de atualizar)

Nenhum plugin do servidor é o oficial puro. Dez são a versão 0.10.1 da coleção
https://github.com/artmasster/pumpkin-plugins com alterações nossas: `basics`, `clans`
e `graves` mudam de comportamento (marcado no código com `MINEVATES PATCH`), e
`blocklog`, `claims`, `login`, `perms`, `regions`, `rewards` e `skins` só foram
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
- `basics`: `/p <mensagem>` (ou `/perto`) fala só com quem está no mesmo mundo a até
  `local-chat-radius` blocos (padrão 100), marcado `[Perto]`; não vai para o Discord e o
  blocklog guarda como `[perto]`. O chat normal continua global. (`/s` é do `/tphere`.)
- `clans`: fora de guerra a arena é aberta para visita; durante a guerra, quem não luta
  recebe um aviso e um `/spawn` a cada 10 s (antes, a cada segundo, sempre, o que dava
  flood porque o `/spawn` espera 3 s parado).
- `clans`: o clan que vence a guerra é o campeão até a próxima guerra com resultado: a tag
  aparece com ★ dourada no chat (`campeao` em `clans.json`). `guerra-premio-itens` (lista,
  como no `/give`, ex.: `["minecraft:enchanted_golden_apple 1"]`) é dado a cada lutador do
  clan vencedor, vivo ou não. Os comandos `abrir`/`fechar` da arena também ligam e desligam o
  PvP da região `arena` (`rg flag arena pvp allow|deny`), que fica negado fora da luta para a
  visita. Teste: `tests/bots/guerra.sh`.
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
  interrompida por uma queda (aparece no `listar` e no log; confira o saldo). Limite conhecido:
  o `basics` confirma a cobrança mesmo quando não consegue gravar o saldo (vale para toda a loja). Precisa de `fs.read.data` e `fs.write.data` no
  `pumpkin.toml`. Para instalar: o `.wasm`, o `config.toml`, o `pumpkin.toml` e o item
  `minecraft:spawner` da `shop.toml`, na mesma vez.

O `basics` oficial não pergunta ao `clans` qual é a tag, e o `clans` oficial
não tem cor de tag.

Arquivos nesta pasta (o nome no servidor é só `<plugin>.wasm`):

- `basics-0.10.1-minevates.wasm`
  sha256 `746ff44c4721c6e1e8bae64527850983776e38f736dad2cfe53722cf024ca8a3`
- `blocklog-0.10.1-minevates.wasm`
  sha256 `8ea2f5296251850404e7d407a8dcfd249ed4ae31afffbfc2a881226a5f30ba24`
- `claims-0.10.1-minevates.wasm`
  sha256 `c4385e74cf544b877cf01d5aaff5ff2d043c429c363415d3cf4c26157a89aa8c`
- `clans-0.10.1-minevates.wasm`
  sha256 `2924f48818e359c5f86c492d2fe738caebe775915ba8e57a2a5d924731d0eebd`
- `eventos-minevates.wasm`
  sha256 `88ae669e006d37285b59898213a823d8b825c21e25aaac65ae34b2bbc276a2ad`
- `graves-0.10.1-minevates.wasm`
  sha256 `1687af84ad9c8c395f298f950b8a5a43beec0f82b4555584754b36364d3f9e8d`
- `login-0.10.1-minevates.wasm`
  sha256 `b7f24373d9af45228ca431e8cf7890ce90913745a044272db6d213675e4370f7`
- `oldpvp-minevates.wasm`
  sha256 `35929bf63fe8cdecc83179a324c9d46aba07d8e0f8ec1a7d93c95aede0768f7a`
- `perms-0.10.1-minevates.wasm`
  sha256 `11b6a021638c7c0897aca0dcbde9809c898f794d4ad8f36833e84495d8fce8ac`
- `regions-0.10.1-minevates.wasm`
  sha256 `a931766a6f406e252b20399fc3c43d63ab09d4da7755fef5b76e212827d6ab3f`
- `rewards-0.10.1-minevates.wasm`
  sha256 `6711ac04b65c51a459b159360f5c0f0a95d88fa424ee842b9316475efe7712cd`
- `skins-0.10.1-minevates.wasm`
  sha256 `987ef39c9cce52cb014c00970de271435d86cdd25337982624293094eb5f3bee`
- `spawners-minevates.wasm`
  sha256 `fd25f328418ec1aeca10483d1266700910e40e1f4ef50c54922e490aa6ded1a2`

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
       cargo test -p clans -p basics -p graves -p oldpvp
       cargo build --release --target wasm32-wasip2 -p basics -p clans -p graves -p oldpvp
       # resultado: plugins/target/wasm32-wasip2/release/{basics,clans,graves,oldpvp}.wasm

   Depois do commit, troque `758fd35` neste texto pelo hash do novo commit
   "vendor".

3. Atualize sempre `basics` e `clans` juntos. O `oldpvp` só depende da API de
   plugins do Pumpkin: recompile se uma versão nova do Pumpkin não carregá-lo.
4. Se voltar ao `basics` oficial, tire `{clan}` do `chat-format`, senão o
   texto `{clan}` aparece literalmente no chat. Se voltar ao `clans` oficial,
   as cores escolhidas são ignoradas (o campo `color` em `clans.json` sobra,
   sem efeito).

Uma cópia deste aviso fica na raiz do servidor, em `LEIA-ANTES-DE-ATUALIZAR.txt`.
