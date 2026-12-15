#!/bin/bash
# Trilho em cima de funil e caldeirao (patch 0035, issue #45): o vanilla so pede a borda do topo
# (canSupportRigidBlock), o Pumpkin pedia o topo inteiro.
source "$(dirname "$0")/lib.sh"
servidor
# clicar no funil abre a janela dele (no jogo, agachado poe o trilho): o Zed clica na lateral de
# uma pedra ao lado do espaco acima do funil e do caldeirao
bot Zed "wait 8; place 3 121 0 4; wait 1; place 0 121 3 2; wait 1; place -2 119 0; wait 20; quit"
c "tp Zed 0.5 120 0.5"; c "gamemode survival Zed"; sleep 2
c "fill -4 119 -4 4 119 4 minecraft:stone"; c "fill -4 120 -4 4 124 4 minecraft:air"
c "setblock 2 120 0 minecraft:hopper"; c "setblock 0 120 2 minecraft:cauldron"
c "setblock 3 121 0 minecraft:stone"; c "setblock 0 121 3 minecraft:stone"
c "give Zed minecraft:rail 3"
sleep 10
confere "trilho na pedra (controle)" tem "execute if block -2 120 0 minecraft:rail" "Test passed"
confere "trilho em cima do funil" tem "execute if block 2 121 0 minecraft:rail" "Test passed"
confere "trilho em cima do caldeirao" tem "execute if block 0 121 2 minecraft:rail" "Test passed"
fim
