#!/bin/bash
# Passos Profundos (patch 0061, issue #113): o encantamento vira o atributo
# water_movement_efficiency enquanto a bota esta no pe, como no jogo oficial (1/3 por nivel). Sem
# o atributo o cliente nada na velocidade normal. Tambem confere Agilidade (sneaking_speed).
source "$(dirname "$0")/lib.sh"
servidor
bot Nado "wait 25; quit"
sleep 3
c "gamemode survival Nado"
confere "controle: sem bota, eficiencia na agua 0" tem "attribute Nado minecraft:water_movement_efficiency get" " 0"
c "item replace entity Nado armor.feet with minecraft:diamond_boots[enchantments={depth_strider:3}]"
sleep 1
confere "bota com Passos Profundos III: eficiencia 1" tem "attribute Nado minecraft:water_movement_efficiency get" " 1"
c "item replace entity Nado armor.feet with minecraft:diamond_boots[enchantments={depth_strider:1}]"
sleep 1
confere "Passos Profundos I: eficiencia 1/3" tem "attribute Nado minecraft:water_movement_efficiency get" " 0.33"
c "item replace entity Nado armor.feet with minecraft:air"
sleep 1
confere "tirou a bota: volta a 0" tem "attribute Nado minecraft:water_movement_efficiency get" " 0"
c "item replace entity Nado armor.legs with minecraft:diamond_leggings[enchantments={swift_sneak:3}]"
sleep 1
confere "Agilidade III na calca: sneaking_speed 0.3 + 0.45" tem "attribute Nado minecraft:sneaking_speed get" " 0.75"
fim
