#!/bin/bash
# Agua escorre: colocada pelo console e com balde, num chao plano e num corredor de 1 bloco.
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 9; useitem 0 90; wait 25; quit"
c "tp Zed 10.5 121 5.5"; c "gamemode survival Zed"; sleep 2
# chao 5 blocos alem da agua do balde: com um buraco a ate 4, ela escorre so para o lado dele
c "fill -6 119 -6 16 119 11 minecraft:dirt"; c "fill -6 120 -6 16 126 11 minecraft:air"
c "fill -1 120 -3 1 122 6 minecraft:stone"; c "fill 0 120 -2 0 122 6 minecraft:air"   # corredor x=0, z -2..6
c "give Zed minecraft:water_bucket 1"
c "setblock 0 120 -2 minecraft:water"; c "setblock 5 120 0 minecraft:water"
sleep 6
confere "console, chao plano: escorre 1 bloco" tem "execute if block 6 120 0 minecraft:water" "Test passed"
confere "console, chao plano: escorre 3 blocos" tem "execute if block 8 120 0 minecraft:water" "Test passed"
confere "console, corredor: escorre 3 blocos" tem "execute if block 0 120 1 minecraft:water" "Test passed"
sleep 6
confere "balde: a agua ficou" tem "execute if block 10 120 5 minecraft:water" "Test passed"
confere "balde: escorre para o lado" tem "execute if block 11 120 5 minecraft:water" "Test passed"
fim
