#!/bin/bash
# Trilhos que viravam curva (patch 0068): um trilho ao lado de outro que ja estava ligado nas duas
# pontas entortava esse trilho e o vizinho dele, e uma linha dupla virava uma fila de curvas. No
# jogo oficial so a energia de redstone troca a forma de um entroncamento em T. As formas
# esperadas sao as de um servidor oficial 26.4 com os mesmos trilhos postos na mesma ordem.
source "$(dirname "$0")/lib.sh"
servidor
# o bot olha para o norte e um pouco para baixo (olhando para o horizonte o Pumpkin recusa o clique)
R=
area() { R="$R cmd tp @s $1.5 120 2.5; wait 0.5;"; }        # area <x>: o bot vai para a area
p() { R="$R slot ${3:-0}; place $1 119 $2 1; wait 0.6;"; }   # p <x> <z> [slot]: trilho em (x, 120, z)
forma() { bloco "$1 120 $2" "#minecraft:rails[shape=$3]"; }
R="look 180 60; wait 0.5;"
area 0;  p 0 1; p 0 0; p 0 -1; p 1 0                       # reta e um trilho ao lado do meio dela
area 8;  p 8 0; p 8 -1; p 9 -1; p 10 -1                    # curva e reta
area 16; p 16 0; p 16 -1; p 16 -2; p 17 0; p 17 -1; p 17 -2  # linha dupla
area 24; p 24 1; p 24 0; p 23 0; p 25 0                    # curva com um trilho no lado de fora
area 32; p 31 0; p 32 0; p 33 0; p 32 1                    # T que a redstone vai trocar
area 40; p 40 1 1; p 40 0 1; p 40 -1 1; p 41 0             # trilho comum ao lado de energizados
area 48; p 48 1 2; p 48 0 2; p 48 -1 2; p 49 0             # e ao lado de detectores
bot Tri "wait 10; $R cmd tp @s 24.5 120 2.5; wait 90; quit"   # fica: chunk sem jogador descarrega
c "tp Tri 0.5 120 2.5"; c "op Tri"; c "gamemode creative Tri"
c "give Tri minecraft:rail 64"; c "give Tri minecraft:powered_rail 8"; c "give Tri minecraft:detector_rail 8"
c "fill -4 119 -6 54 119 6 minecraft:stone"; c "fill -4 120 -6 54 124 6 minecraft:air"
for _ in $(seq 90); do [ "$(grep -c '^USED' "$W/Tri.log")" -ge 30 ] && break; sleep 1; done
sleep 2
confere "o meio da reta continua reto" forma 0 0 north_south
confere "a ponta da reta continua reta" forma 0 -1 north_south
confere "o trilho do lado fica parado" forma 1 0 north_south
confere "curva" forma 8 -1 south_east
confere "reta depois da curva" forma 9 -1 east_west
confere "linha dupla: ponta de baixo curva" forma 16 0 north_east
confere "linha dupla: meio reto" forma 16 -1 north_south
confere "linha dupla: ponta de cima curva" forma 16 -2 south_east
confere "linha dupla: meio da outra reto" forma 17 -1 north_south
confere "linha dupla: ponta da outra curva" forma 17 -2 south_west
confere "curva ja ligada nao vira para o trilho novo" forma 24 0 south_west
confere "o trilho novo fica reto" forma 25 0 north_south
confere "T sem energia fica reto" forma 32 0 east_west
c "setblock 32 120 -1 minecraft:redstone_block"; sleep 1
confere "T com energia vira curva" forma 32 0 south_west
c "setblock 32 120 -1 minecraft:air"; sleep 1
confere "tirar a energia nao desvira" forma 32 0 south_west
confere "energizado nao entorta" forma 40 0 north_south
confere "trilho ao lado do energizado" forma 41 0 north_south
confere "detector nao entorta" forma 48 0 north_south
confere "trilho ao lado do detector" forma 49 0 north_south
fim
