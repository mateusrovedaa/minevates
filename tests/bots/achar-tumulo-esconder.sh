#!/bin/bash
# Achar o tumulo (#194), quando a seta para: abrir o tumulo (mesmo sem lugar para os itens), o proximo da fila e
# /tumulo esconder.
source "$(dirname "$0")/lib.sh"
servidor graves
L="$W/Ana.log"
espera() { local n=$(($1 * 4)); shift; for _ in $(seq $n); do "$@" && return; sleep 0.25; done; return 1; }
desde() { tail -n +$(($1 + 1)) "$L" | grep -q -- "$2"; }
linha() { wc -l < "$L"; }
G=plugins/data/graves/graves.json

bot Ana "wait 8; respawn; wait 14; respawn; wait 8; cmd grave abrir 2; wait 9; tab tumulo; wait 1; cmd tumulo ajuda; wait 1; cmd tumulo; wait 1; cmd tumulo esconder; wait 20; quit"
c "gamemode survival Ana"; c "tp Ana 0.5 101 0.5"; sleep 1
c "fill -8 97 -8 52 100 8 minecraft:stone"; c "give Ana minecraft:dirt 5"; sleep 1; c "kill Ana"
espera 15 grep -q RESPAWNING "$L"; sleep 1
c "tp Ana 30.5 101 0.5"; c "give Ana minecraft:bread 3"
confere "1o tumulo: 30 blocos" espera 5 grep -q "BAR.*30 blocos" "$L"
sleep 4; c "kill Ana"   # quem acabou de renascer nao morre
confere "2o tumulo feito" espera 5 grep -q '"id": 2' $G
espera 20 sh -c "[ \$(grep -c RESPAWNING '$L') -ge 2 ]"
sleep 1; N=$(linha); c "tp Ana 30.5 101 2.5"; c "give Ana minecraft:stick 2304"
confere "aponta para o mais recente" espera 5 desde "$N" "BAR.*aqui"
confere "inventario cheio: avisa" espera 12 desde "$N" "CHAT.*ainda no tumulo"
confere "inventario cheio: o pao continua no tumulo" grep -q 'bread' $G
confere "abriu: a seta passa para o outro" espera 12 desde "$N" "BAR.*30 blocos"
confere "o feixe do outro acende" espera 5 desde "$N" "^BLOCK 0 100 0 [0-9][0-9]"
confere "Tab depois de /tumulo: abrir, esconder e ajuda" espera 15 desde "$N" "^TAB 3 .*abrir.*ajuda.*esconder"
confere "/tumulo ajuda ensina a abrir" espera 5 desde "$N" "tumulo abrir"
confere "/tumulo esconder responde" espera 15 desde "$N" "CHAT.*Seta escondida"
confere "escondida: o feixe apaga" espera 3 desde "$N" "^BLOCK 0 100 0 1\$"
sleep 1; N=$(linha); sleep 4
confere "escondida: sem seta" nao desde "$N" "BAR.*Seu tumulo"
# Os dois: o 2o ja tinha a marca, de quando foi aberto com o inventario cheio
confere "escondida: fica gravado no outro tumulo tambem" test "$(grep -c '"sem_guia": true' $G)" -eq 2
confere "escondida: os itens tambem" grep -q 'dirt' $G
fim
