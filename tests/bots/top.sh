#!/bin/bash
# /ranking (basics): blocos quebrados, mortes (qualquer causa) e abates de jogador (o ultimo
# golpe PvP nos 15 s antes da morte). WASM_DIR deve apontar para o basics novo.
source "$(dirname "$0")/lib.sh"
servidor basics
ATAQUES=$(for i in $(seq 1 15); do printf 'attack type=161; wait 1; '; done)
bot Alvo "wait 60; quit"
bot Matador "wait 10; $ATAQUES wait 2; quit"
for b in Alvo Matador; do c "gamemode survival $b"; done
c "tp Matador 0.5 120 0.5"; c "tp Alvo 1.5 120 0.5"
c "fill -4 119 -4 6 119 4 minecraft:stone"; c "fill -4 120 -4 6 124 4 minecraft:air"
c "give Matador minecraft:netherite_sword"
sleep 28
# o Cavador so entra depois: com ele no servidor, `type=161` podia ser ele em vez do Alvo
bot Cavador "wait 10; dig 1 119 2 1; wait 1; dig 2 119 2 1; wait 1; dig 3 119 2 1; wait 30; quit"
c "gamemode survival Cavador"; c "tp Cavador 2.5 120 3.5"; c "give Cavador minecraft:diamond_pickaxe"
sleep 18
c "kill Cavador"; sleep 1
confere "/ranking blocos tem Cavador com 3" tem "ranking blocos" "1. Cavador .*3"
confere "/ranking mortes tem Alvo" tem "ranking mortes" "Alvo"
confere "/ranking mortes tem Cavador" tem "ranking mortes" "Cavador"
confere "/ranking kills tem Matador com 1" tem "ranking kills" "1. Matador .*1"
confere "/ranking sem argumento mostra o menu" tem "ranking" "ranking horas"
fim
