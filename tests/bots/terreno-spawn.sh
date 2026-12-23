#!/bin/bash
# Terreno no spawn: o /claim, a pa de ouro e o redimensionar (o mesmo teste, regions_allow) nao criam Terreno que encoste numa regiao do servidor
# onde construir e proibido (spawn, entorno, arena). Um /claim tinha criado um no meio do spawn, e
# ele travava um presente de Natal e as portas e botoes dali para todo mundo.
source "$(dirname "$0")/lib.sh"
servidor regions claims
bot Ana "wait 8; cmd claim; wait 3; quit"
bot Bia "wait 8; cmd claim; wait 3; quit"
bot Caio "wait 8; cmd claim; wait 3; quit"
c "tp Ana -2.5 71 10.5"; c "tp Bia 200.5 71 200.5"; c "tp Caio 40.5 71 0.5"   # Caio: x 35 a 45, encosta no entorno (ate 36)
sleep 14
confere "o /claim no spawn e recusado" grep -q "area protegida do servidor" Ana.log
confere "o /claim longe do spawn cria o Terreno" grep -q "Terreno criado" Bia.log
confere "o /claim que so encosta no entorno do spawn e recusado" grep -q "area protegida do servidor" Caio.log
confere "o spawn ficou sem Terreno" nao grep -q "Terreno criado" Ana.log
fim
