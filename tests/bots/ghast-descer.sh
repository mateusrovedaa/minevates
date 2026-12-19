#!/bin/bash
# Descer do happy ghast pilotando (patch 0056, issue #118): o jogador tem que ficar em pe em cima
# do ghast. O cliente manda, no mesmo tick, o shift e a posicao nova do ghast. O Pumpkin descia o
# jogador ao ler o shift, com o ghast ainda na posicao anterior, e ignorava a nova: subindo, o
# topo que o cliente ve fica acima do jogador, que comeca dentro do ghast e cai atravessando.
# No jogo oficial (`Player.rideTick`) a descida e no tick do jogador, depois dos pacotes. Um toque
# rapido no shift (apertar e soltar no mesmo tick, com tick lento) tambem tem que descer, mas um
# toque dado a pe nao pode tirar o jogador de um veiculo que ele montou logo depois.
source "$(dirname "$0")/lib.sh"
servidor
# Cada toque roda com o servidor a 1 tick por segundo (`tick rate 1`): os pacotes que o bot manda
# juntos caem com certeza no mesmo tick, como num tick lento. A 20 tps eles podiam cair em ticks
# seguidos, e o teste passaria num binario com a regressao. Tempos do bot: parte 1 em ~9 s,
# parte 2 em ~18 s, parte 3 em ~26 s (depois dos 60 ticks de espera para montar de novo).
MCBOT_META=1 bot Alice "wait 9; vehicle 0.5 130.3 0.5; vehicle 0.5 130.6 0.5; input 32; vehicle 0.5 130.9 0.5; wait 0.3; input 0; wait 9; input 32; input 0; wait 8; input 32; input 0; interact type=59; wait 4; quit"
c "fill -8 100 -8 8 100 8 minecraft:stone"
c "tp Alice 0.5 101 0.5"
c "summon minecraft:happy_ghast 0.5 130 0.5 {NoAI:1b,equipment:{body:{id:\"minecraft:white_harness\",count:1}}}"
c "ride Alice mount @e[type=minecraft:happy_ghast,limit=1]"
sleep 4
c "tick rate 1"; sleep 4.5; c "tick rate 20"; sleep 1

# y do ghast no servidor e y do ultimo teleporte do jogador (o de descer)
GHAST=$(q "data get entity @e[type=minecraft:happy_ghast,limit=1] Pos" | grep -o "\[.*\]" | tr -d '[]d ' | cut -d, -f2)
# contagens so do ghast (o primeiro veiculo do bot): mobs montados do mundo tambem mandam PASSENGERS
GV=$(grep -m1 "^PASSENGERS [0-9]* \[1\]" "$W/Alice.log" | cut -d" " -f2)
desceram() { grep -c "^PASSENGERS ${GV:-x} \[\]" "$W/Alice.log"; }
montaram() { grep -c "^PASSENGERS ${GV:-x} \[1\]" "$W/Alice.log"; }
DESCEU=$(grep -A1 -m1 "^PASSENGERS ${GV:-x} \[\]" "$W/Alice.log" | grep "^POS" | cut -d' ' -f3)
echo "ghast y=$GHAST, jogador desceu em y=$DESCEU"
desceu() { [ "$(desceram)" -ge 1 ]; }
ghast_subiu() { awk -v g="$GHAST" 'BEGIN { exit !(g > 130.85 && g < 130.95) }'; }
# o topo que o cliente ve: o ghast em 130.9 (o ultimo `vehicle`) mais 4 de altura
em_cima() { [ -n "$DESCEU" ] && awk -v p="$DESCEU" 'BEGIN { d = p - 134.9; exit !(d > -0.05 && d < 0.05) }'; }
confere "shift pilotando desce do ghast" desceu
confere "o ghast vai ate onde o cliente levou no tick do shift" ghast_subiu
confere "o jogador desce no topo do ghast que o cliente ve, nao dentro dele" em_cima

# monta de novo e da so um toque no shift: os dois inputs chegam antes do tick do jogador
sleep 1
c "ride Alice mount @e[type=minecraft:happy_ghast,limit=1]"
c "tick rate 1"; sleep 3; c "tick rate 20"; sleep 1
desceu_de_novo() { [ "$(desceram)" -ge 2 ]; }
montou_de_novo() { [ "$(montaram)" -ge 2 ]; }
confere "monta de novo" montou_de_novo
confere "um toque rapido no shift tambem desce" desceu_de_novo

# a pe, em cima do ghast: toque no shift e clique no ghast no mesmo tick (59 = happy ghast)
sleep 3
c "tick rate 1"; sleep 3; c "tick rate 20"; sleep 1
montou_a_pe() { [ "$(montaram)" -ge 3 ]; }
continua() { [ "$(desceram)" -eq 2 ]; }
confere "monta clicando no ghast" montou_a_pe
confere "o toque dado a pe nao tira do ghast montado depois" continua
fim
