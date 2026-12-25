#!/bin/bash
# /trust clan (claims): quem e do clan constroi no terreno depois do /trust clan, e para de
# construir depois do /untrust clan; quem nao e do clan nunca constroi.
source "$(dirname "$0")/lib.sh"
servidor claims clans
bot Alice "wait 4; cmd clan create MVT Minevates; wait 2; cmd clan invite Bob; wait 4; cmd claim criar; wait 14; cmd trust clan; wait 24; cmd untrust clan; wait 26; quit"
c "op Alice"; c "tp Alice 0.5 120 0.5"; c "give Alice minecraft:golden_shovel 1"; sleep 1
c "fill -10 119 -10 20 119 20 minecraft:stone"; c "fill -10 120 -10 20 125 20 minecraft:air"
bot Bob "wait 4; cmd clan join MVT; wait 6; dig 2 119 2; wait 12; dig 3 119 3; wait 30; dig 4 119 4; wait 5; quit"
c "tp Bob 3.5 120 3.5"; c "gamemode creative Bob"
bot Eve "wait 25; dig 1 119 1; wait 5; quit"
c "tp Eve 1.5 120 1.5"; c "gamemode creative Eve"
sleep 13; confere "Bob (do clan) nao quebra antes do /trust clan" bloco "2 119 2" minecraft:stone
sleep 14; confere "Bob quebra depois do /trust clan" tem "execute unless block 3 119 3 minecraft:stone" "Test passed"
sleep 2;  confere "Eve (fora do clan) nao quebra" bloco "1 119 1" minecraft:stone
sleep 30; confere "Bob nao quebra depois do /untrust clan" bloco "4 119 4" minecraft:stone
fim
