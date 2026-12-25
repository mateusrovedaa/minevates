#!/bin/bash
# Cama (patch 0027): sair do jogo ou teleportar dormindo desocupa a cama; antes ela ficava
# "ocupada" para sempre e so voltava quebrando e colocando de novo.
source "$(dirname "$0")/lib.sh"
servidor
c "gamerule advance_time false"; c "time set 18000"
bot Dorme "wait 12; use 2 120 0; wait 6; quit"
bot Tp "wait 12; use 2 120 4; wait 12; quit"
bot Olho "wait 40; quit"   # fica online: sem ninguem perto o chunk descarrega e o bloco le como ar
for b in Dorme Tp; do c "gamemode survival $b"; c "clear $b"; done
c "fill -4 119 -4 6 119 8 minecraft:stone"; c "fill -4 120 -4 6 123 8 minecraft:air"
c "tp Dorme 0.5 120 0.5"; c "tp Tp 0.5 120 4.5"; c "tp Olho -3.5 120 -3.5"
c "setblock 2 120 0 minecraft:red_bed[part=foot,facing=east]"; c "setblock 3 120 0 minecraft:red_bed[part=head,facing=east]"
c "setblock 2 120 4 minecraft:red_bed[part=foot,facing=east]"; c "setblock 3 120 4 minecraft:red_bed[part=head,facing=east]"
sleep 7
confere "controle: deitado, a cama fica ocupada" bloco "3 120 0" "minecraft:red_bed[occupied=true]"
confere "controle: o outro tambem deitou" bloco "3 120 4" "minecraft:red_bed[occupied=true]"
c "tp Tp 0.5 120 7.5"; sleep 1
confere "teleportado dormindo, a cama desocupa" bloco "3 120 4" "minecraft:red_bed[occupied=false]"
sleep 6
confere "saiu do jogo dormindo, a cama desocupa" bloco "3 120 0" "minecraft:red_bed[occupied=false]"
fim
