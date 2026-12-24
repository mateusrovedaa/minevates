#!/bin/bash
# Loot com set_potion (patch 0025): stray e bogged mortos por jogador soltam flecha com efeito
# (lentidao, veneno), nao a "Uncraftable Tipped Arrow" sem pocao.
source "$(dirname "$0")/lib.sh"
servidor
ATAQUES=$(for i in $(seq 1 12); do printf 'attack type=133; wait 1; '; done; for i in $(seq 1 12); do printf 'attack type=16; wait 1; '; done)
bot Arq "wait 10; $ATAQUES wait 40; quit"
c "tp Arq 0.5 120 0.5"; c "gamemode survival Arq"; sleep 2
c "fill -3 119 -3 3 119 3 minecraft:stone"; c "fill -3 120 -3 3 123 3 minecraft:air"
for i in $(seq 1 12); do c "summon stray 1.5 120 0.5 {NoAI:1b,Health:1f}"; c "summon bogged -0.5 120 0.5 {NoAI:1b,Health:1f}"; done
sleep 50
# a queda e sorteada (stray: lentidao, bogged: veneno); basta uma flecha vir com a pocao
confere "pegou flecha com efeito" tem "data get entity Arq Inventory" "potion_contents: {potion: [0-9]*}}, count: [0-9]*, id: \"minecraft:tipped_arrow"
confere "nenhuma flecha sem pocao" nao tem "data get entity Arq Inventory" "components: {}, count: [0-9]*, id: \"minecraft:tipped_arrow"
fim
