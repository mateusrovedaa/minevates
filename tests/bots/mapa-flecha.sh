#!/bin/bash
# Flecha do jogador no mapa (patch 0092, issue #166). O ícone do jogador tem 16 direções (0 = sul,
# passos de 22,5 graus). O jogo oficial (`MapItemSavedData.calculateRotation`) afasta o yaw de zero
# em 8 graus antes de converter (soma 8 se é positivo ou zero, subtrai 8 se é negativo), só para
# arredondar. O Pumpkin somava 8 passos depois de converter, o que dava meia volta: olhando para o
# norte, a flecha apontava para o sul.
source "$(dirname "$0")/lib.sh"
servidor

# flecha <bot> <yaw>: o bot olha para o yaw, usa um mapa vazio e segura o mapa novo; devolve a
# direção do primeiro ícone (o do jogador) no último pacote do mapa que chegou
flecha() {
  bot "$1" "wait 4; look $2 0; wait 1; slot 0; useitem $2 0; wait 6; quit"
  local pid=$!
  # sobrevivência: no criativo o mapa vazio fica na mão e o mapa novo vai para outro slot
  c "tp $1 0.5 120 0.5"; c "gamemode survival $1"; c "clear $1"; c "give $1 minecraft:map 1"
  wait "$pid" 2>/dev/null || true
  grep -E '^MAP [0-9]+ icons=.* rots=\[' "$W/$1.log" | tail -n 1 | sed -E 's/.* rots=\[([0-9]+).*/\1/'
}

c "fill -2 119 -2 3 119 2 minecraft:stone"
confere "olhando para o sul (yaw 0) a flecha é 0" test "$(flecha Sul 0)" = 0
confere "olhando para o oeste (yaw 90) a flecha é 4" test "$(flecha Oeste 90)" = 4
confere "olhando para o norte (yaw 180) a flecha é 8" test "$(flecha Norte 180)" = 8
confere "olhando para o leste (yaw -90) a flecha é 12" test "$(flecha Leste -90)" = 12
confere "olhando para o nordeste (yaw -135) a flecha é 10" test "$(flecha Nordeste -135)" = 10
fim
