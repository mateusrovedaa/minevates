#!/bin/bash
# Barra de fome ao mudar de mundo (patch 0090): o jogo comeca de novo com a fome cheia na tela, e o servidor
# precisa mandar vida e fome outra vez quando a pessoa termina de carregar. Antes ele so mandava se a vida
# ou a fome mudasse: a barra ficava cheia sem estar. O /skin recarrega a tela pelo mesmo caminho.
source "$(dirname "$0")/lib.sh"
servidor
bot Ferido "wait 40; quit"
bot Inteiro "wait 40; quit"
sleep 2
c "gamemode survival @a"; c "gamerule minecraft:natural_health_regeneration false"
NETHER="execute in minecraft:the_nether run"   # um quarto vazio la, para nada machucar os dois
c "$NETHER forceload add 0 0"; c "$NETHER fill 0 99 0 3 103 3 minecraft:stone"; c "$NETHER fill 1 100 1 2 102 2 minecraft:air"
c "effect give @a minecraft:hunger 3 255"; sleep 5; c "damage Ferido 6"; sleep 1
fome() { q "data get entity $1 foodLevel" | grep -o 'data: [0-9]*' | grep -o '[0-9]*$'; }
# na_tela <bot> <vida> <fome>: o ultimo valor que o jogo recebeu desde que comecou (ou recomecou)
na_tela() { awk -v v="$2 $3" '$1=="RESPAWN"{u=""} $1=="HEALTH"{u=$2" "$3} END{exit u!=v}' "$W/$1.log"; }
renasceu() { grep -q "^RESPAWN$" "$W/$1.log"; }
espera() { local n=$1; shift; for _ in $(seq "$n"); do "$@" && return; sleep 1; done; return 1; }
F=$(fome Ferido); I=$(fome Inteiro); echo "  fome no servidor: Ferido $F, Inteiro $I"
confere "controle: os dois estao com fome" test "${F:-20}" -lt 20 -a "${I:-20}" -lt 20
confere "controle: a tela do Ferido esta certa" na_tela Ferido 14 "$F"
confere "controle: a tela do Inteiro esta certa" na_tela Inteiro 20 "$I"
c "execute in minecraft:the_nether run tp Ferido 1.5 100 1.5"; c "execute in minecraft:the_nether run tp Inteiro 1.5 100 1.5"
confere "controle: os dois foram para o Nether" espera 5 eval "renasceu Ferido && renasceu Inteiro"
confere "controle: a fome no servidor nao mudou" test "$(fome Ferido) $(fome Inteiro)" = "$F $I"
confere "ferido: vida e fome certas na tela" espera 6 na_tela Ferido 14 "$F"
confere "vida cheia: a fome certa na tela" espera 6 na_tela Inteiro 20 "$I"
fim
