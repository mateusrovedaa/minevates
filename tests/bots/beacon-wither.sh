#!/bin/bash
# Beacon abre (patch 0033: o bloco nao achava o inventario e cancelava) e o Wither nasce montado
# deitado no chao (patch 0034: o Pumpkin so aceitava o T em pe; o vanilla aceita qualquer direcao).
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 10; use 3 120 0; wait 2; closewin; wait 4; place 1 119 2; wait 10; quit"
c "tp Zed 2.5 120 3.5"; c "gamemode survival Zed"; c "difficulty hard"; sleep 2
c "fill -4 119 -4 4 119 4 minecraft:stone"; c "fill -4 120 -4 4 124 4 minecraft:air"
c "setblock 3 120 0 minecraft:beacon"
# T deitado: base em z=0, meio e bracos em z=1, cabecas em z=2 (a ultima o Zed poe)
for p in "0 120 0" "0 120 1" "-1 120 1" "1 120 1"; do c "setblock $p minecraft:soul_sand"; done
c "setblock -1 120 2 minecraft:wither_skeleton_skull"; c "setblock 0 120 2 minecraft:wither_skeleton_skull"
sleep 5
confere "o beacon abre" grep -q "^WINDOW " "$W/Zed.log"
c "give Zed minecraft:wither_skeleton_skull"
sleep 8
confere "o Wither deitado nasce" tem "execute if entity @e[type=minecraft:wither]" "Test passed"
c "kill @e[type=minecraft:wither]"
fim
