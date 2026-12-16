#!/bin/bash
# /perfil (patch 0041): tempo de cada fase do tick desde o /perfil anterior, por mundo, e os
# tipos de entidade mais numerosos. Seis bots espalhados em terreno novo, como na #81.
# SIM=6 bash perfil.sh mede com outra simulation_distance (padrao: a do server/pumpkin.toml);
# PLUGINS="claims eventos" carrega esses plugins (padrao: nenhum).
[ -n "${SIM:-}" ] && AJUSTE="s/^simulation_distance = .*/simulation_distance = $SIM/"
source "$(dirname "$0")/lib.sh"
servidor ${PLUGINS:-}
P=("0 150 0" "1500 150 0" "-1500 150 0" "0 150 1500" "0 150 -1500" "1500 150 1500")
for i in 0 1 2 3 4 5; do bot "B$i" "wait 400; quit"; done
sleep 6
for i in 0 1 2 3 4 5; do c "gamemode creative B$i"; c "tp B$i ${P[$i]}"; done
sleep 60                      # gerar e assentar o terreno em volta de cada um
q "perfil" > /dev/null        # zera: mede so o que vem depois
sleep 30
R=$(ESPERA=2 q "perfil")
echo "$R" | sed 's/^\[[^]]*\] //' | grep -v "^$"
confere "mostra o total do tick" grep -q "TOTAL do tick" <<< "$R"
confere "mostra as fases do overworld" grep -q "chunks: random ticks" <<< "$R"
confere "conta os chunks ativos" grep -q "chunks ativos" <<< "$R"
confere "lista as entidades por tipo" grep -q "Entidades em minecraft:overworld" <<< "$R"
R2=$(ESPERA=2 q "perfil")
confere "o segundo /perfil comeca do zero" grep -q "Perfil dos últimos [0-9] s" <<< "$R2"
fim
