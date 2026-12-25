#!/bin/bash
# Terreno no spawn: o /claim criar, o /claim max, a pa do /claim pa e o redimensionar (o mesmo teste, regions_allow)
# nao criam Terreno que encoste numa regiao do servidor onde construir e proibido (spawn, entorno, arena). Um /claim
# tinha criado um no meio do spawn, e ele travava um presente de Natal e as portas e botoes dali para todo mundo.
source "$(dirname "$0")/lib.sh"
servidor regions claims
bot Ana "wait 8; cmd claim criar; wait 3; quit"
bot Bia "wait 8; cmd claim criar; wait 3; quit"
bot Caio "wait 8; cmd claim criar; wait 3; quit"
bot Davi "wait 8; cmd claim max; wait 2; cmd claim confirmar; wait 3; quit"
# Eva marca perto da arena (x 270 a 330, z -330 a -270), embaixo dela: o clique e fora da regiao, e so o Terreno encosta
bot Eva "wait 12; cmd claim pa; wait 2; place 262 119 -300; wait 1; cmd tp Eva 272.5 120 -290.5; wait 2; place 273 119 -289; wait 2; cmd tp Eva 251.5 120 -298.5; wait 2; place 250 119 -300; wait 1; cmd tp Eva 260.5 120 -290.5; wait 2; place 261 119 -289; wait 2; place 261 119 -289; wait 1; cmd tp Eva 271.5 120 -290.5; wait 2; place 272 119 -289; wait 3; cmd claim lista; wait 2; quit"
c "tp Ana -2.5 71 10.5"; c "tp Bia 200.5 71 200.5"; c "tp Caio 40.5 71 0.5"   # Caio: x 35 a 45, encosta no entorno (ate 36)
c "tp Davi 50.5 71 0.5"; c "op Eva"; c "tp Eva 263.5 120 -298.5"
sleep 1.5; c "fill 245 119 -305 280 119 -285 minecraft:stone"; c "fill 245 120 -305 280 123 -285 minecraft:air"
sleep 14
confere "o /claim criar no spawn e recusado" grep -q "area protegida do servidor" Ana.log
confere "o /claim criar longe do spawn cria o Terreno" grep -q "Terreno criado" Bia.log
confere "o /claim criar que so encosta no entorno do spawn e recusado" grep -q "area protegida do servidor" Caio.log
confere "o spawn ficou sem Terreno" nao grep -q "Terreno criado" Ana.log
confere "o /claim max perto do spawn diz o motivo" grep -q "area protegida do servidor" Davi.log
confere "e nao deixa previa para confirmar" grep -q "Nada para confirmar" Davi.log
for _ in $(seq 40); do grep -q "Eva left" server.log && break; sleep 1; done
grep '^CHAT' Eva.log | grep -n "" > eva.txt
confere "a pa nao cria Terreno que encosta na arena" test "$(grep -m1 -n 'area protegida do servidor' eva.txt | cut -d: -f1)" -lt "$(grep -m1 -n 'Terreno criado' eva.txt | cut -d: -f1)"
confere "a pa cria ao lado da arena" test "$(grep -c 'Terreno criado' eva.txt)" -eq 1
confere "e nao aumenta ate encostar nela" test "$(grep -c 'area protegida do servidor' eva.txt)" -eq 2
confere "o Terreno nao mudou de tamanho" nao grep -q "Terreno redimensionado" eva.txt
fim
