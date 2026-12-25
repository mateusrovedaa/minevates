#!/bin/bash
# /ranking kills e mortes (basics): Arqueiro mata Alvo com arco e flecha, conferindo
# /ranking mortes e /ranking kills. Falha no basics sem rastreamento de projeteis
# (plugins-patch/basics-0.10.1-minevates.wasm da main) e passa com o basics.wasm reconstruido.
source "$(dirname "$0")/lib.sh"
servidor basics
TIROS=$(for i in $(seq 1 6); do printf 'shoot 0 0 1.1; wait 0.5; '; done)
bot Alvo "wait 40; quit"
bot Arqueiro "wait 12; slot 0; $TIROS wait 5; quit"
for b in Alvo Arqueiro; do c "gamemode survival $b"; done
c "fill -3 119 -2 3 119 6 minecraft:stone"; c "fill -3 120 -2 3 124 6 minecraft:air"
c "fill -2 120 4 2 123 4 minecraft:stone"
c "tp Arqueiro 0.5 120 0.5"; c "tp Alvo 0.5 120 3.5"
c "give Arqueiro minecraft:bow"; c "give Arqueiro minecraft:arrow 16"
for _ in $(seq 40); do grep -q "death\.attack\.arrow" "$W/Alvo.log" 2>/dev/null && break; sleep 1; done
sleep 1
confere "Alvo morreu pelas flechas" grep -q "death\.attack\.arrow" "$W/Alvo.log"
confere "/ranking mortes tem Alvo com 1" tem "ranking mortes" "1. Alvo .*1"
confere "/ranking kills tem Arqueiro com 1" tem "ranking kills" "1. Arqueiro .*1"
fim
