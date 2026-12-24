#!/bin/bash
# Shulker box quebrada mantem o que tinha dentro (issue #3456 do Pumpkin).
source "$(dirname "$0")/lib.sh"
servidor
# a 3 blocos: a 2, o Zed as vezes pegava do chao a shulker que caia
bot Zed "wait 6; place 3 119 0; wait 4; slot 1; wait 1; dig 3 120 0 2; wait 20; quit"
c "tp Zed 0.5 120 0.5"; c "gamemode survival Zed"; sleep 2
c "fill -3 119 -3 3 119 3 minecraft:stone"; c "fill -3 120 -3 3 123 3 minecraft:air"
c 'give Zed minecraft:shulker_box[minecraft:container=[{slot:0,item:{id:"minecraft:diamond",count:5}}]] 1'
c "give Zed minecraft:diamond_pickaxe 1"
sleep 5
confere "a shulker box foi colocada" bloco "3 120 0" minecraft:shulker_box
confere "com os 5 diamantes dentro" tem "data get block 3 120 0 Items" "minecraft:diamond"
sleep 6
confere "e quebrada" nao bloco "3 120 0" minecraft:shulker_box
sleep 2
confere "o item que caiu ainda tem os diamantes" tem "execute as @e[type=item,x=-3,y=119,z=-3,dx=6,dy=4,dz=6] run data get entity @s Item" "minecraft:diamond\""
fim
