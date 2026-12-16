#!/bin/bash
# Golem de farm de ferro com piso de agua (patch 0042). Tres aldeoes que dormiram ha pouco veem um
# zumbi, entram em panico e chamam um iron golem. O chao inteiro do cercado tem uma camada de
# agua, como nas farms de ferro: no jogo oficial o golem nasce com agua nos pes. Antes o Pumpkin
# recusava agua no bloco dos pes e o golem nunca nascia.
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 60; quit"   # mantem o chunk carregado
c "tp Olho 0.5 127 0.5"; c "gamemode creative Olho"   # em cima do teto de vidro
c "difficulty easy"; c "gamerule do_daylight_cycle false"; c "time set 1000"
c "fill -6 118 -6 6 126 6 minecraft:glass"; c "fill -5 119 -5 5 125 5 minecraft:air"
c "fill -5 118 -5 5 118 5 minecraft:stone"   # golem nao nasce em cima de vidro
c "fill -5 119 -5 5 119 5 minecraft:water"   # piso de agua parada em cima da pedra
c "kill @e[type=!minecraft:player]"; sleep 1
T=$(q "time query gametime" | grep -oE '[0-9]+' | tail -1)
for x in -2 0 2; do
  c "summon minecraft:villager $x.5 119 0.5 {Brain:{memories:{\"minecraft:last_slept\":{value:${T}L}}}}"
done
c "summon minecraft:zombie 0.5 119 4.5 {NoAI:1b,PersistenceRequired:1b}"
golem() { for _ in $(seq 30); do tem "execute if entity @e[type=minecraft:iron_golem]" "Count" && return; sleep 1; done; return 1; }
confere "aldeoes em panico chamam um iron golem no piso de agua" golem
fim
