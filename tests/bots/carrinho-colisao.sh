#!/bin/bash
# Carrinhos se empurram (vanilla AbstractMinecart.push): dois encostados se afastam, no trilho e
# fora dele, e um carrinho andando no trilho, vazio ou com jogador, empurra o parado na frente.
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 120; quit"
c "tp Olho 0.5 121 -6.5"; sleep 3
c "fill -12 119 -4 12 119 10 minecraft:stone"; c "fill -12 120 -4 12 124 10 minecraft:air"
for z in -2 0 3 8; do c "fill -10 120 $z 10 120 $z minecraft:rail[shape=east_west]"; done
# pos <tag> <eixo 1-3>: coordenada do carrinho
pos() { q "data get entity @e[tag=$1,limit=1] Pos" | grep -o '\[[^]]*\]' | tail -1 | tr -d '[]d' | cut -d, -f"$2" | tr -d ' '; }
longe() { awk -v a="$(pos "$1" "$3")" -v b="$(pos "$2" "$3")" -v d="$4" 'BEGIN { exit !(a != "" && b != "" && (b - a > d || a - b > d)) }'; }
andou() { awk -v a="$(pos "$1" 1)" -v d="$2" 'BEGIN { exit !(a != "" && a > d) }'; }
c 'summon minecraft:minecart 0.5 120 6.5 {Tags:["f1"]}'; c 'summon minecraft:minecart 0.8 120 6.5 {Tags:["f2"]}'
c 'summon minecraft:minecart -2.5 120 0.5 {Tags:["t1"]}'; c 'summon minecraft:minecart -2.2 120 0.5 {Tags:["t2"]}'
c 'summon minecraft:minecart 4.5 120 0.5 {Tags:["s1"]}'; c 'summon minecraft:minecart 4.5 120 3.5 {Tags:["s2"]}'
sleep 3
c 'summon minecraft:minecart -9.5 120 0.5 {Tags:["v1"],Motion:[0.6d,0d,0d]}'
c 'summon minecraft:minecart -9.5 120 3.5 {Tags:["v2"]}'; c "ride Olho mount @e[tag=v2,limit=1]"
c 'data merge entity @e[tag=v2,limit=1] {Motion:[0.6d,0d,0d]}'
c 'summon minecraft:minecart 1.5 120 -1.5 {Tags:["p1"]}'
c 'summon minecraft:minecart -8.5 120 8.5 {Tags:["h1"],Motion:[0.5d,0d,0d]}'; c 'summon minecraft:minecart 8.5 120 8.5 {Tags:["h2"],Motion:[-0.5d,0d,0d]}'
bot Pe "wait 10; $(for i in $(seq 30); do printf 'move 0.15 0 0; wait 0.1; '; done) wait 90; quit"
c "tp Pe -1.5 120 -1.5"
sleep 12
for t in f1 f2 t1 t2 s1 v1 s2 v2 p1 h1 h2; do echo "  $t: $(pos $t 1) $(pos $t 3)"; done
confere "fora do trilho, os encostados se afastam" longe f1 f2 1 0.6
confere "no trilho, os encostados se afastam" longe t1 t2 1 0.6
confere "carrinho vazio andando empurra o parado" andou s1 5.5
confere "carrinho com jogador andando empurra o parado" andou s2 5.5
confere "jogador andando empurra o carrinho parado" andou p1 2.5
frente() { awk -v a="$(pos h1 1)" -v b="$(pos h2 1)" 'BEGIN { exit !(a != "" && b != "" && a < b) }'; }
confere "de frente, um nao atravessa o outro" frente
fim
