#!/bin/bash
# Mob em cima de fogueira acesa leva dano (patch 0088). A fogueira tinha uma forma de "dentro" de
# 7/16 de bloco; o mob em pe nela fica com os pes exatamente no topo dessa forma, nunca tocava e
# nao levava dano. Camaras de farm (raid, comida assada) dependem disso. Cada vaca fica numa
# celula de vidro 1x1: uma em fogueira acesa, outra em fogueira apagada.
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 60; quit"   # mantem o chunk carregado
c "difficulty easy"; c "gamerule do_daylight_cycle false"; c "time set 1000"
c "fill -2 99 -2 6 104 2 minecraft:glass"; c "fill 0 100 0 0 101 0 minecraft:air"; c "fill 4 100 0 4 101 0 minecraft:air"
c "tp Olho 2.5 105 0.5"; c "gamemode creative Olho"
c "setblock 0 100 0 minecraft:campfire[lit=true]"; c "setblock 4 100 0 minecraft:campfire[lit=false]"
c "kill @e[type=!minecraft:player]"; sleep 1
c "summon minecraft:cow 0.5 100.5 0.5"; c "summon minecraft:cow 4.5 100.5 0.5"
sleep 2   # 1 de dano a cada meio segundo: viva e ferida, longe de morrer
vida() { q "data get entity @e[type=minecraft:cow,x=$1.5,y=100.5,z=0.5,distance=..0.9,limit=1] Health" | grep -oE "entity data: [0-9.]+f" | grep -oE "[0-9.]+"; }
ferida() { local v; v=$(vida 0); [ -n "$v" ] && awk "BEGIN{exit !($v > 0 && $v < 10)}"; }
inteira() { [ "$(vida 4)" = "10" ]; }
morta() { for _ in $(seq 15); do tem "execute if entity @e[type=minecraft:cow,x=0.5,y=100.5,z=0.5,distance=..0.9]" "Test failed" && return; sleep 1; done; return 1; }
confere "vaca em cima da fogueira acesa leva dano" ferida
confere "vaca em cima da fogueira apagada fica inteira" inteira
confere "vaca em cima da fogueira acesa morre" morta
fim
