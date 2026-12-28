#!/bin/bash
# Cama (patch 0063, issue #106): quem olha ve o jogador deitado na cama e, ao levantar, ao lado
# dela. Antes o servidor mudava a posicao de quem deitava sem avisar ninguem: os outros viam o
# jogador deitado no chao e depois dentro do chao, ate alguem sair e entrar.
source "$(dirname "$0")/lib.sh"
servidor
c "gamerule doDaylightCycle false"; c "time set 18000"
bot Dorme "wait 12; use 3 120 0; wait 6; leavebed; wait 20; quit"
MCBOT_META=1 bot Olho "wait 50; quit"
sleep 3
for b in Dorme Olho; do c "gamemode survival $b"; c "clear $b"; done
c "fill -4 119 -4 8 119 8 minecraft:stone"; c "fill -4 120 -4 8 123 8 minecraft:air"
c "tp Dorme 0.5 120 0.5"; c "tp Olho 0.5 120 5.5"
c "setblock 2 120 0 minecraft:red_bed[part=foot,facing=east]"; c "setblock 3 120 0 minecraft:red_bed[part=head,facing=east]"
espera() { for _ in $(seq 40); do "$@" && return 0; sleep 0.5; done; return 1; }
confere "controle: deitado, a cama fica ocupada" espera bloco "3 120 0" "minecraft:red_bed[occupied=true]"
# O Olho recebe a posicao absoluta do Dorme na cabeceira (3.5, 120.6875, 0.5)
confere "quem olha recebe o jogador na cama" espera grep -q "^SYNC [0-9]* 3.500 120.68[78] 0.500" "$W/Olho.log"
confere "levantou: a cama desocupa" espera bloco "3 120 0" "minecraft:red_bed[occupied=false]"
# Levanta num bloco livre ao lado da cama (x 2 ou 3, z -1 ou 1), nao no meio dela
confere "levanta ao lado da cama, e quem olha recebe essa posicao" espera grep -Eq "^SYNC [0-9]+ [23].500 120.[0-9]+ (-0|1).500" "$W/Olho.log"
fim
