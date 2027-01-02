#!/bin/bash
# Observador ve o pistao esticar e o bloco empurrado chegar (patch 0101, issue #224).
# Um pistao "fonte" estica quando ganha um bloco de redstone. Tres observadores olham para ele,
# para onde a cabeca vai e para onde a pedra empurrada para; cada um tem atras um pistao que
# empurra uma pedra. No jogo oficial os tres disparam. Sem o patch, nenhum dispara.
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 60; quit"
c "tp Zed 0.5 125 -6.5"; c "gamemode creative Zed"; sleep 2
c "fill -12 119 -8 12 119 12 minecraft:stone"; c "fill -12 120 -8 12 126 12 minecraft:air"
# Observador colocado por setblock dispara uma vez (tambem no jogo oficial): primeiro os observadores,
# depois de um tempo os pistoes que eles acionam.
# fonte em (x,121,0) virada para leste; cabeca em x+1; pedra em x+1 vai para x+2
# A: observador em (x,122,0) olhando para baixo (a fonte); saida para cima -> pistao em (x,123,0) para cima
# B: observador em (x+1,122,0) olhando para baixo (a cabeca)
# C: observador em (x+2,122,0) olhando para baixo (onde a pedra chega)
monta() { # x obs_dx
  local x=$1 ox=$(( $1 + $2 ))
  c "setblock $ox 122 0 minecraft:observer[facing=down]"
}
monta 0 0; monta 5 1; monta 10 2
sleep 2
for x in 0 5 10; do
  c "setblock $x 121 0 minecraft:piston[facing=east]"
  [ "$x" = 10 ] && c "setblock 11 121 0 minecraft:cobblestone"
done
c "setblock 0 123 0 minecraft:piston[facing=up]"; c "setblock 0 124 0 minecraft:cobblestone"
c "setblock 6 123 0 minecraft:piston[facing=up]"; c "setblock 6 124 0 minecraft:cobblestone"
c "setblock 12 123 0 minecraft:piston[facing=up]"; c "setblock 12 124 0 minecraft:cobblestone"
sleep 2
confere "antes: nada se mexeu" bloco "0 124 0" "minecraft:cobblestone"
for x in 0 5 10; do c "setblock $((x - 1)) 121 0 minecraft:redstone_block"; done
sleep 3
confere "as fontes esticaram" bloco "1 121 0" "minecraft:piston_head"
confere "a pedra da fonte C chegou" bloco "12 121 0" "minecraft:cobblestone"
confere "A: o observador viu o pistao esticar" bloco "0 125 0" "minecraft:cobblestone"
confere "B: o observador viu a cabeca sair" bloco "6 125 0" "minecraft:cobblestone"
confere "C: o observador viu a pedra chegar" bloco "12 125 0" "minecraft:cobblestone"
fim
