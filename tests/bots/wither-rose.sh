#!/bin/bash
# Wither rose (patch 0094, issue #199). No jogo oficial (`LivingEntity.createWitherRose`), quem morre
# com o Wither no crédito da morte deixa uma wither rose no lugar; se o bloco não é ar, se a rosa não
# fica ali (precisa de terra, netherrack ou areia/solo das almas embaixo) ou se `mob_griefing` está
# desligado, ela cai como item. O crédito vale por 100 ticks depois do último dano, então a morte pelo
# efeito de wither que o Wither deu também conta. Sem o patch, nada aparece.
# Cada caso usa um aldeão parado (não dropa nada) numa coluna própria.
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 90; quit"; sleep 3
c "gamemode spectator Olho"; c "tp Olho 20 130 0"
c "gamerule spawn_mobs false"; c "time set 1000"
c "fill -2 119 -2 42 119 2 minecraft:grass_block"; c "fill -2 120 -2 42 124 2 minecraft:air"
c "kill @e[type=!minecraft:player]"
c "summon minecraft:wither 20.5 140 20.5 {NoAI:1b}"; sleep 1
W_="@e[type=minecraft:wither,limit=1]"
aldeao() { c "summon minecraft:villager $1.5 120 0.5 {NoAI:1b}"; }
alvo() { echo "@e[type=minecraft:villager,x=$1.5,y=120,z=0.5,distance=..1,limit=1]"; }
item() { tem "execute positioned $1.5 120 0.5 run data get entity @e[type=minecraft:item,distance=..2,limit=1] Item" "minecraft:wither_rose"; }

aldeao 0; c "damage $(alvo 0) 100 minecraft:wither_skull by $W_"; sleep 1
confere "morto pelo Wither na grama: nasce a rosa" bloco "0 120 0" minecraft:wither_rose

c "setblock 10 119 0 minecraft:stone"; aldeao 10; c "damage $(alvo 10) 100 minecraft:wither_skull by $W_"; sleep 1
confere "na pedra a rosa não fica" bloco "10 120 0" minecraft:air
confere "e cai como item" item 10

aldeao 20; c "damage $(alvo 20) 1 minecraft:wither_skull by $W_"; c "damage $(alvo 20) 100 minecraft:wither"; sleep 1
confere "morto pelo efeito depois do Wither: nasce a rosa" bloco "20 120 0" minecraft:wither_rose

aldeao 30; c "damage $(alvo 30) 100 minecraft:wither"; sleep 1
confere "sem o Wither no crédito, não nasce rosa" bloco "30 120 0" minecraft:air
confere "nem cai item" nao item 30

c "gamerule mob_griefing false"; aldeao 40; c "damage $(alvo 40) 100 minecraft:wither_skull by $W_"; sleep 1
confere "com mob_griefing desligado, a rosa não nasce" bloco "40 120 0" minecraft:air
confere "e cai como item" item 40
fim
