#!/bin/bash
# Shulker box nao entra em outra shulker box pela tela (patch 0069): clique normal, shift-click e
# tecla de numero. O funil tambem nao poe. Terra entra normalmente (controle).
# Tela da shulker: 0-26 caixa, 27-53 inventario, 54-62 hotbar. Tela do funil: 0-4, hotbar 32-40.
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 16; slot 8; wait 1;
  place 2 120 0; wait 2; click 54; wait 1; click 0; wait 1; click 54; wait 1; closewin; wait 1;
  place 2 120 1; wait 2; click 55 0 1; wait 1; closewin; wait 1;
  place 2 120 -1; wait 2; click 2 2 2; wait 1; click 58 0 1; wait 1; closewin; wait 1;
  place 0 120 2; wait 2; click 35 0 1; wait 1; closewin; wait 30; quit"
c "tp Zed 0.5 120 0.5"; c "gamemode survival Zed"; sleep 2
c "fill -3 119 -3 3 119 3 minecraft:stone"; c "fill -3 120 -3 3 123 3 minecraft:air"
c "setblock 2 120 0 minecraft:shulker_box"; c "setblock 2 120 1 minecraft:shulker_box"
c "setblock 2 120 -1 minecraft:shulker_box"; c "setblock 0 120 3 minecraft:shulker_box"
c "setblock 0 120 2 minecraft:hopper[facing=south]"
c "give Zed minecraft:shulker_box 4"; c "give Zed minecraft:dirt 1"
sleep 3; c "tp Zed 0.5 120 0.5"   # com a maquina ocupada o primeiro tp pode chegar antes do spawn
for _ in $(seq 60); do grep -q "dirt" <<< "$(q "data get block 2 120 -1 Items")" && break; sleep 1; done
sleep 12
confere "clique normal nao poe shulker na shulker" nao tem "data get block 2 120 0 Items" "shulker_box"
confere "shift-click nao poe shulker na shulker" nao tem "data get block 2 120 1 Items" "shulker_box"
confere "tecla de numero nao poe shulker na shulker" nao tem "data get block 2 120 -1 Items" "shulker_box"
confere "terra entra por shift-click (controle)" tem "data get block 2 120 -1 Items" "dirt"
confere "o funil recebeu a shulker" tem "data get block 0 120 2 Items" "shulker_box"
confere "e nao passa para a shulker de baixo" nao tem "data get block 0 120 3 Items" "shulker_box"
fim
