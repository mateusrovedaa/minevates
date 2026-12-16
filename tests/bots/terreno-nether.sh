#!/bin/bash
# Terreno no Nether (claims, worlds no config.toml): a Alice faz /claim no Nether e a Eve, sem
# permissao, nao quebra bloco dentro dele. O Terreno vale so no mundo em que foi criado: nas
# mesmas coordenadas do overworld a Eve quebra. Antes o /claim so funcionava no overworld.
# No End, a ilha principal (end-island-radius, 200 blocos de 0,0) recusa Terreno.
source "$(dirname "$0")/lib.sh"
servidor claims
N="execute in minecraft:the_nether"
bot Alice "wait 8; cmd claim; wait 40; quit"
c "op Alice"; c "give Alice minecraft:golden_shovel 1"
c "$N run tp Alice 0.5 100 0.5"; sleep 3   # carrega o Nether em volta
c "$N run fill -10 99 -10 20 99 20 minecraft:netherrack"; c "$N run fill -10 100 -10 20 104 20 minecraft:air"
c "fill -10 119 -10 20 119 20 minecraft:stone"; c "fill -10 120 -10 20 125 20 minecraft:air"
sleep 4
bot Eve "wait 6; dig 2 99 2; wait 10; dig 2 119 2; wait 5; quit"
c "$N run tp Eve 2.5 100 3.5"; c "gamemode creative Eve"
sleep 10; confere "Eve nao quebra no Terreno da Alice no Nether" tem "$N if block 2 99 2 minecraft:netherrack" "Test passed"
c "tp Eve 2.5 120 3.5"
sleep 9;  confere "no overworld, nas mesmas coordenadas, a Eve quebra" tem "execute unless block 2 119 2 minecraft:stone" "Test passed"
confere "a Alice criou o Terreno no Nether" grep -q "Terreno criado" "$W/Alice.log"
E="execute in minecraft:the_end"
bot Ana "wait 8; cmd claim; wait 4; quit"
c "op Ana"; c "gamemode creative Ana"; c "$E run tp Ana 50.5 100 0.5"   # carrega o End; cai no chao feito logo abaixo
c "$E run fill 40 80 -10 60 80 10 minecraft:end_stone"
sleep 11; confere "no End, a ilha principal recusa Terreno" grep -q "ilha principal do End" "$W/Ana.log"
fim
