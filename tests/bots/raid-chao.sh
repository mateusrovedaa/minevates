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
# resposta "x y z" <bloco>: "Test passed" ou "Test failed"; vazio se a consulta deu erro (chunk
# descarregada, bloco invalido), e ai nenhuma checagem abaixo passa.
resposta() { q "execute if block $1 $2" | grep -oE "Test (passed|failed)" | tail -1; }
e() { [ "$(resposta "$1" "$2")" = "Test passed" ]; }
nao_e() { [ "$(resposta "$1" "$2")" = "Test failed" ]; }
# o saqueador anda e pula: espera uma leitura com ele no chao (OnGround 1b) e usa a posicao dela
no_chao() {
  for _ in $(seq 20); do
    D=$(q "data get entity @e[type=minecraft:pillager,limit=1]")
    echo "$D" | grep -qE 'OnGround: ?1b' && P=$(echo "$D" | grep -oE 'Pos: ?\[[^]]*\]' | tail -1) && [ -n "$P" ] && return
  done
  return 1
}
confere "um saqueador parado no chao" no_chao
echo "  posicao de um saqueador: $P"
read -r x y z <<< "$(echo "$P" | sed 's/Pos://' | tr -d '[]d,' | awk 'function f(v){return v<int(v)?int(v)-1:int(v)} {print f($1), f($2), f($3)}')"
confere "nasceu na superficie, nao na altura do centro (y $y > 30)" test "${y:-0}" -gt 30
# pes e cabeca livres: ar, planta baixa ou camada de neve (#replaceable), mas nao liquido
for dy in 0 1; do
  confere "o bloco em y+$dy da para atravessar" e "$x $((y + dy)) $z" "#minecraft:replaceable"
  confere "o bloco em y+$dy nao e agua" nao_e "$x $((y + dy)) $z" minecraft:water
  confere "o bloco em y+$dy nao e lava" nao_e "$x $((y + dy)) $z" minecraft:lava
done
# embaixo, um bloco cheio de superficie (grama, terra, areia, pedra, cascalho, neve, terracota, argila).
# A grama vai a parte: no Pumpkin a tag #minecraft:dirt nao a inclui.
solido() {
  for b in minecraft:grass_block "#minecraft:dirt" "#minecraft:sand" "#minecraft:base_stone_overworld" minecraft:gravel \
    minecraft:snow_block "#minecraft:terracotta" minecraft:clay; do
    e "$1" "$b" && return
  done
  return 1
}
confere "embaixo dos pes ha chao solido" solido "$x $((y - 1)) $z"
fim
