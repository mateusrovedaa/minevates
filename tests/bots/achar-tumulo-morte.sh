#!/bin/bash
# Achar o tumulo (#194) e morrer de novo: quem clica no cranio e morre antes de ele abrir nao perde os itens, uma morte
# sem itens nao repete o aviso da seta, e o dono fica sabendo quando o tempo do tumulo acaba.
source "$(dirname "$0")/lib.sh"
servidor graves
L="$W/Ana.log"
espera() { local n=$(($1 * 4)); shift; for _ in $(seq $n); do "$@" && return; sleep 0.25; done; return 1; }
desde() { tail -n +$(($1 + 1)) "$L" | grep -q -- "$2"; }
linha() { wc -l < "$L"; }
G=plugins/data/graves/graves.json

# A morte sai do proprio bot (por isso o op), 0,3 s depois do clique: o tumulo abre 1 s depois dele
bot Ana "wait 9; respawn; wait 8; interact type=70; wait 0.3; cmd kill Ana; wait 4; respawn; wait 65; quit"
c "op Ana"; c "gamemode survival Ana"; c "tp Ana 0.5 101 0.5"; sleep 1
c "fill -8 97 -8 8 100 8 minecraft:stone"; c "give Ana minecraft:diamond 7"; sleep 1; c "kill Ana"
espera 15 grep -q RESPAWNING "$L"; sleep 1; c "tp Ana 1.5 101 0.5"
espera 15 grep -q "^INTERACTED" "$L"; N=$(grep -n "^INTERACTED" "$L" | head -1 | cut -d: -f1)
confere "clicou no cranio" test -n "$N"
confere "e morreu logo depois" espera 5 desde "${N:-999999}" "^HEALTH 0 "
confere "renasceu" espera 10 desde "$N" "^RESPAWNING"
confere "os itens continuam no tumulo" grep -q diamond $G
confere "o jogo nao disse que voltaram" nao grep -q "voltaram" "$L"
confere "a seta volta" espera 6 desde "$N" "BAR.*Seu tumulo"
confere "sem tumulo novo, o aviso da seta nao repete" test "$(grep -c "CHAT.*leva ate o seu tumulo" "$L")" -eq 1
N=$(linha); sed -i.bak 's/^expire-minutes = .*/expire-minutes = 1/' plugins/data/graves/config.toml; c "graves reload"
confere "o tempo acabou: o dono fica sabendo" espera 50 desde "$N" "CHAT.*tempo do seu tumulo acabou"
sleep 1; N=$(linha); sleep 3
confere "o tempo acabou: sem seta" nao desde "$N" "BAR.*Seu tumulo"
fim
