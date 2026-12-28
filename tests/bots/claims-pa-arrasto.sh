#!/bin/bash
# Pa de Terreno arrastada (claims): so ela some, nunca o item de outra pessoa. O Bob joga 64 terras no chao,
# uma por vez. Ao lado, a Eve comeca a arrastar a pa dentro do inventario varias vezes (o clique chega como
# "fora da janela", slot -999, mas nao joga nada) e, no meio disso, joga a pa fora. Nenhuma terra pode sumir.
# Depois, o Ivo joga a pa contra uma parede e a Ana, dentro da agua.
#
# Este teste e tambem o alarme da fisica do Pumpkin: o plugin acha a pa arrastada desfazendo o voo do item
# com numeros copiados do Pumpkin (land::HAND_BELOW_EYE e land::thrown_from). Se uma atualizacao mudar a
# fisica dos itens, a pa passa a ficar no chao e "a pa nao ficou no chao" falha aqui: copie os numeros de novo.
source "$(dirname "$0")/lib.sh"
servidor claims basics   # com outro plugin ouvindo os cliques, o Pumpkin nao diz ao claims qual e o item
repete() { local i; for i in $(seq "$1"); do printf '%s; ' "$2"; done; }
espera() { for _ in $(seq 120); do grep -q "SENT $2\$" "$W/$1.log" && return 0; sleep 0.25; done; return 1; }
terra() { local n; n=$(q "clear $1 minecraft:dirt 0" | grep -o "Found [0-9]*" | grep -o "[0-9]*"); echo "${n:-0}"; }
chao() { tem "execute as @e[type=minecraft:item] run data get entity @s" "$1"; }

bot Bob "wait 16; chat comeca; $(repete 64 "drop; wait 0.2")chat acabou; wait 25; quit"
c "gamemode survival Bob"; c "fill -8 119 -8 12 119 8 minecraft:stone"; c "fill -8 120 -8 12 125 8 minecraft:air"; c "tp Bob 2.5 120 0.5"
c "item replace entity Bob weapon.mainhand with minecraft:dirt 64"
bot Eve "wait 5; cmd claim pa; wait 2; click 36 0 0; wait 1; chat pronta; wait 5; $(repete 60 "click -999 0 5; wait 0.05; click -999 2 5; wait 0.05")click -999 0 0; chat jogou; wait 30; quit"
c "gamemode survival Eve"; c "tp Eve 0.5 120 0.5"

confere "a Eve pegou a pa com o mouse" espera Eve pronta
confere "o Bob comecou a jogar terra" espera Bob comeca
confere "a Eve jogou a pa fora" espera Eve jogou
confere "e o Bob ainda estava jogando terra" nao grep -q "SENT acabou" "$W/Bob.log"
confere "o Bob jogou tudo" espera Bob acabou
confere "a pa saiu do inventario" nao tem "clear Eve minecraft:golden_shovel 0" "Found 1 "
confere "a pa nao ficou no chao" nao chao golden_shovel
confere "a Eve foi avisada, uma vez so" eval '[ "$(grep -c "^BAR .*Pa de Terreno sumiu" "$W/Eve.log")" = 1 ]'
sleep 2; c "execute as @e[type=minecraft:item] run tp @s Bob"; sleep 3
TOTAL=$(($(terra Bob) + $(terra Eve)))
confere "nenhuma terra do Bob sumiu ($TOTAL de 64)" [ "$TOTAL" = 64 ]

c "fill -6 120 1 -4 123 1 minecraft:glass"; c "fill -5 120 -6 -5 122 -6 minecraft:water"
JOGA="wait 6; cmd claim pa; wait 2; click 36 0 0; wait 1; click -999 0 0; wait 2; chat jogou; wait 20; quit"
bot Ivo "$JOGA"; c "gamemode survival Ivo"; c "tp Ivo -4.5 120 0.69"
bot Ana "$JOGA"; c "gamemode survival Ana"; c "tp Ana -4.5 120 -5.5"
for b in "Ivo contra a parede" "Ana dentro da agua"; do
  confere "${b#* }: a pa foi jogada" espera "${b%% *}" jogou
  confere "${b#* }: ela sumiu, com aviso" grep -q "^BAR .*Pa de Terreno sumiu" "$W/${b%% *}.log"
done
confere "nenhuma pa ficou no chao" nao chao golden_shovel
fim
