#!/bin/bash
# Receita fantasma (patch 0093, issue #181). Clicar numa receita do livro sem ter todos os
# ingredientes: no jogo oficial (`ServerPlaceRecipe.tryPlaceRecipe`) a grade fica vazia e o servidor
# manda a receita fantasma, que mostra todos os ingredientes (os que faltam em vermelho). O Pumpkin
# punha na grade só os ingredientes que o jogador tinha e nunca mandava a receita fantasma.
# A receita é a da tocha (carvão em cima, graveto embaixo): número 1065 no livro de receitas da 26.3.
source "$(dirname "$0")/lib.sh"
TOCHA=${TOCHA:-1065}
servidor

# Falta: só o graveto. A grade fica vazia, o graveto fica no inventário e chega a receita fantasma.
bot Falta "wait 6; recipe $TOCHA; wait 15; quit"
c "tp Falta 0.5 120 0.5"; c "gamemode survival Falta"; c "clear Falta"
c "give Falta minecraft:stick 1"
# Tem: graveto e carvão. A receita vai para a grade (carvão no slot 1, graveto no 3), sem fantasma.
bot Tem "wait 6; recipe $TOCHA; wait 15; quit"
c "tp Tem 0.5 120 0.5"; c "gamemode survival Tem"; c "clear Tem"
c "give Tem minecraft:stick 1"; c "give Tem minecraft:coal 1"
sleep 8

confere "sem o carvão, o graveto continua no inventário" tem "clear Falta minecraft:stick 0" "Found 1 "
confere "sem o carvão, nada vai para a grade" nao grep -qE '^SLOT 0 [0-9]+ [1-4] count=[1-9]' "$W/Falta.log"
confere "sem o carvão, chega a receita fantasma da tocha (formato 1x2)" grep -q '^GHOST 0 1 1x2' "$W/Falta.log"
confere "com tudo, o carvão vai para o slot 1 da grade" grep -qE '^SLOT 0 [0-9]+ 1 count=1' "$W/Tem.log"
confere "com tudo, o graveto vai para o slot 3 da grade" grep -qE '^SLOT 0 [0-9]+ 3 count=1' "$W/Tem.log"
confere "com tudo, não chega receita fantasma" nao grep -q '^GHOST' "$W/Tem.log"
fim
