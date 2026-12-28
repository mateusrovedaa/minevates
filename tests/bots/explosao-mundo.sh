#!/bin/bash
# Explosao, pistao e mundo (patch 0066 + regions/claims, issue #89): os eventos de explosao e de
# pistao nao diziam o mundo, e o regions e o claims protegiam a area nas mesmas coordenadas em
# todos os mundos. A regiao do spawn do overworld (-36..36) barrava explosoes no End perto de 0,0
# (o End Crystal nao explodia) e um Terreno do overworld barrava TNT e pistao no Nether.
# Agora so conta a regiao ou o Terreno do mundo do evento; no overworld nada muda.
# Com o binario sem o 0066 (ou o wasm antigo) as checagens do End e do Nether falham.
source "$(dirname "$0")/lib.sh"
servidor regions claims
N="execute in minecraft:the_nether"; E="execute in minecraft:the_end"

# Terreno da Alice no overworld em 3000, 3000 (10 x 10 em volta dela)
bot Alice "wait 10; cmd claim 10; wait 200; quit"
c "op Alice"; c "tp Alice 3000.5 120 3000.5"; sleep 5
c "fill 2985 119 2985 3020 119 3015 minecraft:stone"; c "fill 2985 120 2985 3020 125 3015 minecraft:air"
sleep 10; confere "a Alice criou o Terreno no overworld" grep -q "Terreno criado" "$W/Alice.log"
c "gamemode creative Alice"; c "tp Alice 3000.5 120 2980.5"

# Bob no Nether, Cid no End, para os chunks estarem carregados
bot Bob "wait 200; quit"; bot Cid "wait 200; quit"; sleep 3
c "gamemode creative Bob"; c "gamemode creative Cid"
c "$N run tp Bob 3000.5 100 2980.5"; c "$E run tp Cid 0.5 100 -15.5"; sleep 8

# TNT: Nether e End (devem quebrar), overworld no Terreno (nao quebra)
c "$N run fill 2995 99 2995 3005 99 3005 minecraft:dirt"; c "$N run fill 2995 100 2995 3005 104 3005 minecraft:air"
c "$E run fill -5 99 -5 5 99 5 minecraft:dirt"; c "$E run fill -5 100 -5 5 104 5 minecraft:air"
c "$E run summon minecraft:end_crystal 2.5 100 0.5"
c "$N run summon minecraft:tnt 3000.5 100 3000.5"
c "$E run summon minecraft:tnt 0.5 100 0.5"
c "summon minecraft:tnt 3000.5 120 3000.5"
sleep 7
confere "TNT no Nether, nas coordenadas do Terreno do overworld, quebra blocos" tem "$N unless block 3000 99 3000 minecraft:dirt" "Test passed"
confere "TNT no End perto de 0,0 (fora da regiao do spawn do overworld) quebra blocos" tem "$E unless block 0 99 0 minecraft:dirt" "Test passed"
confere "o End Crystal atingido explode" tem "$E unless entity @e[type=minecraft:end_crystal,x=2.5,y=100,z=0.5,distance=..3]" "Test passed"
confere "TNT dentro do Terreno no overworld continua sem quebrar" bloco "3000 119 3000" minecraft:stone

# Pistao a 3 blocos do Terreno: empurra no Nether, barrado no overworld
c "$N run setblock 3013 100 3000 minecraft:piston[facing=east]"; c "$N run setblock 3014 100 3000 minecraft:dirt"
c "$N run setblock 3013 101 3000 minecraft:redstone_block"
c "setblock 3013 120 3000 minecraft:piston[facing=east]"; c "setblock 3014 120 3000 minecraft:dirt"
c "setblock 3013 121 3000 minecraft:redstone_block"
sleep 3
confere "pistao no Nether, ao lado das coordenadas do Terreno, empurra" tem "$N if block 3015 100 3000 minecraft:dirt" "Test passed"
confere "pistao no overworld, ao lado do Terreno, continua barrado" bloco "3014 120 3000" minecraft:dirt

# Spawn do overworld: a regiao continua barrando a explosao
c "tp Alice 10.5 150 0.5"; sleep 5
c "fill -5 149 15 5 149 25 minecraft:dirt"; c "fill -5 150 15 5 154 25 minecraft:air"
c "summon minecraft:tnt 0.5 150 20.5"; sleep 7
confere "TNT no spawn do overworld continua sem quebrar" bloco "0 149 20" minecraft:dirt
fim
