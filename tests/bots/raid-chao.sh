#!/bin/bash
# Onde a raid nasce (issue #157, patch 0081). O centro da vila (um sino) fica numa sala no fundo,
# em y 0, dentro da pedra. No jogo oficial a onda nasce na superficie da coluna sorteada, em cima
# de bloco solido e fora d'agua. Antes o Pumpkin usava a altura do centro em toda coluna e aceitava
# a primeira: os mobs nasciam dentro da pedra (ou na agua, ou no ar, numa farm de raid).
source "$(dirname "$0")/lib.sh"
servidor
bot Raid "wait 200; quit"
c "difficulty easy"; c "gamerule do_daylight_cycle false"; c "time set 1000"
c "fill -3 0 -3 3 4 3 minecraft:stone"; c "fill -2 1 -2 2 3 2 minecraft:air"
c "setblock 2 1 0 minecraft:smithing_table"
c "tp Raid -1.5 1 1.5"; c "gamemode creative Raid"
c "summon minecraft:villager -0.5 1 0.5"
# so ha vila quando o aldeao ocupa a bancada
lembra() { for _ in $(seq 60); do tem "data get entity @e[type=minecraft:villager,limit=1] Brain.memories" "job_site" && return; sleep 1; done; return 1; }
confere "o aldeao ocupou a bancada (ha vila)" lembra
c "effect give Raid minecraft:bad_omen 600 0"
# omen da raid (30 s) + espera da primeira onda (15 s)
saqueador() { for _ in $(seq 90); do tem "execute if entity @e[type=minecraft:pillager]" "Count" && return; sleep 1; done; return 1; }
confere "a raid comecou e a primeira onda nasceu" saqueador
P=$(q "data get entity @e[type=minecraft:pillager,limit=1] Pos" | grep -oE '\[[^]]*\]' | tail -1)
echo "  posicao de um saqueador: $P"
read -r x y z <<< "$(echo "$P" | tr -d '[]d,' | awk '{printf "%d %d %d", ($1<0?$1-1:$1), $2, ($3<0?$3-1:$3)}')"
confere "nasceu na superficie, nao na altura do centro (y $y > 30)" test "${y:-0}" -gt 30
confere "os pes nao estao dentro d'agua" nao bloco "$x $y $z" minecraft:water
confere "embaixo dos pes nao e ar" nao bloco "$x $((y - 1)) $z" minecraft:air
confere "embaixo dos pes nao e agua" nao bloco "$x $((y - 1)) $z" minecraft:water
fim
