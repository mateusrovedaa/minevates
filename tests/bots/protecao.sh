#!/bin/bash
# quem e de fora nao mexe no Terreno (quebrar, por, balde, bau, armor stand, barco) nem na
# regiao do spawn; fora do Terreno e no Nether nas mesmas coordenadas tudo funciona (controle).
source "$(dirname "$0")/lib.sh"
servidor regions claims
N="execute in minecraft:the_nether"
ate() { while [ $SECONDS -lt "$1" ]; do sleep 0.5; done; }
bot Alice "wait 10; cmd claim 10; wait 140; quit"
c "op Alice"; c "tp Alice 3000.5 120 3000.5"; sleep 5
c "fill 2985 119 2985 3040 119 3015 minecraft:stone"; c "fill 2985 120 2985 3040 125 3015 minecraft:air"
sleep 10; confere "Alice criou o Terreno" grep -q "Terreno criado" "$W/Alice.log"
c "tp Alice 3000.5 120 2992.5"
A="dig 3001 119 3001; wait 1; slot 0; place 3001 119 2999 1; wait 1; slot 1; useitem 0 90; wait 1; slot 3; place 3002 120 3002 1; wait 1; attack type=5; wait 1; attack type=92"
B="dig 3031 119 3001; wait 1; slot 0; place 3031 119 2999 1; wait 1; slot 1; useitem 0 90; wait 1; slot 3; place 3032 120 3002 1; wait 1; attack type=5; wait 1; attack type=92"
SECONDS=0
bot Bob "wait 20; $A; wait 14; $B; wait 14; dig 5 150 5; wait 1; slot 0; place 5 150 5 1; wait 14; dig 3000 99 3000; wait 6; quit"
c "gamemode creative Bob"; c "give Bob minecraft:dirt 8"; c "give Bob minecraft:water_bucket 1"
c "tp Bob 3001.5 120 3000.5"
c "setblock 3002 120 3002 minecraft:chest"; c "summon minecraft:armor_stand 3003.5 120 3000.5"; c "summon minecraft:oak_boat 2999.5 120 3002.5"
ate 30
confere "Terreno: Bob nao quebra" bloco "3001 119 3001" minecraft:stone
confere "Terreno: Bob nao poe bloco" nao bloco "3001 120 2999" minecraft:dirt
confere "Terreno: Bob nao despeja balde" nao bloco "3001 120 3000" minecraft:water
confere "Terreno: Bob nao abre o bau" nao grep -q WINDOW "$W/Bob.log"
confere "Terreno: armor stand continua" tem "execute if entity @e[type=minecraft:armor_stand,x=3003.5,y=120,z=3000.5,distance=..2]" "Test passed"
confere "Terreno: barco continua" tem "execute if entity @e[type=minecraft:oak_boat,x=2999.5,y=120,z=3002.5,distance=..3]" "Test passed"
c "tp Bob 3031.5 120 3000.5"
c "setblock 3032 120 3002 minecraft:chest"; c "summon minecraft:armor_stand 3033.5 120 3000.5"; c "summon minecraft:oak_boat 3029.5 120 3002.5"
ate 52
confere "fora (controle): Bob quebra" nao bloco "3031 119 3001" minecraft:stone
confere "fora (controle): Bob poe bloco" bloco "3031 120 2999" minecraft:dirt
confere "fora (controle): Bob despeja balde" bloco "3031 120 3000" minecraft:water
confere "fora (controle): Bob abre o bau" grep -q WINDOW "$W/Bob.log"
confere "fora (controle): armor stand some" nao tem "execute if entity @e[type=minecraft:armor_stand,x=3033.5,y=120,z=3000.5,distance=..2]" "Test passed"
confere "fora (controle): barco some" nao tem "execute if entity @e[type=minecraft:oak_boat,x=3029.5,y=120,z=3002.5,distance=..3]" "Test passed"
c "tp Bob 5.5 151 6.5"; sleep 4; c "setblock 5 150 5 minecraft:stone"
ate 70
confere "spawn: Bob nao quebra" bloco "5 150 5" minecraft:stone
confere "spawn: Bob nao poe bloco" nao bloco "5 151 5" minecraft:dirt
c "$N run tp Bob 3000.5 100 3001.5"; sleep 4
c "$N run fill 2998 99 2998 3002 99 3002 minecraft:dirt"; c "$N run fill 2998 100 2998 3002 103 3002 minecraft:air"
ate 90
confere "Nether nas coordenadas do Terreno: Bob quebra" tem "$N unless block 3000 99 3000 minecraft:dirt" "Test passed"
fim
