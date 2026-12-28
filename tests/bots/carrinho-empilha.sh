#!/bin/bash
# Carrinho e solido para as outras entidades (issue #153), como no jogo original: o que cai sobre
# outro fica em cima, tambem quando os trilhos sao quebrados (o caso da issue: um carrinho no trilho
# de cima, outro no de baixo; quebrados os trilhos, o de cima cai sobre o de baixo). Os carrinhos ainda se empurram: tests/bots/carrinho-colisao.sh.
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 60; quit"
c "tp Olho 0.5 121 -6.5"; sleep 3
c "fill -6 119 -4 10 119 6 minecraft:stone"; c "fill -6 120 -4 10 126 6 minecraft:air"
c "setblock 4 120 0 minecraft:rail"; c "setblock 4 121 0 minecraft:stone"; c "setblock 4 122 0 minecraft:rail"
# y <tag>: altura do pe da entidade
y() { q "data get entity @e[tag=$1,limit=1] Pos" | grep -o '\[[^]]*\]' | tail -1 | tr -d '[]d' | cut -d, -f2 | tr -d ' '; }
# acima <de cima> <de baixo> <minimo>: o de cima esta pelo menos <minimo> acima do de baixo
acima() { awk -v a="$(y "$1")" -v b="$(y "$2")" -v d="$3" 'BEGIN { exit !(a != "" && b != "" && a - b >= d) }'; }
c 'summon minecraft:minecart 0.5 120 0.5 {Tags:["a1"]}'; c 'summon minecraft:minecart 0.5 123 0.5 {Tags:["a2"]}'
c 'summon minecraft:minecart 4.5 120 0.5 {Tags:["b1"]}'; c 'summon minecraft:minecart 4.5 122 0.5 {Tags:["b2"]}'
sleep 4
c "setblock 4 120 0 minecraft:air"; sleep 1; c "setblock 4 122 0 minecraft:air"; c "setblock 4 121 0 minecraft:air"
sleep 4
for t in a1 a2 b1 b2; do echo "  $t: y=$(y $t)"; done
confere "fora do trilho, o carrinho que cai fica em cima do outro" acima a2 a1 0.5
confere "trilhos quebrados: o carrinho de cima cai e fica em cima do de baixo" acima b2 b1 0.5
fim
