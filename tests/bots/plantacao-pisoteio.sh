#!/bin/bash
# Pisoteio (pumpkin-patch 0054, issue #103): cair na terra arada do terreno de outro jogador nao
# vira terra (o claims recusa a quebra); fora de terreno vira, como no jogo oficial. Uma queda
# de 3 blocos sempre pisoteia.
source "$(dirname "$0")/lib.sh"
servidor claims clans
c "gamerule random_tick_speed 0"  # terra arada sem agua seca sozinha e vira terra, sem ninguem pisar
Q=""; for i in $(seq 1 30); do Q="$Q; move 0 -0.1 0 0"; done; Q="$Q; move 0 0 0"
bot Dono "wait 5; cmd claim criar; wait 40; quit"
bot Zeca "wait 20$Q; wait 10$Q; wait 5; quit"
c "tp Dono 0.5 121 0.5"; c "give Dono minecraft:golden_shovel 1"; c "gamemode survival Zeca"
c "fill -30 119 -12 30 119 12 minecraft:dirt"; c "fill -30 120 -12 30 125 12 minecraft:air"
c "fill -1 120 -1 1 120 1 minecraft:farmland"; c "fill 20 120 -1 22 120 1 minecraft:farmland"
c "tp Zeca 0.5 124 0.5"
sleep 22
confere "terreno de outro: a terra arada continua" bloco "0 120 0" minecraft:farmland
confere "Zeca foi avisado de quem e o terreno" grep -qE "^(CHAT|BAR).*Dono" "$W/Zeca.log"
c "tp Zeca 21.5 124 0.5"
sleep 10
confere "fora de terreno: virou terra" bloco "21 120 0" minecraft:dirt
fim
