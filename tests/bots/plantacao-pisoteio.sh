#!/bin/bash
# Pisoteio (pumpkin-patch 0054, issue #103): cair na terra arada do terreno de outro jogador nao
# vira terra (o claims recusa a quebra); fora de terreno vira, como no jogo oficial. Uma queda
# de 3 blocos sempre pisoteia.
source "$(dirname "$0")/lib.sh"
servidor claims clans
Q=""; for i in $(seq 1 30); do Q="$Q; move 0 -0.1 0 0"; done; Q="$Q; move 0 0 0"
bot Dono "wait 5; cmd claim; wait 80; quit"
c "tp Dono 0.5 121 0.5"; c "give Dono minecraft:golden_shovel 1"; sleep 8
# sem agua nem planta, a terra arada vira terra sozinha num random tick: desliga
c "gamerule random_tick_speed 0"
c "fill -30 119 -12 30 119 12 minecraft:dirt"; c "fill -30 120 -12 30 125 12 minecraft:air"
c "fill -1 120 -1 1 120 1 minecraft:farmland"; c "fill 20 120 -1 22 120 1 minecraft:farmland"
# um bot por queda, para a segunda nao depender do tempo da primeira
for caso in "Zeca 0" "Olga 21"; do
  set -- $caso
  bot $1 "wait 12$Q; wait 20; quit"
  sleep 3; c "gamemode survival $1"; c "tp $1 $2.5 124 0.5"; sleep 22
done
confere "terreno de outro: a terra arada continua" bloco "0 120 0" minecraft:farmland
confere "Zeca foi avisado de quem e o terreno" grep -qE "^(CHAT|BAR).*Dono" "$W/Zeca.log"
confere "fora de terreno: virou terra" bloco "21 120 0" minecraft:dirt
fim
