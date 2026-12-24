#!/bin/bash
# monster_despawn_vertical (patch 0051, #81): monstro a mais de N blocos acima ou abaixo do
# jogador mais próximo some e não nasce, como o despawn-ranges vertical do Paper. Cavernas escuras
# embaixo de uma base iluminada enchiam o limite de monstros e nada nascia perto dos jogadores.
# VERTICAL=0 bash monstro-vertical.sh confere o comportamento oficial (desligado).
V=${VERTICAL:-64}
AJUSTE="s/^monster_despawn_vertical = .*/monster_despawn_vertical = $V/"
source "$(dirname "$0")/lib.sh"
servidor
bot P "wait 90; quit"; sleep 4
c "gamemode creative P"; c "tp P 0.5 121 0.5"
c "fill -3 119 -3 3 119 3 minecraft:stone"; sleep 5
for y in 30 100; do c "fill -2 $((y-1)) -2 2 $((y+2)) 2 minecraft:stone hollow"; done
c "summon minecraft:zombie 0.5 30 0.5"
c "summon minecraft:zombie 0.5 30 0.5 {PersistenceRequired:1b}"
c "summon minecraft:zombie 0.5 100 0.5"
c "tp P 0.5 121 0.5"; sleep 5
fundo=$(q "execute if entity @e[type=minecraft:zombie,x=-2,y=25,z=-2,dx=4,dy=10,dz=4]" | grep -oE "Count: [0-9]+|Test failed")
perto=$(q "execute if entity @e[type=minecraft:zombie,x=-2,y=95,z=-2,dx=4,dy=10,dz=4]" | grep -oE "Count: [0-9]+|Test failed")
if [ "$V" -gt 0 ]; then
  confere "zumbi 90 blocos abaixo some e o persistente fica ($fundo)" test "$fundo" = "Count: 1"
else
  confere "desligado: os dois zumbis 90 blocos abaixo ficam ($fundo)" test "$fundo" = "Count: 2"
fi
confere "zumbi 20 blocos abaixo fica ($perto)" test "$perto" = "Count: 1"
fim
