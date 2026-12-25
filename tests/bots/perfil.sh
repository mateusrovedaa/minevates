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
confere "mostra as fases do overworld" grep -q "chunks (total)" <<< "$R"
confere "conta os chunks ativos" grep -q "chunks ativos" <<< "$R"
confere "tempo por tipo de entidade" grep -q "µs cada" <<< "$R"
confere "chunks mais caros com o jogador perto" grep -q "perto de B" <<< "$R"
confere "ticks de entidade mais lentos" grep -q "ticks de entidade mais lentos" <<< "$R"
confere "jogadores e a carga em volta" grep -q "B[0-9] em minecraft:overworld" <<< "$R"
confere "spawn natural com limites por jogador" grep -q "perto de B" <<< "$(grep -A8 "spawn natural em" <<< "$R")"
confere "lista as entidades por tipo" grep -q "Entidades na memória em minecraft:overworld" <<< "$R"
confere "grava o relatorio completo" sh -c "ls $W/logs/perfil/*.txt"
confere "grava o resumo.csv com cabecalho e linhas" sh -c "head -1 $W/logs/perfil/resumo.csv | grep -q ^data_hora && [ \$(wc -l < $W/logs/perfil/resumo.csv) -ge 2 ]"
R2=$(ESPERA=2 q "perfil ver")
confere "o /perfil ver comeca do zero depois do /perfil" grep -q "Perfil dos últimos [0-9] s" <<< "$R2"
confere "sem log de tick lento nem relatorio automatico por padrao" sh -c "! grep -qE 'tick lento em|relatório automático em' $W/server.log"
q "perfil auto 1" > /dev/null
q "perfil lento 1" > /dev/null
sleep 65
confere "relatorio automatico depois de 1 min" grep -q "relatório automático em logs/perfil" "$W/server.log"
confere "perfil lento 1 loga os ticks lentos" grep -q "tick lento em minecraft:overworld" "$W/server.log"
confere "guarda auto e lento em logs/perfil/config.txt" sh -c "grep -qx auto=1 $W/logs/perfil/config.txt && grep -qx lento=1 $W/logs/perfil/config.txt"
# religa na mesma pasta: o config volta; depois desliga os dois
echo stop >&3; wait "$SP" 2>/dev/null
"$PUMPKIN_BIN" < console.in > server2.log 2>&1 &
SP=$!
for _ in $(seq 120); do grep -q "Server is now running" server2.log && break; sleep 1; done
sleep 5
confere "depois de reiniciar auto e lento continuam ligados" grep -q "relatório automático: 1 min, log de tick lento: 1 ms" server2.log
q "perfil lento 0" > /dev/null; q "perfil auto 0" > /dev/null
N=$(grep -c "tick lento em" server2.log); sleep 5
confere "perfil lento 0 para o log" test "$(grep -c 'tick lento em' server2.log)" -le "$((N + 1))"
confere "config desligado guardado" sh -c "grep -qx auto=0 $W/logs/perfil/config.txt && grep -qx lento=0 $W/logs/perfil/config.txt"
fim
