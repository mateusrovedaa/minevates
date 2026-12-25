#!/bin/bash
# Comer e trocar de item no meio (patch 0089). O jogador segura o botao direito com pao na mao e,
# antes de terminar de comer, passa para a picareta. No jogo oficial a comida para quando a mao
# nao tem mais o item em uso. O Pumpkin seguia comendo e, no fim, gastava o item da mao: a
# picareta (ou machado, barra de ferro...) sumia e o jogador ganhava a fome do pao.
source "$(dirname "$0")/lib.sh"
servidor
bot Come "wait 6; slot 0; useitem; wait 0.5; slot 1; wait 3; slot 2; wait 1; slot 2; useitem; wait 30; quit"
c "gamemode survival Come"; c "clear Come"
c "item replace entity Come hotbar.0 with minecraft:bread 4"
c "item replace entity Come hotbar.1 with minecraft:iron_pickaxe 1"
c "item replace entity Come hotbar.2 with minecraft:bread 4"
c "effect give Come minecraft:hunger 2 255"   # fome baixa, para poder comer
sleep 12
confere "a picareta continua no inventario" tem "clear Come minecraft:iron_pickaxe 0" "Found 1 "
confere "comer ate o fim gasta 1 pao, so o do slot 3 (7 de 8)" tem "clear Come minecraft:bread 0" "Found 7 "
fim
