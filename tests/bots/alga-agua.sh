#!/bin/bash
# Alga numa coluna de agua caindo: dá para colocar, e quebrar a alga deixa agua parada (fonte),
# como no jogo oficial (o jeito de fazer coluna de bolhas/elevador).
source "$(dirname "$0")/lib.sh"
servidor
# a primeira alga so vai se a agua ja tiver caido: o bot espera o console montar a coluna
bot Zed "wait 14; place 2 119 0; wait 3; place 2 120 0; wait 10; dig 2 120 0; wait 2; dig 2 121 0; wait 20; quit"
c "tp Zed 0.5 120 0.5"; c "gamemode survival Zed"; sleep 2
c "fill -3 119 -3 5 119 3 minecraft:stone"; c "fill -3 120 -3 5 127 3 minecraft:air"
c "fill 1 120 -1 3 126 1 minecraft:glass"; c "fill 2 120 0 2 126 0 minecraft:air"
c "setblock 2 126 0 minecraft:water"; c "give Zed minecraft:kelp 4"
sleep 3
confere "a agua cai pela coluna" tem "execute if block 2 120 0 minecraft:water[level=8]" "Test passed"
for _ in $(seq 30); do grep -q "^USED 2 120 0" "$W/Zed.log" && break; sleep 1; done; sleep 1
confere "a primeira alga foi colocada" bloco "2 120 0" minecraft:kelp_plant
confere "a segunda alga foi colocada" bloco "2 121 0" minecraft:kelp
for _ in $(seq 60); do grep -q "^DUG 2 121 0" "$W/Zed.log" && break; sleep 1; done; sleep 2
confere "quebrar a alga deixa agua parada" tem "execute if block 2 120 0 minecraft:water[level=0]" "Test passed"
confere "quebrar a alga de cima tambem" tem "execute if block 2 121 0 minecraft:water[level=0]" "Test passed"
fim
