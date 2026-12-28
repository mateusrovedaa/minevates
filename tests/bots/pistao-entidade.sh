#!/bin/bash
# Pistao (patch 0065, issue #67): nao empurra bloco com dados proprios (block entity), como no
# jogo oficial. Antes empurrava spawner, bau de cobre, estante e outros cujo tipo de block entity
# tem outro nome, e eles perdiam o conteudo.
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 25; quit"
sleep 3
c "tp Olho 0.5 120 -3.5"
c "fill -4 119 -6 8 119 8 minecraft:stone"; c "fill -4 120 -6 8 123 8 minecraft:air"
n=0
for b in spawner copper_chest oak_shelf bee_nest; do
  z=$((n * 2)); n=$((n + 1))
  c "setblock 0 120 $z minecraft:piston[facing=east]"; c "setblock 1 120 $z minecraft:$b"
  c "setblock -1 120 $z minecraft:redstone_block"
done
c "setblock 0 120 8 minecraft:piston[facing=east]"; c "setblock 1 120 8 minecraft:stone"; c "setblock -1 120 8 minecraft:redstone_block"
sleep 4
confere "controle: a pedra e empurrada" bloco "2 120 8" minecraft:stone
n=0
for b in spawner copper_chest oak_shelf bee_nest; do
  z=$((n * 2)); n=$((n + 1))
  confere "$b fica no lugar" bloco "1 120 $z" minecraft:$b
done
fim
