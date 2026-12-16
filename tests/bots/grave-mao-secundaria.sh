#!/bin/bash
# Tumulo com a mao secundaria (relato do LIPEbanana, 15/12/2026): quem morre com uma picareta
# encantada e gasta na offhand e itens no inventario tem tudo no tumulo (nada no chao), recebe
# tudo de volta ao abrir (a picareta na offhand) e continua com ela depois de sair e voltar.
source "$(dirname "$0")/lib.sh"
servidor graves
PIC='minecraft:netherite_pickaxe[damage=300,enchantments={efficiency:5,unbreaking:3}]'
bot Lipe "wait 14; respawn; wait 3; cmd grave abrir; wait 6; quit"
c "gamemode survival Lipe"; c "tp Lipe 0.5 100 0.5"; c "fill -2 99 -2 2 99 2 minecraft:stone"
c "give Lipe minecraft:dirt 5"; c "give Lipe minecraft:diamond_sword"
c "item replace entity Lipe weapon.offhand with $PIC"
confere "picareta na offhand antes de morrer" tem "clear Lipe minecraft:netherite_pickaxe 0" "Found 1 "
# item solto perto de onde ele morre (o mundo novo tem itens de mobs longe dali)
PERTO="@e[type=minecraft:item,x=-4,y=95,z=-4,dx=8,dy=10,dz=8]"
confere "nenhum item no chao antes" nao tem "execute if entity $PERTO" "Test passed"
sleep 2; c "kill Lipe"; sleep 2
confere "tumulo guarda a offhand (slot 104)" grep -q '"slot": 104' plugins/data/graves/graves.json
confere "tumulo guarda a picareta com encantamento e dano" grep -q '"netherite_pickaxe|' plugins/data/graves/graves.json
confere "nada caiu no chao" nao tem "execute if entity $PERTO" "Test passed"
confere "picareta nao esta mais no jogador morto" tem "clear Lipe minecraft:netherite_pickaxe 0" "No items were found"
sleep 6
confere "picareta voltou (contada no inventario)" tem "clear Lipe minecraft:netherite_pickaxe 0" "Found 1 "
confere "terra voltou" tem "clear Lipe minecraft:dirt 0" "Found 5 "
confere "cliente viu a picareta de volta na offhand (slot 45)" grep -q "SLOT 0 0 45 count=1" "$W/Lipe.log"
confere "tumulo esvaziado" grep -q '"graves": \[\]' plugins/data/graves/graves.json
sleep 6
# sai e volta: a offhand foi salva com o jogador
mv "$W/Lipe.log" "$W/Lipe-1.log"
bot Lipe "wait 6; quit"
sleep 3
confere "depois de sair e voltar, a picareta continua" tem "clear Lipe minecraft:netherite_pickaxe 0" "Found 1 "
sleep 4
fim
