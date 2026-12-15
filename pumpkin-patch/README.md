# Pumpkin do Minevates

O binário `pumpkin` do painel é o commit `5a392a8e4` do Pumpkin com estes
patches, em ordem (veja a seção "Binário do servidor" do
`plugins-patch/LEIA-ANTES-DE-ATUALIZAR.md`).

Para gerar de novo, num Mac com `zig` (brew) e `cargo-zigbuild`:

    git clone https://github.com/Pumpkin-MC/Pumpkin && cd Pumpkin
    git checkout -b minevates 5a392a8e4
    git am ../minevates/pumpkin-patch/*.patch
    rustup target add x86_64-unknown-linux-gnu
    cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.31 -p pumpkin

O binário sai em `target/x86_64-unknown-linux-gnu/release/pumpkin` (cerca de
25 minutos). O de 15/12/2026 com os patches 0001 a 0035 tem sha256
`2a122e96a40f59357fa7d17323e52f4f2044d875c7c1554c660e677197b235b5`: 0033 o beacon abre (o bloco
não achava o inventário e cancelava o clique; issue #44), 0034 o Wither nasce com o T montado em
qualquer direção, deitado ou de cabeça para baixo, como no jogo oficial (só valia em pé; #46),
0035 trilho fica em cima de funil, caldeirão e composteira (o jogo oficial só pede a borda do
topo; #45). Testes: `tests/bots/beacon-wither.sh` e `tests/bots/trilho-funil.sh`.
O de 13/12/2026 com os patches 0001 a 0032 tem sha256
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
