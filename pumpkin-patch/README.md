# Pumpkin do Minevates

O binário `pumpkin` do painel é o commit `5a392a8e4` do Pumpkin com estes
patches, em ordem (veja a seção "Binário do servidor" do
`plugins-patch/LEIA-ANTES-DE-ATUALIZAR.md`).

Para gerar de novo, num Mac com `zig` (brew) e `cargo-zigbuild`:

    git clone https://github.com/Pumpkin-MC/Pumpkin && cd Pumpkin
    git checkout -b minevates 5a392a8e4
    git am ../minevates/pumpkin-patch/*.patch
    rustup target add x86_64-unknown-linux-gnu
    CARGO_PROFILE_RELEASE_STRIP=none cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.31 -p pumpkin

O binário sai em `target/x86_64-unknown-linux-gnu/release/pumpkin` (cerca de
25 minutos).

O binário de 15/12/2026 com os patches 0001 a 0035, no painel desde o reinício das 11h de 15/12, tem sha256
`66ccc719d426b47505869aa645a0267a1ad4d6d5e0f62fd169c7d00330c0954c`: 0033 a tela do beacon abre (issue #44). O bloco não entregava nada
para a tela, e o clique falhava calado. Segue o `BeaconMenu` do jogo oficial: a tela recebe os
níveis da pirâmide e os efeitos (sem isso os botões ficam apagados), os números dos efeitos
começam em 0 (estavam um acima, e escolher velocidade desconectava o jogador), e a barra de
pagamento é da tela de cada jogador e volta para o inventário ao fechar. Teste:
`tests/bots/beacon.sh`.
0034 o Wither nasce com o T montado em qualquer direção, deitado ou de cabeça para baixo, como no
jogo oficial (só valia em pé; issue #46). 0035 trilho fica em cima de funil, caldeirão e
composteira: o jogo oficial só pede a borda do topo do bloco de baixo (issue #45); no funil o
jogador põe agachado, senão abre a janela dele. Testes: `tests/bots/wither.sh` e
`tests/bots/trilho-funil.sh`.

O binário de 16/12/2026 com os patches 0001 a 0036 e 0040 a 0051 tem sha256
`aebc67f549df534cf37af3cdcad51dfb8950e869ddd02751c78fafa7c059380f` (rodada 3 da issue #81).
0047 o aldeão guarda a cama em que dorme ao salvar (`sleeping_pos`, como no jogo oficial): o que
dormia num reinício ou ao descarregar o chunk voltava acordado e a cama ficava ocupada para
sempre; nenhum aldeão pegava a cama de novo e a farm de ferro parou em 16/12. 0048 (PR #84) o
aldeão guarda a bancada ao recarregar o chunk e repõe as trocas depois de reiniciar, e o tempo de
jogo (`Time` no `level.dat`) continua depois de reiniciar em vez de voltar a 0. 0049 (PR #62)
itens iguais no chão viram um item só com a quantidade (`group_dropped_items`, desligado por
padrão), sem juntar itens que não empilham nem passar do que cabe no NBT; com 1000 itens no chão,
entidades de 2,9 para 0,9 ms. 0050 `/perfil auto <min>` e `/perfil lento <ms>` começam
desligados e ligam e desligam por comando, guardados em `logs/perfil/config.txt` (antes era um
relatório a cada 10 min e todo tick acima de 250 ms no log, mesmo com o servidor vazio). 0051
monstro a mais de `monster_despawn_vertical` blocos (64 no nosso `pumpkin.toml`, 0 = jogo
oficial) acima ou abaixo do jogador mais perto não nasce nem fica, como o `despawn-ranges`
vertical do Paper: as cavernas escuras embaixo da base tomavam o limite de monstros e nada
nascia perto dos jogadores. Testes: `tests/bots/cama-reinicio.sh`, `aldeao-reposicao.sh`,
`agrupar-itens.sh`, `agrupar-itens-coleta.sh`, `perfil.sh` e `monstro-vertical.sh`.

0052 (issue #91, ainda não está no painel) a pesca funciona: a boia nunca rodava o tick básico de
entidade, então não sabia que estava na água; afundava até o fundo, ficava parada como no chão e
nenhum peixe mordia. Segue o `FishingHook` do jogo oficial: a boia boia na superfície, o peixe
demora de 5 a 30 s para vir (menos com Isca, mais sem céu aberto, mais rápido na chuva), deixa o
rastro na água e morde por 1 a 2 s, quando a boia afunda e puxar traz o item. A boia some depois
de 1 min parada no chão e quando o dono guarda a vara, morre, sai ou se afasta mais de 32 blocos.
Teste: `tests/bots/pesca.sh` (o `mcbot` ganhou o passo `fish`, que puxa quando a boia avisa que o
peixe mordeu).

0055 (issue #95, no painel desde 17/12) `/perfil vigia <s>`: quando o tick de um mundo, os
pacotes de um jogador ou o tick de uma entidade ficam parados por `<s>` segundos, a thread recebe
um sinal e a pilha dela vai para o log como `pumpkin+0x...` (um registro por travamento, no
máximo 10 por hora; desligado por padrão e guardado em `logs/perfil/config.txt`). Serve para
achar onde o servidor trava por vários segundos (golem da farm, fase "pacotes"). O binário sai
com a tabela de símbolos (`CARGO_PROFILE_RELEASE_STRIP=none`, também no deploy automático; sem
isso o zig tira os nomes) e os endereços se traduzem com o próprio binário do painel:
`tools/vigia_simbolos.py`. Na farm real à noite o tick ficou igual com a vigia
ligada e desligada (6,1 a 7,2 ms nos dois). Testes: `tests/bots/vigia.sh` e
`tests/bots/troca-aldeao.sh` (o `mcbot` ganhou o passo `trade`).

Ainda não está no painel: a vigia passa a registrar também todas as outras threads do servidor
logo depois da que travou (só no Linux, uma linha por pilha, com as threads de pilha igual
agrupadas). O primeiro travamento pego em 17/12 mostrou o tick esperando a resposta de um plugin
a um evento (água escorrendo, jogador andando ou clicando) em plugins diferentes ao mesmo tempo;
a pilha das outras threads mostra quem segurava os plugins. Teste: `VIGIA_LINUX=1
tests/bots/vigia.sh` com o binário Linux (no Mac, pelo podman).

0056 (issue #118, ainda não está no painel) quem desce do happy ghast com shift fica em pé em
cima dele. Pilotando, o cliente manda no mesmo tick o shift e a posição nova do ghast, e o
Pumpkin descia o jogador assim que lia o shift: o topo vinha da posição anterior do ghast, e a
nova era ignorada porque o jogador já não pilotava. Com o ghast subindo, o jogador começava
dentro do ghast que o cliente via e caía atravessando. Segue o `Player.rideTick` do jogo oficial:
o shift só marca o agachamento, e a descida é no tick do jogador, depois dos pacotes do tick. O
aperto do shift fica guardado até esse tick, junto com o veículo em que o jogador estava, para
um toque rápido (apertar e soltar antes dele, com o tick lento) não se perder; um toque dado a pé
não tira o jogador de um veículo que ele montou logo depois.
Vale para todo veículo (cavalo, barco, porco...), que agora também fica onde o cliente o deixou.
Teste: `tests/bots/ghast-descer.sh` (o `mcbot` ganhou o passo `vehicle`, que manda a posição do
veículo como um cliente pilotando).

0057 a 0059 (issue #95, ainda não estão no painel) o tick não fica mais parado esperando plugin.
As pilhas da vigia de 17 a 19/12 (41 travadas acima de 1 s em 55 h, a pior de 55 s, com 0 ou 1
jogador) mostravam o tick parado em `PluginManager::fire_blocking`, esperando a resposta de um
evento (golem na lava da farm, jogador andando ou clicando, água escorrendo, aldeão colhendo), em
plugins diferentes ao mesmo tempo. Causa: toda chamada a um plugin WASM 0.1 (evento, comando,
tarefa agendada) passa por uma trava única para todos os plugins (`RootAdmission`, um semáforo de
1 em fila), e o `fire_blocking` esperava sem limite. Uma chamada lenta de qualquer plugin, ou os
workers do Tokio ocupados, paravam o tick pelo tempo todo. 0057 a tarefa repetida de um plugin
pula a vez enquanto a anterior ainda está na fila ou rodando (antes uma nova entrava na fila a
cada período, sem limite, e o evento do tick esperava atrás de todas). 0058 prazo para os
plugins responderem a um evento disparado do tick: `event_deadline_ms` (200, 0 = sem limite) na
seção `[plugins]` do `pumpkin.toml`. Passou do prazo, o evento segue como os plugins que já
responderam deixaram; se faltou um dos `cancel_on_deadline` (`claims`, `regions`, `login`,
`clans`), o evento é cancelado (bloco não quebra, dano não entra, login não passa). A chamada que
já estava rodando termina sozinha, mas a resposta dela é jogada fora, então não mexe no evento
depois. No segundo seguinte cada evento espera no máximo 10 ms, e nada enquanto a mesma chamada
segura a trava. O prazo é contado com a própria thread do tick parada (`park_timeout`), então vale
mesmo com todos os workers do Tokio ocupados (o `tokio::time::timeout` não dispara nesse caso; o
teste `deadline_holds_with_every_tokio_worker_busy` falha com ele). Um aviso por travada no log
(no máximo 20 por hora): `[plugins] prazo de evento estourado: <evento> esperou <ms> por <plugins>
(o lock dos plugins esta com <plugin> ha <ms>); evento cancelado|segue`, que diz qual plugin
segurava a trava. 0059 o `EntityDamageEvent` só sai quando o golpe passa pelo tempo de
invulnerabilidade, como no Bukkit (o golem na lava disparava um por tick nos plugins; um golem na
lava: 91 eventos em 10 s antes, 10 depois), e o `latest.log` ganha a hora no começo de cada linha
(`logging.timestamp` só valia para o console).

Medido no Mac (binário sem LTO, `tests/bots/plugins-carga.sh`: os 13 plugins, 6 bots andando,
golems na lava, água escorrendo, 60 s) com um plugin travando 4 s a cada 10 s (gancho de teste,
fora do patch): antes 10 travadas da vigia, pior tick 4,06 s, média 18 a 31 ms; depois nenhuma
travada, pior tick 212 ms, média 3,3 ms. Sem plugin travado, tick médio igual dentro do ruído
(antes 6,1 e 6,6 ms, depois 6,6 e 7,3 ms) e nenhum prazo estourado. Testes: unitários
(`cargo test -p pumpkin-core plugin::`, `-p pumpkin-wasm-host-common`), `tests/bots/plugins-carga.sh`,
`vigia.sh` e `todos-plugins.sh` (a falha "Eve nao quebra" é a mesma no binário antigo).

O binário de 16/12/2026 com os patches 0001 a 0036 e 0040 a 0046 tem sha256
`3e141b23a660952234b180d3fd4b31ee878d36528296abc942e9dadf4c6bf715`, no painel desde o reinício
das 2h de 16/12 (rodada 2 da issue #81). 0046 a distância até a vila (aldeão e iron golem fora de
vila decidem para onde andar por ela) olhava seção por seção, camada por camada até 6 seções
(377 consultas sem vila, pedidas para 125 seções a cada passeio), e montava o caminho do arquivo
da região a cada consulta: cerca de 20 ms por aldeão na farm de ferro, à noite. Agora olha só as
seções que têm POI nas regiões ao alcance (mesma distância, conferida contra a busca antiga num
teste), e monta o caminho só ao carregar a região. No mundo real da farm, à noite: aldeão de
116 µs para 30 µs em média e pico de 20,8 ms para 0,8 ms; entidades de 8,3 ms para 2,8 ms
(`HORA=20000 tests/bots/farm-real.sh`).

O binário de 16/12/2026 com os patches 0001 a 0036 e 0040 a 0045 tem sha256
`491af749de0f2b8c3d45519392fafb6aaa0efe2d7d1151de17b4d5d5e083cd08`, no painel da madrugada de
16/12 até as 2h (rodada 1 da issue #81, contra o lag da farm de ferro). 0045 mudança de
bloco que outro mob ou um jogador faz (abrir um portão, uma porta) só marca os mobs cujo caminho
passa perto; a busca de caminho roda no próximo tick de cada um, e não dentro do clique. Antes, um
clique num portão em cima da farm rodava na hora a busca de todos os aldeões em pânico, e o
servidor parou 6 vezes por até 11 s em 16/12. O limite do jogo oficial (uma busca a cada 20
ticks por mob) continua. 0043 no Hard o zumbi pode chamar reforço, que nasce a até 40 blocos: o
Pumpkin tratava isso como alcance global e rodava todas as entidades do mundo numa thread só;
agora a ilha do zumbi tem 40 blocos. 0044 mob montado (zumbi no barco, aldeão no carrinho) roda
junto com o veículo na ilha dele, em vez de forçar o mundo todo em série. Testes de unidade nos
patches e `tests/bots/farm-real.sh` (mundo real da farm baixado do servidor, fora do repo) e
`tests/bots/ferro-perf.sh` (farm de 4 pods montada pelo teste).

O binário de 15/12/2026 com os patches 0001 a 0036, 0040, 0041 e 0042 tem sha256
`84cc445c5476adb8b6b8abb982f8bb974abbb814f827ffda3dd03a50aa161cce` (no painel das 23h50 de 15/12
até a madrugada de 16/12). O 0041 ganhou o relatório completo: tempo por tipo de entidade e block entity, chunks
mais caros com o jogador mais perto, ticks de entidade mais lentos com posição, o que força as
entidades em série (montados, minecarts, alcance global) com posição, spawn natural contra o
limite do mundo e o de cada jogador, e o pior tick da janela. `/perfil` grava o relatório em
`logs/perfil/` e uma linha em `logs/perfil/resumo.csv`; `/perfil ver` mostra sem zerar; `/perfil
auto <min>` grava sozinho (10 min ao ligar, 0 desliga). Tick de mundo acima de 250 ms vai para o
log com as fases. 0042 o iron golem nasce com uma camada de água nos pés, como no jogo oficial
(`IronGolem.checkSpawnObstruction` olha o bloco dos pés sem o fluido; PR #90, issue #88). O
Pumpkin recusava água nos três blocos, então farm de ferro com piso de água corrente nunca
recebia golem. Os dois blocos acima dos pés continuam sem poder ter água. Teste de unidade no
patch (`golem_spawns_in_one_layer_of_water_but_not_under_it`) e `tests/bots/golem-agua.sh`.

O binário de 15/12/2026 com os patches 0001 a 0036, 0040 e 0041 (a primeira versão do `/perfil`)
tem sha256 `1dfa64afda0f9870b87d8b33608e621fa4193ce0ba98b4b077b283ff797bf8a1`, no painel do
reinício das 22h28 de 15/12 até o da noite. 0041 `/perfil` (console, op 4; issue #81): tempo médio e máximo de cada fase do
tick por mundo desde o `/perfil` anterior (pacotes, chunks ativos, chunks com block ticks, fluidos,
random ticks, clima e spawn natural, jogadores, entidades, rastreio, block entities, carregar
chunks), as contagens (entidades, chunks ativos e carregados, block entities, ticks agendados), as
entidades por tipo e o motivo de as entidades rodarem em série. Custa umas dezenas de locks sem
disputa por tick. Ler pelo `tools/painel.py console perfil`. Teste: `tests/bots/perfil.sh`.

O binário de 15/12/2026 com os patches 0001 a 0036 e 0040, no painel do reinício do fim da
tarde de 15/12 até as 22h28, tem sha256 `51cea6d71808da3f9ee81b44ee6f00d44740bf47a51d510ec58d667baa1086cb`
(0037 a 0039 ainda estão em revisão, nos PRs #62, #63 e #64).
0036 a barra de evento não derruba mais quem sai e volta (issue #58). O Pumpkin
guardava o jogador na lista da barra depois que ele saía; na volta não mandava a barra de novo,
mas mandava as atualizações dela, e o jogo caía com "Packet handling error" (BossHealthOverlay),
de novo a cada volta, até o evento acabar. Agora cada conexão sabe quais barras o jogo dela tem:
atualização de barra que ele não tem não sai, e quem volta recebe a barra outra vez. Vale para
todas as barras (eventos, anúncios do basics, dragão, invasões). Teste: `tests/bots/barra-volta.sh`.

0040 (dupe ao dropar do slot de resultado do craft, PR #61; travou o servidor em 15/12). Com
Q no resultado da mesa de trabalho (ou do 2x2 do inventário), o slot continuava mostrando o
item depois de gastar os ingredientes, e o Q seguinte dropava outro sem gastar nada; o Ctrl+Q
ficava dropando sem parar. Agora o resultado é refeito logo depois de gastar os ingredientes,
como no jogo oficial (`CraftingMenu.slotsChanged`): o Ctrl+Q dropa só o que os ingredientes dão.
Sem chave de configuração, porque é correção de bug. Teste: `tests/bots/mesa-ctrl-q.sh`.

Ainda não está no painel: 0037 o mob convertido continua no veículo, como no jogo oficial (`ConversionType.SINGLE`). Antes, aldeão infectado por zumbi dentro de um
minecart virava zumbi-aldeão fora do carrinho; o mesmo valia para o raio (aldeão vira bruxa, porco
vira piglin zumbi) e as outras conversões. Teste: `tests/bots/conversao-carrinho.sh`.

Ainda não está no painel: 0023 corrigido (PR #66). Quando um plugin abria outra tela no
`InventoryOpenEvent` (por exemplo, um cortador de pedra com itens), a tela que o jogador abriu
tomava o lugar dela sem fechá-la, e os itens que estavam nela sumiam. Agora essa tela é fechada
antes e os itens voltam para o inventário, como no PR #4525 do Pumpkin. Sem plugin que faça
isso, nada muda para quem joga. Teste de unidade:
`reopened_screen_returns_stonecutter_input_before_replacement`. O mesmo PR faz os testes do
pumpkin-core voltarem a compilar (0023) e deixa um teste do 0001 sem depender de tempo.

O binário de 13/12/2026 com os patches 0001 a 0032 tem sha256
`a884a44041d896a0e94df6f2c8c40bcac85497201cc59d0acad231e6030f3f6d`: 0031 o limite de spawn natural conta só os
mobs em chunks que algum jogador vê (antes contava todo bicho na memória, até os parados longe,
e com muitos deles nenhum bicho pacífico nascia), 0032 salva no disco e tira da memória as
entidades de chunks que nenhum jogador vê (bichos e itens gerados na borda da visão ficavam para
sempre na memória, parados). Os dois têm chave na seção `[world]` do `pumpkin.toml` do painel,
lida só ao ligar (mudar exige reiniciar): `spawn_cap_only_near_players` (0031) e
`unload_entities_outside_view` (0032), as duas `true` por padrão; `false` volta ao comportamento
antigo. O Pumpkin escreve as duas no `pumpkin.toml` na primeira vez que liga com este binário.
Antes, o de 13/12/2026 com os patches 0001 a 0030 tinha sha256
`4998f4fa2018080dd82f6d7a6c0c7ecece1d13df26c9ea66e638568135f991e9`: 0023 stonecutter, 0024
água parada sobre fonte ou coluna de bolhas escorre, 0025 a mesa de encantamento aceita 1 item
(shift+clique encantava a pilha inteira de livros), 0026 flechas de stray/bogged vêm com
poção (`set_potion`), 0027 sair do jogo ou teleportar dormindo desocupa a cama e o loot de
bloco sabe quem quebrou (a camada de neve não dropava bola), 0028 vidro, folhas, grade de cobre e raízes de mangue
não sufocam (aldeões em cercado de vidro tomavam dano), 0029 defumador e alto-forno cozinham na metade
do tempo (as receitas do 26.3 davam 200 ticks pros três), 0030 minério de redstone e blocos de sculk
dão XP. O de 13/12/2026 com os patches 0001 a 0022 tem sha256
`b46d8878fdb637ef758b9579dfdcea56b48c9ac18d19454736ce9413659872b1`: 0017 não manda
partícula que precisa de dados sem os dados (as do eyeblossom e do creaking derrubavam
o cliente com "Failed to decode packet level_particles"), 0018 shulker não some quando
ninguém está perto (as End Cities ficavam vazias), 0019 e 0022 encantam o loot dos baús
(`enchant_with_levels` e `enchant_randomly`, com a mesma escolha de encantamentos do
jogo oficial), 0020 a mesa de encantamento volta a dar mais de um encantamento como no
jogo oficial, 0021 barco pega mobs que encostam nele. O de 12/12/2026 com os patches
0001 a 0016 tem sha256
`e23247b2ef6ec4dcda1d34cde7b9a1bb516679ba043d26320197406003d1f394`: 0015 faz escorrer
a água e a lava que a geração deixou paradas ao lado de ar (cavernas, ravinas), na
primeira vez que cada chunk carrega; 0016 não deixa fluido atravessar face cheia (escada
ou laje com água segura o lado fechado). O anterior, com 0001 a 0014, tinha sha256
`834642bc25a2d1895c4b25258ea361d16528a77d1e7e891c009d5a38f5b49e4f`: 0013 cancela o clique
numa entidade que sumiu enquanto os plugins tratavam o clique (antes, panic "entity not found"
derrubava o servidor, como em 10/12 e às 13h17 de 12/12), 0014 manda de novo a barra de XP
depois de trocar de mundo (parecia que o XP sumia no portal). 0011 mostra
a boia da vara de pesca, 0012 grava a lista de portais no salvamento automático
e relê os chunks perto do destino antes de procurar (portal duplicado depois de
um Kill). O de 10h12 (0001 a 0010) tinha
`e841b837a00f65ba45f5e17454b2037812a5010e2b4c1596c49645544230b05f`. O
anterior (0001 a 0003), `67e7f2cb03f793b30a66b92a1130305eed5c4123f907478a960755547cb56a12`,
ficou no painel como `pumpkin.bak-12-12`.

0053 (ainda não está no painel) hora e clima certos depois de trocar de mundo: o cliente refaz o
mundo ao passar por um portal ou renascer e esquece a chuva, e o relógio do dia só ia no login ou
num `/time` (e só para quem estava naquele mundo). Quem entrou no Nether via a hora do Nether no
overworld, e quem estava no Nether quando a noite passou continuava de noite ao voltar. Segue o
`PlayerList.sendLevelInfo` do jogo oficial: depois do respawn vão o relógio e, se chove, a chuva
e o trovão. Teste: `tests/bots/hora-chuva-portal.sh` (o `mcbot` mostra `TIME` e `GAMEEVENT`).

0054 (issue #103, ainda não está no painel) pisar na plantação passa pela proteção: quando um
jogador cai na terra arada e ela ia virar terra, o Pumpkin dispara o `BlockBreakEvent` da terra
arada, e se um plugin cancelar ela continua. O `claims` já recusa a quebra em terreno de outro e
na faixa de um clan pacífico, com o mesmo aviso e o alerta para a staff; o `blocklog` registra
quem pisou. Teste: `tests/bots/plantacao-pisoteio.sh` (o `mcbot` ganhou o `move ... 0`, que move
no ar para o servidor contar a queda).

0060 a 0065 (bugs relatados pelos jogadores em 17 a 19/12, ainda não estão no painel):

- 0060 os barris das trial chambers vêm com loot: o barril do Pumpkin descartava o `LootTable` ao
  carregar e saía vazio (os do corredor usam `chests/trial_chambers/corridor`, os do cruzamento
  `intersection_barrel`). Agora guarda o loot pendente e enche na primeira abertura, como o baú
  (`RandomizableContainerBlockEntity` do jogo oficial). Os baús das trial chambers já vinham com
  loot.
- 0061 Passos Profundos funciona (issue #113): o efeito `attributes` dos encantamentos vira
  modificador de atributo enquanto o item está no slot do encantamento, como o
  `EnchantmentAttributeEffect` do jogo oficial. Sem isso o cliente nunca recebia o
  `water_movement_efficiency` e nadava na velocidade normal. Os outros encantamentos com
  `attributes` também ganham o atributo (Agilidade, Respiração, Afinidade Aquática, Proteção contra
  Explosões e Fogo, Golpe Cortante); Agilidade vale no cliente, os outros dependem de o Pumpkin ler
  o atributo. Backport dos dados do upstream #5009 e da parte de atributos do #5044 (a Eficiência
  continua com o código que já existia).
- 0062 o cofre (vault) das trial chambers funciona: ele não tinha tick, então ficava apagado e
  recusava toda chave. Segue o `VaultBlockEntity.Server` do jogo oficial: acende quando chega a 4
  blocos um jogador que ainda não abriu, apaga a 4,5; a chave abre, 14 ticks depois solta a
  recompensa pela frente, um item por segundo, e apaga. Quem já abriu fica gravado
  (`rewarded_players`, até 128) e não abre de novo, nem depois de reiniciar (antes a lista era só
  da memória). Não faz o item girando dentro nem as partículas até o buraco da chave.
- 0063 quem dorme aparece na cama para os outros e levanta ao lado dela (issue #106): o servidor
  mudava a posição de quem deitava sem avisar ninguém, e os outros viam o jogador deitado no chão
  e depois dentro do chão até sair e entrar. Agora manda a posição para quem vê ao deitar e ao
  levantar, e levanta num bloco livre ao lado da cama (`BedBlock.findStandUpPosition`), como o
  upstream #5027.
- 0064 andaime em andaime estende a estrutura (issue #114), como o `ScaffoldingBlockItem` do jogo
  oficial: na lateral vai para o topo da coluna, no topo cresce para onde o jogador olha (até 7
  blocos), agachado vai na face clicada. Antes ia para o lado do bloco clicado, como bloco comum.
- 0065 pistão não empurra bloco com block entity (issue #67): spawner, baú de cobre, estante,
  placa, estandarte, ninho de abelha e fogueira das almas eram empurrados e perdiam o conteúdo,
  porque o Pumpkin procurava o nome do bloco na lista de tipos de block entity. Agora segue o
  `PistonBaseBlock.isPushable`: `!state.hasBlockEntity()`.

Testes: `tests/bots/trial-chamber.sh` (barril, baú de controle e cofre),
`passos-profundos.sh`, `cama-posicao.sh` (o `mcbot` ganhou o passo `leavebed` e, com
`MCBOT_META=1`, a linha `SYNC`), `andaime.sh` e `pistao-entidade.sh`; testes de unidade do cofre
em `vault.rs`.

0066 (issue #89, ainda não está no painel) os eventos de explosão, pistão e fogo dizem o mundo:
`BlockExplodeEvent`, `EntityExplodeEvent`, `ExplosionPrimeEvent`, `BlockPistonExtendEvent`,
`BlockPistonRetractEvent` e `BlockIgniteEvent` ganham o campo `world`, preenchido onde são
disparados. Sem ele, o `regions` e o `claims` protegiam a área nas mesmas coordenadas em todos
os mundos: a região do spawn do overworld barrava explosões no End perto de 0,0 (o End Crystal
não explodia) e um Terreno do overworld barrava TNT e pistão no Nether. Os registros da API v0.1
dos plugins wasm não podem ganhar campo sem quebrar todo plugin já compilado, então o mundo chega
por uma função que já existe: dentro do handler, `server.get_world_by_name("minevates:event")`,
no `server` que o handler recebeu, devolve o mundo do evento (também para `BlockBurnEvent` e
`BlockSpreadEvent`, que já o tinham). Plugin antigo não pergunta e não muda; plugin novo num
Pumpkin sem o patch recebe `None` e faz como antes. Os plugins nativos leem `event.world`. Só a
API v0.1 (a dos nossos plugins) responde; a v0.2 compila com o campo novo mas não responde.
Teste: `tests/bots/explosao-mundo.sh`.

0075 (issue #95) os dados dos plugins ficam em memória e uma thread do servidor os copia para o
disco. Na partida, `plugins/data/<plugin>` é copiada para `/tmp/minevates-dados/<plugin>` (o
`/tmp` do container é `tmpfs`, 100 MB no painel) e o plugin passa a ler e gravar lá. A cada 1 s e
ao desligar, a thread `espelho` copia para o disco o que mudou na memória (arquivo temporário e
depois renomeia) e para a memória o que mudou só no disco (o editor do painel continua valendo),
a não ser que o plugin grave o arquivo durante a cópia; mudou dos dois lados, vale a memória;
apagar segue para o outro lado. Mesmo assim, editar pelo painel um arquivo que o plugin também
grava (saldos, claims, contas) pode perder uma das duas mudanças: edite esses com o servidor
desligado. Um plugin que confirma algo só depois de gravar (o `withdraw` do Basics, #74) passa a
confirmar com a gravação em memória: se o processo for morto antes da cópia, a confirmação vale e
a gravação some. Uma pasta acima de 16 MB
(o blocklog) fica no disco, assim como as que passarem de 48 MB no total; esse plugin ganha uma
segunda pasta, `fila`, em memória: grava ali arquivos `.lote` com o que acrescentar e a thread os
acrescenta aos arquivos do disco, em ordem. Só a thread espera o disco, sem segurar a trava dos
plugins. Desliga sem `tmpfs` em `/tmp`, fora do Linux ou com um arquivo `dados-no-disco` na pasta
do servidor. Se o processo for morto à força, perde as gravações dos plugins do último segundo,
ou todas desde o começo de uma travada do disco, se ela ainda durar; desligar normalmente espera
a cópia final (que sai no console: `[espelho] copia final para o disco: 0 falha(s)`). O log avisa
quando os dados passam de 30 s sem chegar ao disco (disco parado ou a thread morreu: outra thread
vigia) e quando voltam, e quando a memória passa da metade. No laboratório, com o disco de logs, dados e mundo congelado 15 s
(`dmsetup suspend`) e bots jogando: antes, o blocklog segurou a trava o congelamento inteiro, o
chat parou 13 a 15 s e quem tentou entrar só entrou com o disco de volta; com o 0075, o chat
parou no máximo 3 s, quem chegou entrou e se registrou durante o congelamento e nenhum plugin
segurou a trava por mais que o tempo de calcular a senha do registro (cerca de 250 ms). O
mesmo com o blocklog acima de 16 MB, gravando pela fila. Testes de unidade em `espelho.rs`
(cópia nos dois sentidos, fila em ordem, caminho para fora da pasta recusado).

0101 (issue #224, ainda não está no painel) o observador vê o pistão esticar, a cabeça sair e o
bloco empurrado chegar, como no jogo oficial. O `World::set_block` pulava a atualização de forma dos
vizinhos em toda escrita com `MOVED`, e o observador só reage a ela; no jogo oficial
(`Level.setBlock`) só a flag `UPDATE_KNOWN_SHAPE` (16) pula, e o pistão a usa só onde quer. Agora só
`UPDATE_KNOWN_SHAPE` pula, e as escritas que o jogo oficial faz com 16 passam a usá-la: os lugares
antigos que viram ar ao empurrar (82), o bloco em movimento que termina em ar (84) e a estrutura do
gametest. Com isso voltam a funcionar relógio de pistão com observador e farm que observa o pistão;
máquina voadora ainda depende do pulso de 2 ticks do pistão grudento (#225). Teste com bots `tests/bots/observador-pistao.sh`: três observadores olham para o
pistão, para onde a cabeça vai e para onde a pedra empurrada para, cada um com um pistão atrás; sem o
0101 nenhum dispara. O tick agendado da redstone ainda roda 1 game tick atrasado (#225).

0100 (issue #222, ainda não está no painel) o pistão e o bloco empurrado não somem mais quando o
chunk é salvo no meio do movimento. Enquanto o pistão anda (uns 2 ticks), o lugar fica com um bloco
em movimento (`moving_piston`) que guarda o bloco que carrega: o próprio pistão ao recolher, a pedra
empurrada e a cabeça ao esticar. O Pumpkin gravava esse bloco sem o `blockState` e lia sempre ar, então
o movimento terminava em ar depois de o chunk descarregar ou o servidor reiniciar: farms com pistão
perdiam pistões. Agora grava e lê o `blockState`, como o `PistonMovingBlockEntity` do jogo oficial; o
que já foi salvo sem ele continua virando ar. O servidor também não manda mais os dados do bloco em
movimento para o cliente (o jogo oficial não manda): chegavam sem o bloco e o cliente desenhava ar no
lugar da animação, a cabeça (ou o pistão inteiro, ao recolher) sumia por 2 ticks (#217). Teste de
unidade em `block/entities/piston.rs` (grava e lê de volta; sem `blockState` continua ar; nada vai
para o cliente). Teste com bots `tests/bots/pistao-reinicio.sh`: com `/tick freeze`, um pistão
recolhe e outro empurra uma pedra, o servidor salva e reinicia; sem o 0100, o pistão, a pedra e a
cabeça viram ar.

0097 a 0099 (issue #220, ainda não estão no painel) o wind charge mais perto do jogo oficial.
0097 o wind charge não acende TNT. No jogo oficial (`BlockBehaviour.onExplosionHit`) a explosão que
só aciona blocos nunca chama o `wasExploded`; aqui o TNT acendia e o bloco continuava no lugar, o
que duplicava TNT. Vale também para o vento do Breeze.
0098 perto de Terreno, no spawn e na arena o wind charge estoura (som e partícula) e empurra quem
jogou. O claims e o regions cancelam o `EntityExplodeEvent` por causa de creeper e TNT, e o evento
não diz o que explodiu, então a bola sumia sem fazer nada. Agora, com o evento cancelado, o Pumpkin
ainda empurra quem jogou, e só ele: blocos, mobs e outros jogadores não são tocados, para ninguém
tirar animal do cercado dos outros. Fora dessas áreas ela empurra todos, como no jogo oficial. O
vento do Breeze continua barrado, e os plugins não mudam.
0099 a bola sai com o movimento de quem joga somado (`Projectile.shootFromRotation`, como o tridente
já fazia).
Ficam para a 26.4.1: porta, alçapão, portão, botão, alavanca e sino acionados pelo wind charge, e o
empurrão somado ao movimento no cliente. Teste com bots `tests/bots/wind-charge.sh` (o `mcbot` mostra
`BURST` quando vê uma explosão e `PUSHED` quando é empurrado).

0096 (issue #200, ainda não está no painel, desligado por padrão) pistão e TNT quebram bedrock, a
moldura do portal do End, o portal e o end gateway, como no jogo oficial. No jogo oficial o evento
do pistão entra numa fila (`ServerLevel.blockEvent`) que roda depois dos ticks agendados e antes das
entidades (`runBlockEvents`), até esvaziar, sem repetidos, e só chega ao bloco se ele ainda é do
mesmo tipo (`doBlockEvent`); ao recolher, o pistão apaga o bloco na frente de onde ele aponta agora
(`PistonBaseBlock.triggerEvent`). Com um pistão trocado por outro no meio, o bloco apagado pode ser a
bedrock. O Pumpkin rodava todos os eventos de bloco no começo do tick seguinte, antes dos pacotes dos
jogadores, e nenhuma montagem de quebrar bedrock funcionava. Com
`vanilla_piston_block_events = true` em `[world]` do `pumpkin.toml` (lido só ao ligar), os eventos
do pistão e do pistão grudento seguem a ordem do jogo oficial, e o `try_move` usa a condição inteira
do `checkIfExtend`; os outros blocos não mudam. O evento de um chunk que não está carregado espera
um tick em que ele esteja (`blockEventsToReschedule`), sem carregar o chunk, e limpar a área de um
gametest limpa também os eventos de pistão (`clearBlockEvents`). Ao ligar, o servidor escreve no log
`vanilla_piston_block_events is on`; se a linha não aparecer, confira se o binário tem este patch e
se a chave está escrita certo e dentro de `[world]` (o Pumpkin ignora chave desconhecida sem avisar). Com `false` (o padrão no código e no `server/pumpkin.toml`),
nada muda. Antes de ligar: proteger com região de admin o portal da fortaleza, a ilha principal do
End e o spawn. Testes de unidade em `world/mod.rs`:
- a montagem manual da Wiki, chamando as funções do mundo na ordem do tick: com a chave, bedrock,
  moldura, end gateway e os portais do End e do Nether somem; sem a chave, a bedrock fica; um
  pistão grudento no lugar do pistão não recebe o evento;
- as três condições do `try_move`, com e sem a chave;
- o pistão em movimento guarda o tick em que andou;
- os outros blocos continuam na fila do Pumpkin;
- evento repetido entra uma vez só;
- o gametest limpa a fila;
- chunk descarregado guarda o evento.

No lab, com o cliente 26.3, a montagem manual da Wiki (alavanca + TNT) em volta de um end gateway
o quebra com a chave ligada e o deixa com ela desligada.

Testes em `world/piston_block_events.rs`: a fila não guarda repetidos e entrega em ordem, um evento
que chega no meio roda no mesmo tick, o limite deixa o resto em ordem e o aviso sai no máximo uma vez
por minuto. Sem o patch (a chave ignorada, o `try_move` antigo, sem guardar o tick, chunk descartado),
o teste correspondente falha. Teste com bots `tests/bots/pistao-comum.sh`: com a chave ligada e
desligada, o pistão empurra e recolhe e o grudento puxa a pedra, como sem o patch, e o log mostra a
linha da chave só quando ela está ligada. Teste com bots `tests/bots/bedrock-pistao.sh`: a montagem
manual da Wiki com o bot no lugar do autoclicker (ele tenta pôr um pistão virado para baixo a cada
20 ms enquanto a TNT explode). A explosão quebra os blocos em ordem sorteada, e só há evento quando a
alavanca some antes do pistão, então cada rodada tenta de novo: com a chave, a bedrock, a moldura do
portal do End e o end gateway somem, cada um em até 15 tentativas; sem ela, a bedrock fica nas 8. No
binário sem o patch, os três ficam em todas. `/perfil` com 20 pistões num relógio de
observadores: tick de 7,9 ms sem o patch, 7,8 ms com a chave desligada e 7,5 ms com ela ligada (a
diferença entre as rodadas é ruído); a fase nova "eventos de pistão" leva 0,03 ms por tick (máx 0,3). No máximo 65.536 eventos de
pistão por tick; o resto fica para o tick seguinte, com um aviso no log (no máximo um por minuto em
cada mundo, com quantos esperam e onde está o primeiro). 

0095 (issue #197, ainda não está no painel) a garrafa agourenta que sai de loot vem com o nível
sorteado, como no jogo oficial (`SetOminousBottleAmplifierFunction`): capitão saqueador I a V, cofre
da trial chamber I ou II, cofre agourento III a V. O leitor de loot não conhecia a função
`set_ominous_bottle_amplifier` e a descartava, então toda garrafa vinha no nível I, o Mau Agouro
nunca passava de I e a onda extra da raid não acontecia. As três tabelas que usam a função foram
geradas de novo com o `pumpkin-codegen`; o resto do `loot_table.rs` saiu igual. A garrafa nível I
continua sem o componente gravado, porque é o padrão do item, e empilha com as antigas. Testes com
bots: `tests/bots/garrafa-agourenta.sh` (os níveis de cada fonte e o Mau Agouro de quem bebe) e
`tests/bots/garrafa-raid.sh` (no Difícil, a garrafa nível II dá 8 ondas em vez de 7); sem o 0095, os
dois falham. Teste de unidade em `world/loot/tests.rs`.

0094 (issue #199, ainda não está no painel) quem morre com o Wither no crédito da morte deixa uma
wither rose, como no jogo oficial (`LivingEntity.createWitherRose`, chamado no fim do `die`, depois
do loot). O crédito é o mesmo das estatísticas (`getKillCredit`: quem deu o último dano nos últimos
100 ticks), então a morte pelo efeito de wither que o Wither deu também conta. A rosa nasce no bloco
onde a entidade morreu se ele é ar, se o bloco de baixo sustenta a rosa (a tag `supports_wither_rose`,
a mesma do `WitherRoseBlock`) e se `mob_griefing` está ligado; senão cai como item no lugar da morte.
No Pumpkin nada disso acontecia, e a farm de wither rose não dava rosa nenhuma. Teste com bots
`tests/bots/wither-rose.sh`: rosa na grama, item na pedra e com `mob_griefing` desligado, rosa pela
morte do efeito depois do Wither, nada sem o Wither; sem o 0094, os quatro casos com rosa falham.

0093 (issue #181, ainda não está no painel) clicar numa receita do livro sem ter todos os
ingredientes mostra a receita fantasma, como no jogo oficial: a grade fica vazia e aparecem todos os
ingredientes, os que faltam em vermelho. O Pumpkin punha na grade só os ingredientes que o jogador
tinha e nunca mandava a receita fantasma: o `CPlaceGhostRecipe` ainda escrevia a receita como texto,
o formato de antes da 1.21.2. Segue o `ServerPlaceRecipe.tryPlaceRecipe` do jogo oficial: a receita
só vai para a grade quando dá para fazer pelo menos uma vez (contando o que já estava na grade);
senão o servidor manda o `ClientboundPlaceGhostRecipePacket` com o mesmo `RecipeDisplay` que o livro
de receitas recebeu (`CPlaceGhostRecipeDisplay`). Clicar de novo, ou com shift, também não passa do
que o jogador consegue fazer. Teste com bots `tests/bots/receita-fantasma.sh` (o `mcbot` ganhou o
passo `recipe` e a linha `GHOST`): com só o graveto, a tocha não põe nada na grade e chega a receita
fantasma; com graveto e carvão, os dois vão para a grade; sem o 0093, o graveto vai sozinho para a
grade e nada mais chega.

0092 (issue #166, ainda não está no painel) a flecha do jogador no mapa aponta para onde ele olha,
como no jogo oficial. A direção do ícone vai de 0 a 15, em passos de 22,5 graus (0 = sul). O jogo
oficial (`MapItemSavedData.calculateRotation`) afasta o yaw de zero em 8 graus antes de converter
(soma 8 se o yaw é positivo ou zero, subtrai 8 se é negativo), só para arredondar, e guarda os 4
bits de baixo; o Pumpkin somava 8 passos depois de converter, o que dava meia volta: olhando para o
norte, a flecha apontava para o sul. Teste com bots
`tests/bots/mapa-flecha.sh` (o `mcbot` passou a mostrar a direção dos ícones em `rots=[...]`): sul,
oeste, norte, leste e nordeste dão 0, 4, 8, 12 e 10; sem o 0092, todos saem com meia volta.

0091 (issue #156) a corda prende no bote e na jangada, com ou sem baú, e quem segura puxa quem
estiver dentro. No Pumpkin só os mobs aceitavam a corda, e o clique com ela no bote só fazia o
jogador entrar. Agora o bote roda antes o mesmo código dos mobs (`Entity.interact` do jogo oficial,
que o `AbstractBoat.interact` chama primeiro): prende, solta, passa para a cerca, corta com a
tesoura.

O bote também não se movia no servidor: sem jogador remando, ele ficava parado no lugar. O 0091 traz
a parte de movimento do `AbstractBoat.tick` (`getStatus` e `floatBoat`: gravidade, atrito do chão,
flutuar) e o `Leashable.tickLeash`, que puxa e que solta a corda depois de 12 blocos. Só roda no bote
com corda, ou no que ainda desliza ou cai depois de perdê-la; os outros continuam parados e não
gastam tick. O bote solto em água corrente continua se movendo enquanto a correnteza o empurrar, como
todo bote do jogo oficial, e nesse caso gasta tick até parar ou até o reinício. Com um jogador
remando, quem move o bote é o jogo dele, e a corda não puxa (`isLocalInstanceAuthoritative`). As
contas da corda e do bote foram conferidas com o `.jar` oficial do 26.3.

O que já era diferente do jogo oficial antes do 0091 e fica para outro patch: o bote sem corda não
cai nem é levado pela água; a coluna de bolhas não balança o bote nem o afunda ou lança depois de 60
ticks (`tickBubbleColumn`); e o empurrão e a colisão do bote com mobs e outros botes estão
incompletos (`AbstractBoat.push` e `canCollideWith`).

O bote com corda atravessa o portal do Nether, e quem está dentro vai junto; a corda solta na troca
de mundo e cai como item. É o esperado. O bote sem corda continua sem atravessar.

A corda é salva com o bote (`leash`, como no jogo oficial) e cai quando ele é quebrado
(`AbstractBoat.remove`). Um binário sem o 0091 não conhece a corda do bote: se o deploy for desfeito,
o bote fica, mas a corda se perde quando o mundo é salvo. Teste com bots `tests/bots/corda-bote.sh`:
bote com aldeão puxado em terra, jangada na água, distância máxima, bote quebrado, embarque de mão
vazia, portal, cerca e reinício; sem o 0091, ele falha. Teste de unidade em `boat.rs`
(`a_leash_pulls_the_boat_and_is_saved_and_dropped`).

0090 (issue #120) a skin trocada aparece na hora para todos, também para o próprio jogador; as
poções e a fome continuam certas na tela ao mudar de mundo, e o portal não enche mais a vida. O jogo
guarda a primeira skin que recebe de cada jogador e ignora as seguintes até ele sair da lista
(`putIfAbsent` em `ClientPacketListener.handlePlayerInfoUpdate`). Desde o 0076, que deixou o TAB
igual em todos os mundos, mudar de mundo não tira mais ninguém da lista, e era isso que fazia a skin
nova do plugin `skins` chegar: quem usava `/skin` continuava com a velha para todos que já estavam
online. Agora o `set_skin` dos plugins tira o jogador da lista e põe de novo com a skin nova e o
nome que ele tinha no TAB, em todos os mundos. O pacote de renascimento, usado nos portais e na
troca de skin, também faz o jogo começar sem os efeitos de poção: o ícone sumia da tela por até 30
segundos (é de quanto em quanto tempo o servidor repete cada efeito) e o efeito continuava valendo.
Como no jogo oficial (`PlayerList.sendActivePlayerEffects`, chamado por `ServerPlayer.teleport`),
eles são mandados de novo. E o `send_world_info` punha a vida em 20 a cada mudança de mundo:
atravessar um portal ou usar `/skin` curava a pessoa. Agora a vida fica como estava; quem morre
continua renascendo com ela cheia.

Detalhe da barra de fome: o jogo também recomeça com ela cheia na tela, e o servidor só mandava o
valor certo quando a vida ou a fome mudava. Quem passava por um portal com fome 6 podia ver a barra
cheia sem estar. Não adianta chamar `send_health()` no `send_world_info`: ele não manda nada
enquanto a pessoa está carregando (`has_client_loaded`). Por isso o 0090 põe `last_sent_health` em
-1, e o `tick_health` manda vida e fome assim que ela termina de carregar. O jogo oficial faz igual
(`ServerPlayer.teleport` põe -1 em `lastSentHealth` e `lastSentFood`).

Testes com bots do 0090: `tests/bots/skin-nova.sh`, `tests/bots/skin-integridade.sh`,
`tests/bots/pocao-outro-mundo.sh` e `tests/bots/fome-outro-mundo.sh`; sem ele, os quatro falham.

0089 o jogador para de usar um item quando troca de item na mão, como no jogo oficial. Quem
segurava o botão direito comendo e passava para outro slot continuava comendo, e no fim da
mordida o servidor gastava o item da mão (picareta, machado, barras de ferro...) no lugar da
comida, que ficava inteira. Agora, a cada tick, se a mão não tem mais o mesmo item que está em
uso, o uso para (`LivingEntity.updatingUsingItem` do jogo oficial; só para jogadores). Teste com
bots `tests/bots/comer-troca.sh`: comer pão e trocar para a picareta no meio deixa a picareta e o
pão, e comer até o fim gasta só um pão; sem o 0089, a picareta some.

0088 mob em cima de fogueira acesa leva dano, como no jogo oficial. A fogueira tinha uma forma de
"dentro" própria, de 7/16 de bloco, e o mob em pé nela fica com os pés exatamente no topo dessa
forma: nunca tocava e não levava dano (uma vaca ficou de vida cheia e os pillagers da farm de raid
da issue #165 ficaram 7 minutos vivos na câmara). Sem a forma própria vale a do bloco inteiro, a
padrão: quem ocupa o bloco da fogueira leva 1 de dano (2 na de alma) a cada meio segundo; quem está
ao lado não. Teste com bots `tests/bots/fogueira.sh`: vaca em fogueira acesa leva dano e morre,
em fogueira apagada fica inteira; sem o 0088, os dois da acesa falham.

0087 (issue #165; o 0086 está reservado para o PR #164) a farm de raid funciona. O 0081 ainda
deixava a onda sem lugar numa farm feita para o jogo oficial: a barra enchia, esvaziava e ficava
lá, sem nenhum mob. Quatro diferenças no `Raid`, todas como no jogo oficial: os pés ficam um bloco
acima do topo da coluna (o heightmap dá o bloco do topo, e o 0081 punha os pés dentro dele, então
só valia chão com grama baixa, neve ou tapete em cima, nunca pedra lisa); X e Z da coluna sorteada
são arredondados para baixo (`floor`; o `as i32` arredondava para o zero e, no fim da contagem,
perdia o passo aleatório de 0 a 2 blocos: com a contagem em 0 o oficial alcança 180 colunas e o
Pumpkin alcançava 56); com mais de 7 s de contagem, coluna dentro da vila (`is_village`) é
recusada; e, na 6ª busca sem lugar no mesmo tick, a raid acaba e a barra some (o 0081 esperava o
tick seguinte até o limite de 40 min). O centro da raid passa a ser a média dos pontos de
interesse ocupados da vila (camas, bancadas, sinos) a até 64 blocos de onde o omen virou raid; a
posição do jogador só vale sem nenhum (antes era sempre a do jogador, e o bloco da farm ficava
fora do lugar). Testes de unidade em `raid.rs` (arredondamento, média, contagem das buscas) e
teste com bots `tests/bots/raid-farm.sh`: plataforma de pedra lisa cercada de água, um único bloco
numa coluna que só o `floor` alcança, nenhum lugar válido (a barra some) e jogador longe da
bancada (o centro é o da vila); sem o 0087, os quatro falham.

0085 (issue #95) DAB (dynamic activation of brain, a ideia do Pufferfish), desligado por padrão
(`[world.dab]` no `pumpkin.toml`, `enabled = false`). Ligado, o mob longe de todos os jogadores
escolhe objetivos (os dois `GoalSelector`) e roda o cérebro (`tick_brain`: sensores e
comportamentos) só a cada `distância² / 2^activation_dist_mod` ticks, no máximo `max_tick_freq`;
mais perto que `start_distance` blocos, nada muda. Com os padrões (12, 20, 8): a 32 blocos pensa a
cada 4 ticks, a 64 a cada 16, a partir de 72 uma vez por segundo. O resto do tick continua a cada
tick: andar, cair, empurrar, o caminho já escolhido, controles de movimento e olhar, dano, fogo,
idade. Pensam sempre: mob com alvo (o `target` dos goals ou o `ATTACK_TARGET` do cérebro), em
pânico (`IS_PANICKING`), ferido há pouco (`HURT_BY`, `last_hurt_by_mob`, `hurt_cooldown`),
pegando fogo, na corda, montado ou com passageiro, de raid, domesticado, o dragão, o Wither, o
Warden e os tipos de `blacklisted_entities` (`"minecraft:villager"` ou `"villager"`). O mob
guarda o tick em que pensou pela última vez e pensa de novo quando passaram `freq` ticks, então
o intervalo nunca passa de `max_tick_freq`, mesmo com a distância mudando a cada tick; na vez
dele escolhe e roda objetivos (sem a alternância de ticks pares e ímpares do jogo, que podia cair
sempre no tick ímpar e nunca escolher um alvo). O primeiro intervalo de cada mob varia com o id,
para os mobs de uma farm não pensarem todos no mesmo tick.
Desligado, cada mob só confere, a cada tick, que o DAB está desligado. Medição no Mac (release,
`tests/bots/dab.sh` com `MEDIR=1`: um bot parado e 300 mobs, aldeões, esqueletos, creepers e
vacas, a 20-120 blocos, `/perfil` de 30 s; duas rodadas, a segunda com os dois servidores ao
mesmo tempo): entidades de 1,39 para 0,90 e de 1,56 para 1,13 ms/tick (28 a 35% a menos); por mob,
aldeão de 7,8 para 3,6 e de 9,0 para 5,1 µs, esqueleto de 3,9 para 2,5 e de 4,7 para 3,2, creeper
de 3,2 para 2,2 e de 3,8 para 2,8, vaca de 2,8 para 2,3 e de 3,5 para 2,8. Com o agendador
pelo último tick de IA, por cima da série até o 0084 e de novo em par: entidades de 5,36 para
3,88 ms/tick (28% a menos), aldeão de 32,2 para 17,2 µs, esqueleto de 17,9 para 12,8, creeper de
15,4 para 11,9, vaca de 12,8 para 11,1 (a máquina estava mais lenta nessa rodada). O resto do custo do
mob (movimento, física, colisão) continua; no servidor, onde o aldeão custa 45 µs, o ganho
absoluto deve ser maior. Teste com bots `tests/bots/dab.sh` (ligado e com `DAB=0`): o zumbi
perto ataca o jogador, o aldeão perto abre a troca, a vaca longe cai (física a cada tick), a vaca
a 110 blocos no fundo de uma coluna de água fica no fundo com DAB (o objetivo de nadar roda uma
vez por segundo) e boia sem ele, e o zumbi a 90 blocos acha o aldeão e o ataca. Testes de
unidade em `entity/mob/dab.rs`: frequência por distância e o intervalo que não passa do teto
com a frequência mudando a cada tick.

0084 (issue #95) os mobs procuram só os vizinhos de que precisam. Três buscas por tick de cada
mob copiavam todas as entidades da caixa em volta e descartavam quase todas; numa farm de
aldeões essa caixa tem dezenas de aldeões. Pegar itens do chão e o sensor de itens dos aldeões
pedem ao índice só itens; a colisão do movimento pede só os tipos que podem ser sólidos
(`may_be_collidable`: barcos e jangadas, carrinhos, shulker, happy ghast e almofada; jogador
nunca é); e o sensor de vizinhos dos aldeões calcula cada distância uma vez antes de ordenar,
em vez de ler as duas posições a cada comparação (mesma ordem). Um tipo novo que sobrescreva
`is_collidable` precisa entrar em `may_be_collidable`. Medição numa cópia da farm de ferro e da
base do servidor (184 aldeões, `HORA=14000`), as duas versões ligadas ao mesmo tempo para a carga
da máquina ser a mesma: o tick de um aldeão foi de 21,8 para 18,1 µs e, trocando as portas, de
15,0 para 12,5 µs (17% a menos; os aldeões juntos, de 3,9 para 3,2 ms por tick). Busca de
caminho ficou de fora: é só 5% do tick do aldeão nessa farm. Teste de unidade de
`may_be_collidable` e `tests/bots/aldeao-vizinhos.sh` (o aldeão pega o pão da célula e vai até a
cenoura que vê, e o que cai em cima de shulker, barco e carrinho fica em cima, e em cima de
aldeão atravessa), que passa igual antes e depois. O número 0083 não foi usado.

0082 (issue #95) as entidades voltam a rodar em ilhas paralelas. Em 23/12, com 6 jogadores e
1.407 entidades, o `/perfil` mostrou 0% dos ticks de entidade em paralelo e 47 ms por tick só de
entidades. Duas causas, as duas corrigidas aqui:

O papagaio era sempre "alcance global" (`ParrotEntity::has_global_tick_reach`, do PR #4486 do
Pumpkin): bastava um papagaio no mundo, selvagem que fosse, para o planejamento desistir e rodar
todas as entidades uma de cada vez (`% serie: entidade global` era 48 em 28 h). O que ele faz longe
de si: imitar o som de um mob num raio de 20 blocos e pousar no ombro do dono encostado nele, os
dois dentro do raio conservador (margem 16 + alcance de seguir). O único alcance longo de verdade é
o teleporte até o dono a mais de 12 blocos (`FollowOwnerGoal`), então agora só conta como global o
papagaio domesticado, sem ordem de sentar, com o dono no mesmo mundo a mais de 16 blocos.

Nos outros ticks o plano estourava o orçamento de trabalho. Um mob sem tick auditado (aldeão,
zumbi, esqueleto) alcança uma caixa de uns 100 blocos; numa fazenda densa todas se sobrepõem e cada
célula de 16 blocos guarda centenas delas. `Grid::union_overlapping` percorria todos os membros de
cada célula coberta só em parte, quadrático no tamanho da fazenda: 600 mobs em duas fazendas
gastavam 8,6 milhões de passos contra um orçamento de 262.144. Agora a célula cujos membros já estão
num conjunto só custa um passo (e para no primeiro que encosta, se o mob ainda não está nele), e o
orçamento (`MAX_PLANNING_WORK`) é 8 vezes maior. Três testes do Pumpkin que conferem o estouro do
orçamento usam caixas maiores. Teste de unidade `dense_clusters_of_conservative_reaches_fit_the_budget`
(falha com qualquer uma das duas mudanças sozinha).

O `/perfil` mostra o tempo do plano (`entidades: plano de ilhas`, já incluído em `entidades`), em
que passo ele desistiu (`plano falhou em resolve`, `prune_block_writes`, `partition`), a ilha
dominante e a fatia da maior ilha. Testes com bots: `tests/bots/papagaio-paralelo.sh` (com papagaios
selvagens, `% serie: entidade global` vai de 100 para 0 e o domesticado continua pousando no ombro)
e `tests/bots/ilhas-paralelo.sh` (`N=350`: quatro fazendas, cerca de 1.450 entidades; sem o 0082 o
plano desiste em `resolve` ou `prune_block_writes` em todo tick; com o 0082, 100% dos ticks em
paralelo, 26 ilhas, a maior com 25%). Num Mac de 10 núcleos dividido com outros testes, as entidades
levaram 16,8 ms sem o 0082 e 10,7 ms com ele (3,1 ms de plano) com a máquina pouco carregada, e 25,4
contra 17,2 ms (4,7 ms de plano) com carga média de 4 a 34. O servidor tem 4 vCPUs e um processador
mais lento: conferir `entidades: plano de ilhas` no `/perfil` depois da atualização.

0081 (issue #157) a onda da raid nasce no chão. O `find_random_spawn_pos` do `Raid` usava a
altura do centro da vila em toda coluna sorteada e aceitava a primeira: os mobs nasciam onde
caísse, na água, no ar ou dentro da pedra, e as farms de raid sobre a água não funcionavam. Agora,
como no jogo oficial, a coluna sorteada dá a altura da superfície (heightmap `WorldSurface`), só
vale chão onde um saqueador poderia nascer (`is_spawn_position_ok`, `OnGround`: bloco sólido
embaixo, espaço livre e sem líquido) ou uma camada de neve, e só em chunk carregada; uma coluna
ruim é pulada. Sem nenhum lugar válido, a onda espera e tenta de novo no tick seguinte (antes
nascia no centro da vila). Teste com bots `tests/bots/raid-chao.sh`: a vila fica numa sala em
y 0 dentro da pedra; sem o 0081 a onda nasce em y 2, dentro da pedra.

0080 (issue #153) o carrinho é sólido para as outras entidades, como o barco e como no jogo
oficial. O Pumpkin não declarava `is_collidable` no `AbstractMinecart`, e o padrão é `false`: a
colisão de movimento (`get_entity_collisions`) ignorava o carrinho, e um carrinho que caía sobre
outro (trilho quebrado embaixo, ou fora do trilho) ficava dentro dele. Teste com bots
`tests/bots/carrinho-empilha.sh` (sem o 0080, os dois ficam na mesma altura); os carrinhos
continuam se empurrando no trilho e fora dele (`tests/bots/carrinho-colisao.sh`).

0079 (issue #146) a cama que explode no Nether e no End some também para o cliente. O Pumpkin
apagava as duas metades sem avisar ninguém (só `SKIP_DROPS`, sem `NOTIFY_ALL`): o pé ainda chegava
ao cliente, porque apagar a cabeça quebra o pé por `on_state_replaced` com `NOTIFY_ALL`, mas a cabeça
ficava como bloco fantasma, que não quebra, troca de lugar com o bloco que o jogador coloca e
expulsa por voar quem pisa nela. Agora as duas metades saem com `NOTIFY_ALL`, como o
`removeBlock` do jogo oficial. Teste com bots `tests/bots/cama-explode.sh`: o bot clica numa
cama no Nether e confere que recebeu o ar nas duas posições (o `mcbot` agora imprime também os
blocos do pacote de vários blocos de uma seção, que é como o Pumpkin manda mudanças do mesmo
tick); sem o 0079, a cabeça não chega.

0078 (issue #95) os arquivos de POI (portais, camas e postos de trabalho dos aldeões) são gravados
por uma thread própria, `poi-escrita`, e não mais pelo tick. O 0012 gravava esses arquivos no tick
a cada salvamento automático; quando o disco do host para (o backup da hospedagem, de 4 em 4
horas), o tick parava junto: 9,5 s em 21/12 às 20:01 e 5,6 s em 22/12 às 00:01, os dois no
segundo do salvamento automático. Agora o tick só monta os arquivos em memória e os entrega à
thread, que grava um de cada vez, na ordem, por arquivo temporário e troca de nome (um servidor
morto no meio deixa o arquivo antigo inteiro). Uma gravação que falha é mandada de novo no
salvamento seguinte. Desligar e `/save-all` esperam a thread terminar. O log avisa quando um
arquivo leva 1 s ou mais: `[poi] writing ... took N ms`. O 0077 está reservado para o PR #122.
Testes de unidade em `poi/mod.rs` (a gravação em segundo plano chega ao disco; a que falha é
refeita) e `tests/bots/poi-salvamento.sh`: o portal aceso continua conhecido depois de um
`kill -9`; e, com o arquivo da região e o temporário trocados por FIFOs sem leitor (um disco que
não responde), o tempo do jogo continua andando no salvamento automático enquanto a gravação fica
presa (o teste lê os FIFOs no fim para provar que ela estava presa); sem o 0078, o tick para.

0076 (issue #116) o TAB mostra todos os jogadores do servidor, em qualquer mundo, como no jogo
oficial. Ao trocar de mundo (portal, `/tp` para outra dimensão, renascer em outra dimensão), o
Pumpkin tirava o jogador do TAB de quem ficou no mundo de origem, e quem entrava no servidor só
recebia no TAB os jogadores do mesmo mundo. Agora o jogador só sai do TAB ao sair do servidor, para
os jogadores de todos os mundos; quem entra recebe e é recebido por todos; e as mudanças no TAB
(modo de jogo, ping, nome, ordem, visível ou não) chegam a todos os mundos. Teste:
`tests/bots/tab-dimensoes.sh`.

0074 (issue #95) a vigia registra na partida a memória, a troca e os sistemas de arquivos da
máquina: `[vigia] maquina:` (MemTotal, MemAvailable, SwapTotal, SwapFree, limite de memória
travada) e `[vigia] discos:` (o sistema de arquivos da pasta do servidor e cada `tmpfs` com o
tamanho). Em 20/12 às 20:00 medimos a causa das travadas de hora cheia: o backup dos servidores
físicos da hospedagem, a cada 4 horas, deixa a gravação em disco entre 5 e 15 s por operação
durante uns 2 minutos e meio (o normal é 0,18 s); nesse intervalo o Basics ficou 42 s dentro de
uma gravação de arquivo, segurando a trava que todos os plugins dividem. Com o 0058, o 0070 e o
0073 o tick não congelou e ninguém foi expulso, mas claims e regions tiveram eventos cancelados.
Para os dados dos plugins poderem ficar em memória é preciso saber se o container tem `tmpfs` e
de que tamanho, o que não dá para ver de fora: estas duas linhas dizem. Teste de unidade em
`vigia.rs`.

0070 a 0073 (issue #95, depois do primeiro dia com o 0058 no painel, 20/12: 3 travadas contra 21
na véspera, mas 9 jogadores expulsos ao entrar). 0070 o `PlayerLoginEvent` fica fora do prazo de
200 ms do 0058: ele é disparado da tarefa da conexão, não do tick, então o prazo não protegia
nada ali; com o Basics segurando a trava dos plugins por até 26 s, o Login passava do prazo, o
evento era cancelado (`login` está em `cancel_on_deadline`) e cancelar o login expulsa quem está
entrando. Agora o login espera os plugins, como antes do prazo existir. 0071 o aviso de prazo
estourado diz qual chamada do plugin segura a trava (`basics em PlayerJoinEvent`,
`basics em comando /home`, `basics em tarefa agendada`; do comando só o nome, nunca os
argumentos): só o nome do plugin não dizia o que ele fazia por 26 s. 0072 a vigia (0055) diz o
que faltou à máquina: na linha da travada entram a pressão (PSI do Linux) de CPU, disco e
memória dos últimos 10 s e o contador do limite de CPU do container; quando a thread parada não
responde ao sinal (em 20/12 a thread dos pacotes ficou 16 e 18 s assim, sem pilha), entram o
estado dela no kernel (`D` = esperando disco ou memória), quantas páginas ela teve de buscar no
disco, a espera de disco acumulada, a syscall e a função do kernel onde dorme, e as outras
threads são registradas do mesmo jeito. A linha também diz quanto da memória do servidor a
máquina mandou para a troca (`VmSwap`). Uma thread só deixa de rodar o tratador de sinal enquanto
o kernel a segura, então isso separa "a máquina da hospedagem engasgou" de "o servidor travou
sozinho". 0073 o log (console e `latest.log`) é escrito por uma thread própria, `log`: antes cada
linha era gravada, com flush, pela thread que logava, e as três travadas longas de 20/12 começam
no segundo em que a thread dos pacotes gravou um aviso. Não é prova (o aviso é a primeira linha
de cada engasgo, e congelar o disco do log por 15 s em laboratório não segurou quem escrevia),
mas o tick não tem por que tocar no disco para logar; se a travada continuar, não é o log. A fila
guarda 16384 linhas, descarta e conta o que passar disso, e é esvaziada na saída (até 3 s).
Em laboratório (binário Linux no podman, disco congelado com `dmsetup suspend`): disco parado
15 s sob log, dados dos plugins e mundo não trava o tick; com a memória do servidor empurrada
para a troca, o tick trava na fase "pacotes" e um plugin segura a trava por segundos, que é a
assinatura vista no painel. Testes de unidade em `prazo.rs`, `vigia.rs` e `logging.rs`;
`tests/bots/vigia.sh`.

0069 shulker box não entra em outra shulker box pela tela (issue #128). A tela da shulker usava a
tela genérica de baú, cujos slots aceitam qualquer item; só o funil e o dropper consultavam o
`is_valid_slot_for` da shulker. Agora ela tem a própria tela (`create_shulker_box`, tipo de janela
`minecraft:shulker_box` como no jogo oficial) com o `ShulkerBoxSlot`, que pergunta ao inventário
se o item pode entrar: clique normal, shift-click, tecla de número e arrastar recusam shulker. O
slot genérico continua aceitando tudo, porque no jogo oficial a tela de baú, barril e funil não
consulta o inventário. Shulker que já está dentro de outra fica lá. Testes de unidade em
`generic_container_screen_handler.rs`; bot `tests/bots/shulker-aninhada.sh` (falha no binário
antigo nos três caminhos da tela; o funil já recusava).

- 0068 trilho posto ao lado de outro não entorta os que já estavam ligados (issue #130): o trilho
  comum com 3 trilhos em volta recalculava a forma a cada update de vizinho, mesmo ligado nas duas
  pontas, e puxava o trilho seguinte junto; um trilho ao lado do meio de uma reta virava curva e
  uma linha dupla virava uma fila de curvas. Agora o T só troca de forma quando a energia de
  redstone chega, e não por causa de outro trilho, como no jogo oficial (tirar a energia não
  desfaz a troca). As formas do teste vêm de um servidor oficial 26.4 com os mesmos trilhos
  postos na mesma ordem. Teste: `tests/bots/trilhos-curva.sh` (o `mcbot` ganhou o passo `look`).

0067 (issue #95, no painel desde 20/12) o servidor usa o mimalloc no lugar do malloc do glibc.
No painel (container de 8 GB) o processo sobe de uns 3 GB para uns 7 GB em 2 dias; a suspeita é o
malloc do glibc segurando memória já liberada, espalhada pelas arenas das ~47 threads, sem
devolver ao sistema. O mimalloc devolve as páginas livres ao sistema e não cria uma arena por
thread. Mudança grande: todo o servidor passa a alocar por ele, então pode quebrar algo que os
testes não pegaram.

Para desligar sem recompilar, crie um arquivo vazio `malloc-system` na pasta do servidor (ao
lado do binário) e reinicie; apague e reinicie para voltar ao mimalloc. Pelo `tools/painel.py`
dá para criar e apagar o arquivo; a linha de inicialização do nosso painel (`./pumpkin`) não pode
ser editada pela conta, por isso o arquivo. A variável `MINEVATES_MALLOC=system` faz o mesmo onde
der para definir. No modo system com glibc, o servidor também limita as arenas a 2 (o mesmo que
`MALLOC_ARENA_MAX=2`, chamando `mallopt` ao ligar), que foi o que segurou menos memória no teste
abaixo. A escolha é feita uma vez, na primeira alocação do processo, e não muda mais (a memória é
sempre liberada por quem a deu); vale até o próximo reinício. A segunda linha do log ao ligar diz
qual está ativo: `Memory allocator: mimalloc` ou `Memory allocator: system (malloc-system or
MINEVATES_MALLOC=system)`. O crate `mimalloc` compila o C dele com o `cc`, e o `cargo zigbuild`
do build Linux aceita sem flag nova.

Medido em 20/12 com o binário Linux no podman do Mac (x86 emulado, mundo novo, 1 bot
teleportando para 8 lugares longe e voltando ao spawn, duas vezes, uns 6 min; script fora do
repo), RSS ao ligar e no fim: glibc 182 e 400 MB; mimalloc 185 e 514 MB; mimalloc com
`MIMALLOC_PURGE_DELAY=0` 184 e 414 MB; glibc com `MALLOC_ARENA_MAX=2` 105 e 343 MB. Em todos o
RSS ainda subia no fim. Num teste curto o mimalloc não segurou menos que o glibc; o que o painel
mostra (crescer por 2 dias) só se confirma lá. Se o mimalloc segurar mais memória no painel,
o arquivo `malloc-system` volta ao glibc já com as arenas limitadas. Teste de fumaça (`tests/bots/fumaca.sh`, os 12 plugins) passa
com os dois alocadores no Mac.

0077 (issue #4, ainda não está no painel) os mapas de exploração e de tesouro que saem em baús
(naufrágios, ruínas oceânicas e acampamentos abandonados) e os 16 itens `*_map` (incluindo os
vendidos por cartógrafos) agora funcionam. Os mapas geram
`map_id`, prévia de água e costa, marcador da estrutura e nome traduzido, e exibem o mapa ao
segurar na mão. Os pixels e o passo de varredura ficam por jogador (`MapData::color_version` e
`Player::synced_map_versions` com `PlayerMapState`, espelhando `MapItemSavedData.HoldingPlayer`),
então reconectar ou passar o mapa para outro jogador preserva a prévia de água e costa em vez de
mandar só os ícones. Em `MapData::update`, o raio de varredura (`128 / escala`) cai pela metade em
dimensões com teto (`has_ceiling`, como o Nether) e cada tick percorre só 1/16 das colunas
(`(x & 15) == (step & 15)`), como no `MapItem.update` do jogo oficial, mantendo a guarda de chunk
carregado e a correção das cores (`BRIGHTNESS_*`). O parser de loot descartava `exploration_map`,
`filtered` e `set_name`, e `Player::tick_maps` só sincronizava `filled_map`. Segue
`ExplorationMapFunction`, `FilteredFunction`, `SetNameFunction`, `MapItem.renderBiomePreviewMap`,
`MapItem.update`, `MapItemSavedData.createFresh`/`addDecoration` e `Items.java` (`MapItem::new`)
do jogo oficial 26.3.

`skip_existing_chunks`: agora é respeitado em `ExplorationMapFunction` e nas trocas de cartógrafo
(sempre `true`). Quando ativo, a busca ignora chunks já gerados via consulta síncrona somente ao
cabeçalho da região (`Level::is_chunk_generated_sync`: 4 bytes no Anvil e 8 bytes no Pump, sem
decodificar o chunk) e também ignora estruturas já marcadas por mapas anteriores, mantidas **em
memória durante a sessão** (`claimed_structures`; a persistência em disco em `data/map_*.dat` e
`data/minevates_claimed_structures.dat` foi separada para o PR seguinte (branch
`feat/persistencia-mapas`). Tanto a consulta ao cabeçalho da região quanto o lock de região
(`read()`) acontecem exclusivamente dentro da fila em segundo plano fora do tick (nunca na thread
do tick; `/locate` passa `skip_existing_chunks = false`). Nos baús de tesouro enterrado
(`shipwreck_map`, `underwater_ruin_big`, `underwater_ruin_small`), o próprio jogo original 26.3 usa
`skip_existing_chunks: false`; o `true` vale para mapas de acampamentos abandonados
(`abandoned_camp_*`) e cartógrafos.

Resolução assíncrona fora do tick: a busca da estrutura (`find_nearest_map_structure_with_deadline`)
e a prévia de bioma (`render_biome_preview_from_generator`) saíram da thread do tick e rodam numa
fila limitada em segundo plano (`1` worker por vez, limite de `64` tarefas pendentes, prazo de
`2 s` por mapa), tirando a espera do tick ao abrir baús, barris, funis, comparadores e ao trocar
com cartógrafo (issue `#95`). Mapas pendentes ficam marcados com `pending: true` até terminar (não
são enviados pelo `Player::tick_maps` nem clonados na mesa de cartografia
enquanto pendentes). Se o prazo estourar, a busca/prévia aborta e o mapa é finalizado sem travar o
servidor. `tests/bots/mapas-exploracao.sh` agora ativa `/perfil lento 100`, mede o `/perfil`
durante a abertura dos baús de naufrágio e acampamento abandonado (para registrar a medição no PR
num ambiente Mac/Linux release) e confere também o mapa `abandoned_camp_map` (zoom 2,
`skip_existing_chunks: true`).

Limitação conhecida: neste patch (0077), os dados de mapa (`MapData`, pixels e marcadores) e a lista `claimed_structures` ficam apenas em memória — ao reiniciar o servidor, os mapas voltam em branco (sem a prévia nem o marcador da estrutura) e as estruturas já apontadas deixam de ser lembradas até a entrada do PR de persistência em disco (branch `feat/persistencia-mapas`). Mapas em molduras e o componente `MapDecorations` no item também ficam para depois.

Medição (`/perfil`, binário Linux release no container `minevates-dev`, mesmo mundo com 441 chunks
carregados, 1 bot parado em `0.5 120 0.5` segurando mapa de escala 0 com 16.384 pixels preenchidos,
janela de 21 s / 410 ticks): sem o corte de 1/16 por coluna, a fase `jogadores` custava 0,86 ms/tick
em média (máx 1,8 ms; `TOTAL do tick` 10,29 ms, MSPT 10,5 ms; `jogadores(1)` no pior tick:
807,4 µs); com o corte `(x & 15) == (step & 15)`, `jogadores` caiu abaixo do corte de 0,1 ms/tick
do `/perfil` (`TOTAL do tick` 7,51 ms, MSPT 7,6 ms; `jogadores(1)` no pior tick: 124,6 µs; controle
sem mapa: 7,85 ms / 37,8 µs no pior tick). Na primeira varredura, o `mcbot` confirmou exatamente
1.024 pixels/tick (`128×128 / 16`) ao longo de 16 ticks.

Testes: `tests/bots/mapas-exploracao.sh` (inclui reconexão validando pixels e ícones via `mcbot`,
sem reinício do servidor — o teste de reinício e disco fica na branch `feat/persistencia-mapas`) e testes de unidade em
`pumpkin-util` (2 ok), `pumpkin-world` (`structure_finder`: 3 ok; `file_manager`: 3 ok) e
`pumpkin-core` (`world::map`: 12 ok; `world::loot`: 33 ok). Em `structure_finder.rs`, o patch
também aplica o `locate_offset` do jogo oficial (`[9, 0, 9]` de
`structure_set/buried_treasures.json`) via `structure_locate_offset`, para que o X do mapa de
tesouro enterrado e o `/locate` caiam diretamente no baú em `(+9, +9)` do chunk em vez do canto
`(0, 0)`; o `mcbot` expõe as coordenadas dos ícones em `list=[...]` na linha `MAP`, usado por
`tests/bots/mapas-exploracao.sh`.

0086 (issue #4, separado do PR do 0077, ainda não está no painel) persistência em disco dos dados
de mapa e das estruturas já marcadas. Cada mapa finalizado é salvo em `<mundo>/data/map_<id>.dat`,
NBT gzip com os campos do jogo oficial (mais `minevates_decorations`, para preservar os marcadores
de exploração e tesouro). As estruturas já apontadas com `skip_existing_chunks: true` ficam em
`<mundo>/data/minevates_claimed_structures.dat`. Ao ligar, o `map_id` inicial avança além de
`max_saved_map_id`, o maior ID com arquivo.

Uma thread só (`mapa-disco`, como a `poi-escrita` do 0078) grava esses arquivos, então o autosave de
cada mundo e o `/save-all` nunca usam o mesmo `.dat.tmp` ao mesmo tempo e uma cópia velha não cai
por cima de uma nova. No autosave o tick só manda um aviso: a cópia, o gzip e a escrita são da
thread. O `/save-all` e o desligamento esperam ela terminar. Gravação que falha fica marcada e vai
de novo no próximo save. O mapa na mão do jogador que ainda não está em memória também é lido por
ela (aparece alguns ticks depois); só a mesa de cartografia e a criação de mapas, ações raras que
precisam da resposta na hora, ainda podem ler o arquivo no tick, uma vez por mapa.

O `/save-all` avisa quando algum mapa não foi gravado (o resto é salvo do mesmo jeito) e o
desligamento registra o erro no log.

Se o servidor for morto (`kill`): o mapa é gravado ao ser criado (mapa vazio usado, mapa ampliado
ou travado, mapa de baú ou de cartógrafo), sem esperar o autosave. O que se perde é o desenho
explorado desde o último autosave, que volta ao andar com o mapa na mão. A criação só põe a gravação
na fila da `mapa-disco` e não espera por ela, para o tick não parar com o disco: num `kill` entre as
duas coisas (em geral alguns milissegundos, mais se o disco da hospedagem engasgar) o arquivo ainda
não existe, e o item, se já tinha sido salvo, fica em branco.

O mapa de baú ou de cartógrafo é gravado já em `pending`, com o pedido de busca dentro
(`minevates_request`: destino, origem, raio, marcador). Se o servidor parar antes de a busca
terminar (`kill`, ou desligamento com a fila ainda cheia depois de 2 s), a busca é refeita, fora do
tick, na primeira vez que alguém segurar o mapa. Num `kill` antes de esse arquivo chegar ao disco, na
mesma janela acima, ela não é refeita. A estrutura marcada com `skip_existing_chunks` guarda o ID do
mapa que a recebeu, e vai para o disco antes do mapa pronto: a busca refeita pode ficar com a própria
estrutura, e nenhum outro mapa aponta para ela.

IDs: ao ligar, o `level.dat` é gravado com 1.000 IDs reservados à frente (`MAP_ID_RESERVE`), e o
`stop` grava o próximo ID exato. Depois de um `kill`, o ID de um mapa não vai para outro, nem se o
arquivo dele não chegou ao disco, nem no binário antigo, que não conhece os arquivos; os IDs só pulam
para a frente. Se passarem de 1.000 mapas novos sem reiniciar, a reserva seguinte só vai para o disco
no próximo save do `level.dat` (`/save-all` ou `stop`).

Volta segura: um binário antigo ignora `data/map_*.dat` e
`data/minevates_claimed_structures.dat`, e continua os IDs a partir do `level.dat`.

Testes: `tests/bots/mapas-exploracao.sh` (agora incluindo a gravação na criação, o reinício do
servidor e a busca interrompida), `tests/bots/mapas-kill.sh` (`kill -9` antes do autosave e os IDs
depois dele) e os 9 testes de persistência em `world::map`
(`map_data_disk_round_trip_preserves_pixels_and_decorations`,
`claimed_structures_persist_across_restart`, `pending_map_is_not_saved_until_resolved`,
`failed_map_write_is_retried`, `autosaves_and_save_all_at_the_same_time_keep_the_last_change`,
`new_map_reaches_disk_without_an_autosave_and_loads_off_the_tick`,
`pending_map_keeps_its_search_across_a_restart`,
`claim_blocks_other_maps_but_not_its_own_search_after_a_restart`,
`saving_a_map_puts_its_claim_on_disk_with_it`).
