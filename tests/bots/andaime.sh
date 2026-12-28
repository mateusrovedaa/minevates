#!/bin/bash
# Andaime (patch 0064, issue #114): andaime usado em andaime estende a estrutura, como no jogo
# oficial: clicando na lateral vai para o topo da coluna, clicando no topo cresce na direcao em que
# o jogador olha. Antes ia para o lado do bloco clicado, como um bloco comum.
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 10; place 2 120 0 4; wait 1; place 2 121 0 1; wait 1; place 2 120 0 4; wait 12; quit"
c "gamemode survival Zed"
c "fill -4 119 -4 6 119 4 minecraft:stone"; c "fill -4 120 -4 6 126 4 minecraft:air"
c "tp Zed 0.5 120 0.5"   # o mcbot olha para o sul (yaw 0, +z)
c "setblock 2 120 0 minecraft:scaffolding[distance=0]"
c "give Zed minecraft:scaffolding 8"
sleep 15
confere "clicando na lateral, vai para o topo da coluna" bloco "2 121 0" minecraft:scaffolding
confere "nao fica ao lado do andaime clicado" bloco "1 120 0" minecraft:air
confere "clicando no topo, cresce para onde o jogador olha" bloco "2 121 1" minecraft:scaffolding
confere "clicando de novo na lateral, sobe a coluna" bloco "2 122 0" minecraft:scaffolding
fim
