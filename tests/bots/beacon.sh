#!/bin/bash
# Beacon (patch 0033, issue #44): a tela abre com os niveis da piramide, o efeito escolhido pega
# e custa 1 barra, e a barra que ficou na tela nao se perde ao fechar: como no jogo oficial (26.4) ela
# e jogada no chao, de onde o jogador pode pegar de volta.
source "$(dirname "$0")/lib.sh"
servidor
# Janela do beacon: 0 e o pagamento, 28 e o primeiro lugar da barra de itens. Velocidade e o efeito 0.
bot Zed "wait 18; place 2 120 0; wait 2; click 28; wait 1; click 0; wait 1; beacon 0 0; wait 1; closewin; wait 12; place 2 120 0; wait 2; click 28; wait 1; click 0; wait 1; closewin; wait 20; quit"
c "tp Zed 0.5 120 0.5"; c "gamemode survival Zed"; sleep 2
c "fill -5 115 -7 9 123 7 minecraft:air"; c "fill -2 116 -4 6 116 4 minecraft:iron_block"
c "fill -1 117 -3 5 117 3 minecraft:iron_block"; c "fill 0 118 -2 4 118 2 minecraft:iron_block"
c "fill 0 119 -1 3 119 1 minecraft:iron_block"; c "tp Zed 0.5 120 0.5"
c "setblock 2 120 0 minecraft:beacon"; c "give Zed minecraft:iron_ingot 5"
espera() { for _ in $(seq "$1"); do grep -qE "$2" "$W/Zed.log" && return 0; sleep 1; done; return 1; }
confere "a tela do beacon abre" espera 40 "^WINDOW "
confere "a tela recebe os 4 niveis da piramide" espera 5 "^DATA [0-9]+ 0 4$"
confere "a tela mostra velocidade nos dois efeitos" espera 8 "^DATA [0-9]+ 2 1$"
sleep 6
confere "o jogador ganha velocidade II" tem "data get entity Zed" "amplifier: 1b*, [^}]*minecraft:speed\|minecraft:speed[^}]*amplifier: 1"
confere "escolher o efeito custa 1 barra" tem "clear Zed minecraft:iron_ingot 0" " 4 "
janelas() { [ "$(grep -c '^WINDOW ' "$W/Zed.log")" -ge 2 ]; }
for _ in $(seq 20); do janelas && break; sleep 1; done
confere "a tela abre de novo" janelas
sleep 8
# barras no inventario mais as soltas no chao: nem perdida (3) nem duplicada (5)
barras() {
  local inv chao
  inv=$(q "clear Zed minecraft:iron_ingot 0" | grep -oE 'Found [0-9]+' | grep -oE '[0-9]+')
  chao=$(q "execute as @e[type=minecraft:item] run data get entity @s Item" | grep 'minecraft:iron_ingot' |
    grep -oE 'count: [0-9]+' | awk '{s += $2} END {print s + 0}')
  echo "  barras: ${inv:-0} no inventario, $chao no chao"
  [ $((${inv:-0} + chao)) -eq 4 ]
}
barras   # a chamada solta mostra a conta; confere cala a saida
confere "fechar sem escolher nao perde nem duplica a barra" barras
confere "o jogador nao foi desconectado" nao grep -q "^KICK" "$W/Zed.log"
fim
