#!/bin/bash
# Descer do happy ghast pilotando (patch 0056, issue #118): o jogador tem que ficar em pe em cima
# do ghast. O cliente manda, no mesmo tick, o shift e a posicao nova do ghast. O Pumpkin descia o
# jogador ao ler o shift, com o ghast ainda na posicao anterior, e ignorava a nova: subindo, o
# topo que o cliente ve fica acima do jogador, que comeca dentro do ghast e cai atravessando.
# No jogo oficial (`Player.rideTick`) a descida e no tick do jogador, depois dos pacotes. Um toque
# rapido no shift (apertar e soltar no mesmo tick, com tick lento) tambem tem que descer, mas um
# toque dado a pe nao pode tirar o jogador de um veiculo que ele montou logo depois.
#
# Cada toque roda com o servidor a 1 tick por segundo, pedido pelo proprio bot (`cmd tick rate 1`)
# 1,5 s antes: na mesma conexao, em ordem, os pacotes que ele manda juntos caem no mesmo tick,
# como num tick lento. A 20 tps eles podiam cair em ticks seguidos, e o teste passaria num binario
# com a regressao. O teste confere no log do bot que todo toque saiu com a taxa em 1.
source "$(dirname "$0")/lib.sh"
servidor
LENTO="cmd tick rate 1; wait 1.5"; NORMAL="cmd tick rate 20"
# Cada rajada dos toques rapidos (aperto, soltura e, na parte 3, o clique) fica entre dois `stats`
# mandados junto com ela. O tick do jogador soma 1 ao tempo de jogo (play_time) a cada tick: igual
# nas duas respostas quer dizer que nenhum tick rodou no meio da rajada.
MCBOT_META=1 bot Alice "wait 8; $LENTO; vehicle 0.5 130.3 0.5; vehicle 0.5 130.6 0.5; input 32; vehicle 0.5 130.9 0.5; wait 1.5; input 0; $NORMAL; wait 6; $LENTO; stats; input 32; input 0; stats; wait 2.5; $NORMAL; wait 5; $LENTO; stats; input 32; input 0; interact type=59; stats; wait 2.5; $NORMAL; wait 1; quit"
c "op Alice"
c "fill -8 100 -8 8 100 8 minecraft:stone"
c "tp Alice 0.5 101 0.5"
c "summon minecraft:happy_ghast 0.5 130 0.5 {NoAI:1b,equipment:{body:{id:\"minecraft:white_harness\",count:1}}}"
c "ride Alice mount @e[type=minecraft:happy_ghast,limit=1]"
# parte 1 no bot: ~9,5 s depois de ele entrar; parte 2: ~18,5 s; parte 3: ~27,5 s
sleep 9

# y do ghast no servidor e y do primeiro teleporte de descida do jogador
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

# parte 2: monta de novo e da so um toque no shift (os dois inputs no mesmo tick)
sleep 2
c "ride Alice mount @e[type=minecraft:happy_ghast,limit=1]"
sleep 7
desceu_de_novo() { [ "$(desceram)" -ge 2 ]; }
montou_de_novo() { [ "$(montaram)" -ge 2 ]; }
confere "monta de novo" montou_de_novo
confere "um toque rapido no shift tambem desce" desceu_de_novo

# parte 3: a pe, em cima do ghast, toque no shift e clique no ghast no mesmo tick (59 = happy ghast)
sleep 9
montou_a_pe() { [ "$(montaram)" -ge 3 ]; }
continua() { [ "$(desceram)" -eq 2 ]; }
confere "monta clicando no ghast" montou_a_pe
confere "o toque dado a pe nao tira do ghast montado depois" continua

# cada `input 32` saiu depois da resposta de `tick rate 1` e antes da volta para 20
toques_lentos() {
  # a resposta junta a chave e o valor em qualquer ordem ("1.0commands..." ou "...success20.0")
  awk '/^CHAT .*commands\.tick\.rate\.success/ { lento = ($0 ~ /1\.0/) }
       /^INPUT 32$/ { n++; if (!lento) ruim++ }
       END { exit !(n == 3 && ruim == 0) }' "$W/Alice.log"
}
confere "os tres toques sairam com o servidor a 1 tick por segundo" toques_lentos
# tempo de jogo (estatistica 1) antes e depois de cada rajada: tem que existir, ser positivo e igual
mesmo_tick() {
  awk '/^STATS/ { v = ""; for (i = 2; i <= NF; i++) if ($i ~ /^1=/) v = substr($i, 3); s[++n] = v }
       END { for (i = 1; i <= 4; i++) if (s[i] !~ /^[0-9]+$/ || s[i] + 0 <= 0) exit 1
             exit !(n == 4 && s[1] == s[2] && s[3] == s[4]) }' "$W/Alice.log"
}
confere "cada toque rapido (aperto, soltura e clique) caiu num tick so" mesmo_tick
fim
