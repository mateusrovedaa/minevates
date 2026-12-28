#!/bin/bash
# Papagaio nao forca o tick das entidades em serie (patch 0082, issue #95). O papagaio era sempre
# "alcance global": um so, selvagem que fosse, fazia o mundo inteiro rodar as entidades uma de cada
# vez. Agora so o domesticado com o dono longe (pode se teleportar ate ele) conta assim.
# Tambem confere que o papagaio domesticado ainda pousa no ombro do dono.
source "$(dirname "$0")/lib.sh"
servidor
bot Dono "wait 90; quit"
sleep 5
c "gamemode creative Dono"
# tres plataformas longe uma da outra (grupos de entidades separados) e o dono no meio
for x in -120 0 120; do c "fill $((x - 8)) 99 -8 $((x + 8)) 99 8 minecraft:stone"; c "fill $((x - 8)) 100 -8 $((x + 8)) 103 8 minecraft:air"; done
c "tp Dono 0.5 100 0.5"
sleep 3
for x in -120 120; do for i in 1 2 3 4 5; do c "summon minecraft:sheep $((x + i)) 100 $i"; done; done
for i in 1 2 3 4 5 6; do c "summon minecraft:parrot $((4 + i)) 100 5"; done   # selvagens
# domesticado, do Dono (UUID offline em int array), em cima dele: pousa no ombro depois de 100 ticks
c "summon minecraft:parrot 0.5 100 0.5 {Owner:[I;93826312,-764790748,-2027930702,-828787237]}"
sleep 10
q "perfil" > /dev/null
sleep 20
R=$(ESPERA=2 q "perfil ver")
echo "$R" | grep -o "% serie: entidade global [0-9]* ([^)]*)\|% serie: plano falhou/ilha dominante [0-9]* ([^)]*)\|% ticks entidades em paralelo [0-9]* ([^)]*)\|entidades globais: .*" | head -4 | sed 's/^/  /'
glob=$(grep -o "% serie: entidade global [0-9]*" <<< "$R" | head -1 | grep -o "[0-9]*$")
confere "papagaios selvagens nao forcam o tick em serie (entidade global 0, era 100)" test "${glob:-100}" -eq 0
confere "o papagaio domesticado pousou no ombro do dono" tem "data get entity Dono ShoulderEntityLeft" "parrot"
fim
