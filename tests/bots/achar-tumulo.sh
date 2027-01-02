#!/bin/bash
# Achar o tumulo (#194): seta na barra e feixe falso levam o dono ao ultimo tumulo; so ele ve, nenhum bloco
# do mundo muda, e tudo some ao chegar, com guia = false e quando o tumulo deixa de existir.
source "$(dirname "$0")/lib.sh"
servidor graves
L="$W/Ana.log"
# espera <segundos> <comando...>: ate o comando dar certo
espera() { local n=$(($1 * 4)); shift; for _ in $(seq $n); do "$@" && return; sleep 0.25; done; return 1; }
# desde <linha> <texto>: o cliente recebeu o texto depois dessa linha do log
desde() { tail -n +$(($1 + 1)) "$L" | grep -q -- "$2"; }
linha() { wc -l < "$L"; }
barra() { espera 12 desde "$N" "BAR .*$1"; }

bot Bob "wait 110; quit"
bot Ana "wait 9; respawn; wait 7; look 90; wait 4; look 0; wait 4; look -90; wait 4; look 90; wait 80; quit"
c "gamemode survival Ana"; c "gamemode creative Bob"
c "tp Ana 0.5 101 0.5"; c "tp Bob 40.5 101 4.5"; sleep 1
c "fill -8 97 -8 52 100 8 minecraft:stone"; c "give Ana minecraft:dirt 5"; sleep 1
c "kill Ana"
espera 15 grep -q RESPAWNING "$L"; sleep 1; N=$(linha)
c "tp Ana 40.5 101 0.5"
confere "ao renascer, o chat oferece esconder" espera 5 grep -q "CHAT.*leva ate o seu tumulo.*Esconder" "$L"
confere "olhando para o tumulo: em frente" barra "↑.*40 blocos.*na sua altura"
confere "olhando para o sul: a direita" barra "→"
confere "de costas: atras" barra "↓.*atras de voce"
confere "feixe: bloco falso no chao" espera 5 desde "$N" "^BLOCK 0 100 0 "
# Os numeros do sinalizador e do ferro: os que o cliente recebe quando os blocos sao postos de verdade
c "setblock 20 101 6 minecraft:beacon"; c "setblock 20 101 7 minecraft:iron_block"
espera 5 desde "$N" "^BLOCK 20 101 7 "
numero() { grep "^BLOCK $1 " "$L" | tail -1 | cut -d' ' -f5; }
FAROL=$(numero "20 101 6") FERRO=$(numero "20 101 7")
confere "feixe: e um sinalizador" desde "$N" "^BLOCK 0 100 0 ${FAROL:-nenhum}\$"
confere "feixe: base de 9 blocos de ferro embaixo" test "$(tail -n +$((N + 1)) "$L" | grep -E "^BLOCK (-1|0|1) 99 (-1|0|1) ${FERRO:-nenhum}\$" | sort -u | wc -l)" -eq 9
confere "o mundo continua de pedra" bloco "0 100 0" minecraft:stone
confere "Bob nao ve o feixe" nao grep -q "^BLOCK 0 100 0 $FAROL\$" "$W/Bob.log"
confere "Bob nao ve a seta" nao grep -q "BAR.*Seu tumulo" "$W/Bob.log"
sleep 5; N=$(linha); c "tp Ana 4.5 101 0.5"
confere "chegando perto, o feixe some" espera 5 desde "$N" "^BLOCK 0 100 0 1\$"
N=$(linha); c "tp Ana 0.5 113 0.5"
confere "em cima do tumulo: blocos abaixo" barra "blocos abaixo"
N=$(linha); c "tp Ana 12.5 121 0.5"
confere "de longe tambem diz quantos blocos abaixo" barra "12 blocos.*20 abaixo"
N=$(linha); c "execute in minecraft:the_nether run tp Ana 0.5 120 0.5"
confere "outro mundo: diz onde ele esta" barra "no mundo normal"
N=$(linha); c "execute in minecraft:overworld run tp Ana 30.5 101 0.5"
confere "voltou do Nether: o feixe acende de novo" espera 8 desde "$N" "^BLOCK 0 100 0 $FAROL\$"
c "give Ana minecraft:golden_shovel[custom_data={claims:{tool:\"claim_shovel\"}}]"; sleep 1; N=$(linha); sleep 4
confere "com a Pa de Terreno na mao, a barra e dela" nao desde "$N" "BAR.*Seu tumulo"
confere "com a Pa na mao, o feixe nao mexe nos blocos" nao desde "$N" "^BLOCK 0 100 0 "
N=$(linha); c "clear Ana"
confere "guardou a pa, a seta volta" barra "Seu tumulo"
confere "guardou a pa, o feixe volta" espera 4 desde "$N" "^BLOCK 0 100 0 $FAROL\$"
sleep 2; N=$(linha); sed -i.bak 's/^guia = true/guia = false/' plugins/data/graves/config.toml; c "graves reload"
confere "guia = false: o feixe some" espera 5 desde "$N" "^BLOCK 0 100 0 1\$"
confere "guia = false: a base tambem" espera 5 desde "$N" "^BLOCK -1 99 -1 1\$"
N=$(linha); sleep 4
confere "guia = false: sem seta" nao desde "$N" "BAR.*Seu tumulo"
sed -i.bak 's/^guia = false/guia = true/' plugins/data/graves/config.toml; c "graves reload"
confere "guia = true: o feixe volta" espera 8 desde "$N" "^BLOCK 0 100 0 $FAROL\$"
N=$(linha); c "graves remove 1"
confere "o tumulo sumiu: o feixe tambem" espera 5 desde "$N" "^BLOCK 0 100 0 1\$"
sleep 1; N=$(linha); sleep 3
confere "o tumulo sumiu: sem seta" nao desde "$N" "BAR.*Seu tumulo"
fim
