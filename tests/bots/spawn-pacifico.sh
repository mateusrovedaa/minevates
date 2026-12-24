#!/bin/bash
# Spawn de bicho pacifico: depois de o jogador passar por lugares distantes e voltar, e de os bichos
# em volta serem mortos, nasce bicho novo perto dele. Nao exercita mais o patch 0031 (limite que
# contava bicho parado longe), que foi descartado: na master nao sobra entidade parada longe (o
# numero entre parenteses da 0), mesmo com o descarregamento desligado pelo CONFIG.
CONFIG=${CONFIG-"unload_entities_outside_view = false"}
source "$(dirname "$0")/lib.sh"
servidor
conta() { q "execute if entity $1" | grep -o 'Count: [0-9]*' | grep -o '[0-9]*' || echo 0; }
pacificos() { local n=0 t; for t in cow sheep pig chicken rabbit horse donkey goat llama; do
  n=$((n + $(conta "@e[x=0,y=64,z=0,distance=..128,type=$t]"))); done; echo $n; }
bot Ex "wait 600; quit"
sleep 8; c "gamemode creative Ex"; c "gamerule advance_time false"; c "time set day"
for p in "2000 150 1000" "-3000 150 2500" "4000 150 -4000" "-5000 150 -1000"; do c "tp Ex $p"; sleep 12; done
c "tp Ex 0 200 0"; sleep 8
echo "  ($(conta '@e[x=0,y=64,z=0,distance=600..]') entidades paradas longe)"
c "kill @e[x=0,y=64,z=0,distance=..200,type=!player]"; sleep 2
# o spawn de pacificos roda a cada 400 ticks (20 s, mais com a maquina ocupada): ate 6 min de relogio
# (cada contagem sao 9 consultas ao console, por isso o prazo e em segundos e nao em voltas)
nasce() { local ate=$((SECONDS + 360)); while [ $SECONDS -lt $ate ]; do [ "$(pacificos)" -gt 0 ] && return; sleep 5; done; return 1; }
confere "bicho pacifico nasce perto do jogador" nasce
echo "  ($(pacificos) pacificos perto do jogador)"
fim
