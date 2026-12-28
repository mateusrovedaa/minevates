#!/bin/bash
# /kit terreno (basics): o kit da pa antiga saiu. O comando ensina o /claim pa e nao da item nenhum,
# mesmo que o kits.toml do painel ainda tenha o kit. Os outros kits continuam.
source "$(dirname "$0")/lib.sh"
DADOS=$(mktemp -d); mkdir "$DADOS/basics"
cp "$RAIZ/server/plugins/data/basics/kits.toml" "$DADOS/basics/kits.toml"
printf '\n[kits.terreno]\nitems = ["minecraft:golden_shovel", "minecraft:stick"]\ncooldown = 3600\neveryone = true\n' >> "$DADOS/basics/kits.toml"
servidor basics
rm -rf "$DADOS"
bot Ana "wait 6; cmd kit terreno; wait 2; chat passo-1; wait 1; cmd kit; wait 2; chat passo-2; wait 1; cmd kit starter; wait 2; chat passo-3; wait 20; quit"
for _ in $(seq 80); do grep -q "passo-3" "$W/Ana.log" && break; sleep 0.5; done; sleep 1
trecho() { sed -n "/SENT passo-$1\$/,/SENT passo-$2\$/p" "$W/Ana.log"; }
confere "o roteiro foi ate o fim" grep -q "passo-3" "$W/Ana.log"
confere "/kit terreno ensina o /claim pa" grep -q "kit terreno saiu.*/claim pa" "$W/Ana.log"
confere "/kit terreno nao da a pa antiga" tem "clear Ana minecraft:golden_shovel 0" "No items were found on player Ana"
confere "/kit terreno nao da o graveto" tem "clear Ana minecraft:stick 0" "No items were found on player Ana"
confere "a lista mostra o starter" eval 'trecho 1 2 | grep -q "Kits:.*starter"'
confere "a lista nao mostra o terreno" eval '! trecho 1 2 | grep -q "Kits:.*terreno"'
confere "/kit starter continua dando os itens" tem "clear Ana minecraft:bread 0" "Found 16"
fim
