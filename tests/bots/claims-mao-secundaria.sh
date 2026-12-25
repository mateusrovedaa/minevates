#!/bin/bash
# Mao secundaria (claims): enxada, balde e isqueiro na offhand respeitam o terreno dos outros como na
# mao principal, e a Pa de Terreno na offhand nao faz nada: nao abre caminho nem sai pela tecla F.
# Quem tem confianca de bau abre o bau mesmo com uma ferramenta na mao, que nao muda o bau.
source "$(dirname "$0")/lib.sh"
servidor claims

bot Alice "wait 8; cmd claim 11; wait 2; cmd containertrust Eve; wait 220; quit"
c "op Alice"; c "gamemode survival Alice"; c "tp Alice 0.5 120 0.5"
bot Eve "wait 14
; place 2 119 0 1 1; wait 1; place 2 119 2 1 1; wait 8
; useitem 0 90 1; wait 8
; place 2 119 -2 1 1; wait 8
; place 32 119 0 1 1; wait 8
; cmd claim pa; wait 1; swap; wait 2; place 32 119 2 1 1; wait 8; place 32 119 -2 1 0; wait 1; place 32 119 -2 1 1; wait 8
; place 33 120 0 1 0; wait 1; click 0 40 2; wait 8; closewin; wait 10
; place 32 119 4 1 1; cmd execute in minecraft:the_nether run tp Eve 30.5 120 0.5; wait 20
; place 3 120 4 1 0; wait 8; closewin; wait 6; place 3 120 4 1 0; wait 8; quit"
c "gamemode survival Eve"; c "tp Eve 3.5 120 0.5"
c "fill -10 119 -10 40 119 10 minecraft:dirt"; c "fill -10 120 -10 40 125 10 minecraft:air"
c "setblock 33 120 0 minecraft:chest"
# espera <n>: ate o bot ter usado n vezes; o bloco e conferido com os bots ainda ali
espera() { for _ in $(seq 60); do [ "$(grep -cE "^USED(ITEM)?" "$W/Eve.log")" -ge "$1" ] && break; sleep 0.5; done; sleep 1; }
maos() { c "item replace entity Eve weapon.offhand with $1"; }

maos minecraft:iron_hoe
confere "a Alice tem um terreno" bash -c 'for _ in $(seq 20); do grep -q "Terreno criado" "$0" && exit 0; sleep 0.5; done; exit 1' "$W/Alice.log"
espera 2; confere "enxada na offhand nao ara a terra dos outros" bloco "2 119 0" minecraft:dirt
confere "Eve foi avisada de quem e o terreno" grep -q "^BAR .*pertence a Alice" "$W/Eve.log"
maos minecraft:lava_bucket
espera 3; confere "balde na offhand nao derrama no terreno dos outros" bloco "3 120 0" minecraft:air
maos minecraft:flint_and_steel
espera 4; confere "isqueiro na offhand nao queima o terreno dos outros" bloco "2 120 -2" minecraft:air
c "tp Eve 30.5 120 0.5"; maos minecraft:iron_hoe
espera 5; confere "enxada na offhand ara em area livre" bloco "32 119 0" minecraft:farmland
maos minecraft:air; c "clear Eve"
espera 6; confere "Pa de Terreno na offhand, mao vazia: nao abre caminho" bloco "32 119 2" minecraft:dirt
c "item replace entity Eve weapon.mainhand with minecraft:iron_sword"
espera 8; confere "Pa de Terreno na offhand, espada na mao: nao abre caminho" bloco "32 119 -2" minecraft:dirt
espera 9; sleep 2; confere "tecla F no bau nao tira a Pa de Terreno da offhand" tem "clear Eve minecraft:golden_shovel 0" "Found 1 "

# A troca de mundo no mesmo instante do clique: o bloco volta no mundo do clique, e so nele
bot Nina "wait 120; quit"
c "execute in minecraft:the_nether run tp Nina 30.5 120 0.5"; c "op Eve"; sleep 1
c "execute in minecraft:the_nether run fill 26 119 -4 36 119 6 minecraft:netherrack"
c "execute in minecraft:the_nether run fill 26 120 -4 36 125 6 minecraft:air"
c "execute in minecraft:the_nether run setblock 32 119 4 minecraft:dirt_path"
confere "caminho de terra do Nether no lugar" tem "execute in minecraft:the_nether if block 32 119 4 minecraft:dirt_path" "Test passed"
espera 10; sleep 1
confere "trocar de mundo: o bloco do Nether nao muda" tem "execute in minecraft:the_nether if block 32 119 4 minecraft:dirt_path" "Test passed"
confere "trocar de mundo: a terra do clique volta a ser terra" bloco "32 119 4" minecraft:dirt

c "setblock 3 120 4 minecraft:chest"; c "execute in minecraft:overworld run tp Eve 3.5 120 2.5"
# Logo depois de trocar de mundo o servidor ainda nao acha a Eve: insiste ate o item estar na mao
segura() { for _ in $(seq 10); do tem "item replace entity Eve $1 with $2" "Replaced a slot" && return; done; return 1; }
confere "Eve esta com a enxada na offhand" segura weapon.offhand minecraft:iron_hoe
janelas() { [ "$(grep -c "^WINDOW " "$W/Eve.log")" -eq "$1" ]; }
espera 11; confere "confianca de bau: abre com a enxada na offhand" janelas 2
maos minecraft:air; confere "Eve esta com o machado na mao" segura weapon.mainhand minecraft:iron_axe
espera 12; confere "confianca de bau: abre com o machado na mao" janelas 3
fim
