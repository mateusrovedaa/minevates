#!/bin/bash
# Agua colocada com balde fica (fonte) e escorre; agua no buraco nao some.
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 8; useitem 0 90; wait 9; slot 1; wait 1; useitem 0 90; wait 40; quit"
c "tp Zed 2.5 120 0.5"; c "gamemode survival Zed"; sleep 2
c "fill -6 119 -6 6 119 6 minecraft:stone"; c "fill -6 120 -6 6 124 6 minecraft:air"
c "fill -1 118 2 1 119 4 minecraft:stone"; c "setblock 0 119 3 minecraft:air"
c "give Zed minecraft:water_bucket 1"; c "give Zed minecraft:water_bucket 1"
sleep 7
c "tp Zed 0.5 120.2 3.5"; sleep 1
confere "balde no chao: fica a fonte" tem "execute if block 2 120 0 minecraft:water[level=0]" "Test passed"
confere "balde no chao: escorre do lado" tem "execute if block 3 120 0 minecraft:water" "Test passed"
sleep 5
confere "balde no buraco: fica a fonte" tem "execute if block 0 119 3 minecraft:water[level=0]" "Test passed"
sleep 10
confere "depois de 10 s a fonte do chao continua" tem "execute if block 2 120 0 minecraft:water[level=0]" "Test passed"
confere "depois de 10 s a do buraco continua" tem "execute if block 0 119 3 minecraft:water[level=0]" "Test passed"
fim
