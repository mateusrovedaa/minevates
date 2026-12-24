#!/bin/bash
# Neve (patch 0027): camada de neve quebrada com pa dropa bolas de neve; antes nao dropava nada
# porque o loot de bloco nao sabia quem quebrou (a tabela da camada exige isso).
source "$(dirname "$0")/lib.sh"
servidor
# espera ate 20 s o jogador ter N bolas de neve (clear ... 0 so conta)
bolas() { for _ in $(seq 20); do tem "clear Neve minecraft:snowball 0" "Found $1 " && return; sleep 1; done; return 1; }
bot Neve "wait 12; dig 1 120 0 1; wait 12; dig 1 120 0 1; wait 6; quit"
c "tp Neve 0.5 120 0.5"; c "gamemode survival Neve"; sleep 1
c "fill -4 119 -4 4 119 4 minecraft:stone"; c "fill -4 120 -4 4 123 4 minecraft:air"; c "clear Neve"
c "give Neve minecraft:diamond_shovel"
# vidro nos outros lados do bloco: sem isso as bolas as vezes caiam fora do alcance de pegar
c "setblock 2 120 0 minecraft:glass"; c "setblock 1 120 -1 minecraft:glass"; c "setblock 1 120 1 minecraft:glass"
c "setblock 1 120 0 minecraft:snow[layers=3]"
confere "camada de 3 com pa da 3 bolas" bolas 3
c "setblock 1 120 0 minecraft:snow_block"
confere "bloco de neve com pa da mais 4 bolas (7 no total)" bolas 7
fim
