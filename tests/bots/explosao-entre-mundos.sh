#!/bin/bash
# Explosao entre mundos (claims): o evento de explosao nao diz o mundo, e o claims oficial
# barrava qualquer explosao nas coordenadas de um Terreno, em qualquer mundo. A Alice cria um
# Terreno no overworld e sai; uma TNT no Nether, nas mesmas coordenadas, tem de quebrar blocos.
# No overworld o Terreno continua protegido. Falha no wasm antigo (a TNT do Nether nao quebra).
source "$(dirname "$0")/lib.sh"
servidor claims
N="execute in minecraft:the_nether"
bot Alice "wait 10; cmd claim 10; wait 4; quit"
c "op Alice"; c "tp Alice 3000.5 120 3000.5"; sleep 5      # longe do spawn: o chunk descarrega depois
c "fill 2990 119 2990 3010 119 3010 minecraft:stone"; c "fill 2990 120 2990 3010 125 3010 minecraft:air"
sleep 10; confere "a Alice criou o Terreno no overworld" grep -q "Terreno criado" "$W/Alice.log"
sleep 20                                                    # sem ninguem perto, o overworld em 3000 descarrega
bot Bob "wait 60; quit"
c "gamemode creative Bob"; c "$N run tp Bob 3000.5 100 2990.5"; sleep 5
c "$N run fill 2995 99 2995 3005 99 3005 minecraft:netherrack"; c "$N run fill 2995 100 2995 3005 104 3005 minecraft:air"
c "$N run summon minecraft:tnt 3000.5 100 3000.5"; sleep 7
confere "TNT no Nether, nas coordenadas do Terreno do overworld, quebra blocos" tem "$N unless block 3000 99 3000 minecraft:netherrack" "Test passed"
c "tp Bob 3000.5 120 2990.5"; sleep 5
c "summon minecraft:tnt 3000.5 120 3000.5"; sleep 7
confere "TNT dentro do Terreno no overworld continua sem quebrar" bloco "3000 119 3000" minecraft:stone
fim
