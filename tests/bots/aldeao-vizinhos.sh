#!/bin/bash
# Busca de vizinhos dos mobs (patch 0084, issue #95): o aldeao so procura itens entre os itens e
# um mob que se move so olha para as entidades em que da para bater (barco, carrinho, shulker...).
# Confere que nada mudou no jogo: o aldeao pega o pao jogado na celula dele e ve a cenoura a 3
# blocos, o que cai em cima de um shulker, de um barco ou de um carrinho fica em cima dele, e o
# que cai em cima de um aldeao atravessa (aldeao nao e solido).
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 150; quit"
c "tp Olho 0.5 125 -6.5"; sleep 3
c "fill -12 119 -4 12 119 12 minecraft:stone"; c "fill -12 120 -4 12 126 12 minecraft:air"
c "kill @e[type=!minecraft:player]"; sleep 1
# y <tag>: altura da entidade
y() { q "data get entity @e[tag=$1,limit=1] Pos" | grep -o '\[[^]]*\]' | tail -1 | tr -d '[]d' | cut -d, -f2 | tr -d ' '; }
acima() { awk -v a="$(y "$1")" -v d="$2" 'BEGIN { exit !(a != "" && a > d) }'; }
no_chao() { awk -v a="$(y "$1")" 'BEGIN { exit !(a != "" && a < 120.1) }'; }
# aldeao preso numa celula 1x1 de vidro, sem IA (nao anda), pega o pao que cai em cima dele
c "fill -1 120 -1 1 122 1 minecraft:glass"; c "setblock 0 120 0 minecraft:air"; c "setblock 0 121 0 minecraft:air"
c 'summon minecraft:villager 0.5 120 0.5 {Tags:["pega"],NoAI:1b,CanPickUpLoot:1b}'
c 'summon minecraft:item 0.5 121.2 0.5 {Item:{id:"minecraft:bread",count:3},PickupDelay:0}'
# o sensor de itens: aldeao com IA a 3 blocos de uma cenoura (ele so anda ate 4), num cercado de vidro
c "fill 6 119 4 12 123 12 minecraft:glass hollow"
c 'summon minecraft:villager 7.5 120 5.5 {Tags:["ve"],CanPickUpLoot:1b}'
c 'summon minecraft:item 7.5 120 8.5 {Item:{id:"minecraft:carrot",count:1},PickupDelay:0}'
# quedas (suporte de armadura, que cai sem IA e nao e pego pelo barco): em cima de shulker,
# barco, carrinho e aldeao
c 'summon minecraft:shulker -8.5 120 0.5 {NoAI:1b}'
c 'summon minecraft:armor_stand -8.5 123 0.5 {Tags:["sobre_shulker"]}'
c 'summon minecraft:oak_boat -5.5 120 0.5'
c 'summon minecraft:armor_stand -5.5 123 0.5 {Tags:["sobre_barco"]}'
c 'summon minecraft:minecart -2.5 120 6.5'
c 'summon minecraft:armor_stand -2.5 123 6.5 {Tags:["sobre_carrinho"]}'
c 'summon minecraft:villager -8.5 120 6.5 {NoAI:1b}'
c 'summon minecraft:armor_stand -8.5 123 6.5 {Tags:["sobre_aldeao"]}'
sleep 8
for t in sobre_shulker sobre_barco sobre_carrinho sobre_aldeao; do echo "  $t: y $(y $t)"; done
pegou() { q "data get entity @e[tag=pega,limit=1] Inventory" | grep -q "minecraft:bread"; }
confere "aldeao pega o pao que cai na celula dele" pegou
viu() { q "data get entity @e[tag=ve,limit=1] Inventory" | grep -q "minecraft:carrot"; }
foi() { for _ in $(seq 20); do viu && return; sleep 1; done; return 1; }
confere "aldeao ve a cenoura a 3 blocos, vai ate ela e pega" foi
confere "o que cai em cima do shulker fica em cima" acima sobre_shulker 120.9
confere "o que cai em cima do barco fica em cima" acima sobre_barco 120.3
confere "o que cai em cima do carrinho fica em cima" acima sobre_carrinho 120.3
confere "o que cai em cima do aldeao atravessa" no_chao sobre_aldeao
fim
