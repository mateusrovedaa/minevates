#!/bin/bash
# Custo da farm de ferro e da base reais (issue #81): MUNDO=<pasta> com level.dat e as regioes
# da farm (-10718 70 -1032) e da base (-10800 75 -940) baixadas do servidor (nao vao para o repo).
# Dois bots ficam onde os jogadores ficam e o /perfil mede 60 s. PORTAO=1 abre e fecha um portao
# em cima da farm a cada 3 s, como o clique que travava o servidor 11 s (16/12).
# HORA=20000 poe a noite (no servidor os aldeoes da farm pesam a noite).
# Saida: o resumo do /perfil e o pior tick; nao confere nada, e medicao.
source "$(dirname "$0")/lib.sh"
[ -n "${MUNDO:-}" ] || { echo "falta MUNDO=<pasta do mundo real>"; exit 2; }
servidor
bot Base "wait 140; quit"
bot Farm "wait 140; quit"
sleep 4
c "gamemode spectator Base"; c "tp Base -10800 76 -940"
c "gamemode spectator Farm"; c "tp Farm -10717 74 -1033"
[ -n "${HORA:-}" ] && c "time set $HORA"
sleep 25                      # carrega os chunks e deixa os mobs acordarem
q "perfil" > /dev/null        # zera
if [ -n "${PORTAO:-}" ]; then
  for i in $(seq 18); do
    [ $((i % 2)) = 1 ] && v=true || v=false
    c "setblock -10717 73 -1033 minecraft:oak_fence_gate[open=$v]"; sleep 2.5
  done
  sleep 10
else
  sleep 60
fi
R=$(ESPERA=3 q "perfil")
echo "$R" | sed 's/^\[[^]]*\] //' | grep -E "Perfil dos|TOTAL do tick|TOTAL do mundo|entidades  |pacotes  |% ticks entidades|villager |zombie |pior tick|^  [0-9.]+ ms " | head -30
grep "tick lento" server.log | sed 's/^.*tick lento/  tick lento/' | head
fim
