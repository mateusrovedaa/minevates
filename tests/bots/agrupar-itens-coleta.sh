#!/bin/bash
# Grupos de itens no chao (patch 0049, PR #62) sendo pegos e guardados, sem perder nem duplicar item.
# Um grupo e uma entidade de item com uma pilha a vista e o resto em MinevatesGroupExtra; aqui
# eles nascem prontos com summon. Cada caso confere o total: o que foi pego + o que sobrou no
# chao = o que tinha.
#   jogador pega um grupo maior que o inventario: enche o inventario, o resto fica no chao;
#   funil puxa de um grupo: enche os 5 slots, o resto fica no chao;
#   zumbi (CanPickUpLoot) pega de um grupo: o que ele pegou + o resto = o total;
#   grupo longe do jogador: o chunk descarrega e recarrega, e o servidor reinicia, com o mesmo total.
source "$(dirname "$0")/lib.sh"
CONFIG="group_dropped_items = true" servidor

# total <x> <z>: soma de terra no chao numa area de 8x8 em volta (pilha a vista + MinevatesGroupExtra)
total() {
  ESPERA=1 q "execute as @e[type=minecraft:item,x=$(($1 - 4)),y=110,z=$(($2 - 4)),dx=8,dy=20,dz=8] run data get entity @s" |
    grep 'id: "minecraft:dirt"' |
    awk '{ c = 0; e = 0
           if (match($0, /count: [0-9]+, id: "minecraft:dirt"/)) { s = substr($0, RSTART + 7); c = s + 0 }
           if (match($0, /MinevatesGroupExtra: [0-9]+/)) { s = substr($0, RSTART + 21); e = s + 0 }
           t += c + e } END { print t + 0 }'
}
# grupo <x> <y> <z> <total>
grupo() { c "summon minecraft:item $1.5 $2 $3.5 {Item:{id:\"minecraft:dirt\",count:64},MinevatesGroupExtra:$(($4 - 64)),Motion:[0d,0d,0d]}"; }
soma() { grep -oE "count: [0-9]+, id: \"minecraft:dirt\"" | grep -oE '^count: [0-9]+' | grep -oE '[0-9]+' | awk '{t += $1} END {print t + 0}'; }

bot Bob "wait 120; quit"
bot Olho "wait 120; quit"
c "gamemode survival Bob"; c "clear Bob"; c "tp Bob 30.5 120 0.5"   # longe ate a hora de pegar
c "tp Olho 0.5 140 0.5"; c "gamemode spectator Olho"
c "difficulty easy"; c "gamerule do_daylight_cycle false"; c "time set 6000"
c "fill -8 119 -8 47 119 8 minecraft:stone"; c "fill -8 120 -8 47 126 8 minecraft:air"
sleep 2; c "kill @e[type=minecraft:item]"; sleep 1

# 1. jogador: grupo de 2500 terras, o inventario (36 slots) leva 2304
grupo 0 120 0 2500; sleep 2
c "tp Bob 0.5 120 0.5"; sleep 8
NO_INV=$(q "data get entity Bob Inventory" | soma); NO_CHAO=$(total 0 0)
echo "  jogador: $NO_INV no inventario, $NO_CHAO no chao"
confere "o jogador enche o inventario com o grupo (2304)" test "$NO_INV" = 2304
confere "o resto do grupo fica no chao (196), sem perder nem duplicar" test "$NO_CHAO" = 196
c "gamemode spectator Bob"; c "tp Bob 30.5 130 0.5"; c "clear Bob"

# 2. funil: grupo de 500 em cima de um funil vazio, que leva 5 pilhas (320)
c "setblock 10 120 0 minecraft:hopper"
grupo 10 121 0 500; sleep 10
NO_FUNIL=$(q "data get block 10 120 0 Items" | soma); NO_CHAO=$(total 10 0)
echo "  funil: $NO_FUNIL no funil, $NO_CHAO no chao"
confere "o funil puxa do grupo ate encher (320)" test "$NO_FUNIL" = 320
confere "o resto fica no chao (180)" test "$NO_CHAO" = 180

# 3. zumbi que pega itens: grupo de 300 em cima dele, num tunel de pedra (sem sol)
c "fill 18 119 -2 22 123 2 minecraft:stone"; c "fill 19 120 -1 21 122 1 minecraft:air"
c "summon minecraft:zombie 20.5 120 0.5 {NoAI:1b,CanPickUpLoot:1b,PersistenceRequired:1b}"
grupo 20 120 0 300; sleep 8
NA_MAO=$(q "data get entity @e[type=minecraft:zombie,x=18,y=118,z=-2,dx=4,dy=4,dz=4,limit=1]" | soma); NO_CHAO=$(total 20 0)
echo "  zumbi: $NA_MAO com ele, $NO_CHAO no chao"
confere "o zumbi pega terra do grupo" test "${NA_MAO:-0}" -gt 0
confere "zumbi + chao = 300" test $((NA_MAO + NO_CHAO)) = 300

# 4. grupo de 1000 que descarrega com o chunk e volta, e depois o servidor reinicia
grupo 40 120 0 1000; sleep 3
confere "grupo de 1000 no chao" test "$(total 40 0)" = 1000
c "tp Olho 3000.5 200 3000.5"; c "tp Bob 3000.5 200 3000.5"; sleep 15
confere "longe dos jogadores o grupo sai da memoria" nao tem "execute if entity @e[type=minecraft:item,x=36,y=110,z=-4,dx=8,dy=20,dz=8]" "Count"
c "tp Olho 40.5 140 0.5"; sleep 8
confere "o chunk recarrega com o grupo inteiro (1000)" test "$(total 40 0)" = 1000
c "save-all"; sleep 2; echo stop >&3
for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
MUNDO_SALVO=${TMPDIR:-/tmp}/minevates-bots/$NOME-$PORTA-mundo
rm -rf "$MUNDO_SALVO"; cp -R "$W/world" "$MUNDO_SALVO"
CONFIG="group_dropped_items = true" MUNDO=$MUNDO_SALVO servidor
bot Olho2 "wait 20; quit"; c "tp Olho2 40.5 140 0.5"; c "gamemode spectator Olho2"; sleep 8
confere "depois de reiniciar o grupo continua com 1000" test "$(total 40 0)" = 1000
confere "e numa entidade so" tem "execute if entity @e[type=minecraft:item,x=36,y=110,z=-4,dx=8,dy=20,dz=8]" "Count: 1$"
fim
