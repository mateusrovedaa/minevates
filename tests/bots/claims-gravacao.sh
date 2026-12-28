#!/bin/bash
# Gravacao (claims): se gravar o players.json falha, o plugin avisa no log e tenta de novo, em vez de
# dar a mudanca como salva. Aqui uma pasta ocupa o lugar do arquivo temporario por um tempo.
source "$(dirname "$0")/lib.sh"
servidor claims
D=plugins/data/claims
bot Alice "wait 5; cmd claim pa; wait 3; quit"
rm -f $D/players.tmp; mkdir $D/players.tmp
for _ in $(seq 30); do grep -q "recebeu a Pa de Terreno" "$W/Alice.log" && break; sleep 1; done
confere "Alice pegou a pa" grep -q "recebeu a Pa de Terreno" "$W/Alice.log"
sleep 4   # a Alice sai: com gente online o plugin grava de novo a cada minuto e esconde o erro
for _ in $(seq 35); do grep -q "could not write players.json" server.log && break; sleep 1; done
confere "a falha aparece no log" grep -q "could not write players.json" server.log
rmdir $D/players.tmp
for _ in $(seq 35); do grep -q '"last_tool": [1-9]' $D/players.json 2>/dev/null && break; sleep 1; done
confere "a espera da pa foi gravada na tentativa seguinte" grep -q '"last_tool": [1-9]' $D/players.json
fim
