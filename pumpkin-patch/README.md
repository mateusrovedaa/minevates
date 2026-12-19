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

0055 (issue #95, ainda não está no painel) `/perfil vigia <s>`: quando o tick de um mundo, os
pacotes de um jogador ou o tick de uma entidade ficam parados por `<s>` segundos, a thread recebe
um sinal e a pilha dela vai para o log como `pumpkin+0x...` (um registro por travamento, no
máximo 10 por hora; desligado por padrão e guardado em `logs/perfil/config.txt`). Serve para
achar onde o servidor trava por vários segundos (golem da farm, fase "pacotes"). O binário sai
com a tabela de símbolos (`CARGO_PROFILE_RELEASE_STRIP=none`, também no deploy automático; sem
isso o zig tira os nomes) e os endereços se traduzem com o próprio binário do painel:
`tools/vigia_simbolos.py`. Na farm real à noite o tick ficou igual com a vigia
ligada e desligada (6,1 a 7,2 ms nos dois). Testes: `tests/bots/vigia.sh` e
`tests/bots/troca-aldeao.sh` (o `mcbot` ganhou o passo `trade`).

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
