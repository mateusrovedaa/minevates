#!/bin/bash
# Limite de cruzamento (claims, breed-limit): com 40 vacas num raio de 32 blocos, duas vacas
# alimentadas nao fazem filhote e quem esta perto le "Curral cheio"; com poucas vacas, nasce.
source "$(dirname "$0")/lib.sh"
servidor claims
vacas() { q "execute positioned 0 120 5 if entity @e[type=minecraft:cow,distance=..14]" | grep -oE 'Count: [0-9]+' | grep -oE '[0-9]+'; }
# ate 15 s esperando dar N vacas
conta() { for _ in $(seq 15); do [ "$(vacas)" = "$1" ] && return; sleep 1; done; return 1; }
# 30 = id de entidade da vaca no 26.4.1: `interact type=30` alimenta a vaca mais nova, a cada 1,5 s
bot Faz "wait 8; $(for i in $(seq 60); do printf 'interact type=30; wait 1.5; '; done)quit"
# o chunk so carrega com o jogador perto: primeiro o bot, depois a obra
c "tp Faz 0.5 120 0.5"; c "gamemode survival Faz"; c "give Faz minecraft:wheat 64"; sleep 2
# cercado: bot e as duas vacas no meio; as vacas paradas (NoAI) ficam a 10 blocos, dentro do raio
c "fill -4 119 -4 4 119 14 minecraft:stone"; c "fill -4 120 -4 4 124 14 minecraft:air"
c "fill -3 120 -3 3 121 3 minecraft:glass hollow"; c "fill -2 120 -2 2 121 2 minecraft:air"
c "fill -3 120 8 3 121 14 minecraft:glass hollow"
for i in 1 2 3; do c "summon minecraft:cow 0 120 11 {NoAI:1b}"; done
sleep 6; c "summon minecraft:cow 1.5 120 0.5"; sleep 4; c "summon minecraft:cow 1.5 120 -0.5"
confere "com 5 vacas, nasce o filhote (6)" conta 6
# espalhadas: 24 no mesmo bloco se esmagam (maxEntityCramming)
for i in $(seq 35); do c "summon minecraft:cow $((i % 5 - 2)) 120 $((i / 5 % 5 + 9)) {NoAI:1b}"; done
# 41 vacas agora; as duas novas fazem 43 e assim devem ficar
sleep 2; c "summon minecraft:cow -1.5 120 0.5"; sleep 4; c "summon minecraft:cow -1.5 120 -0.5"
sleep 14
confere "com 43 vacas, nao nasce filhote" conta 43
confere "o jogador le Curral cheio" grep -q "Curral cheio: limite de 40 vacas" "$W/Faz.log"
fim
