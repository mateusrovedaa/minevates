#!/bin/bash
# Pa de ouro comum (claims): ela marcava os cantos antes, e agora um aviso na barra ensina o /claim pa.
# O clique continua valendo, o aviso nao se repete a toda hora e nao aparece ao abrir um bau.
source "$(dirname "$0")/lib.sh"
# exclusive-tool = false deixava a pa comum marcar: a opcao saiu, e um config que ainda a tenha nao muda nada
DADOS=$(mktemp -d); mkdir "$DADOS/claims"
{ echo "exclusive-tool = false"; cat "$RAIZ/server/plugins/data/claims/config.toml"; } > "$DADOS/claims/config.toml"
servidor claims
rm -rf "$DADOS"
bot Alice "wait 12; place 2 120 0 1 0; wait 2; closewin; wait 1; chat passo-1; wait 1; place 2 119 2 1 0; wait 2; chat passo-2; wait 1; place 2 119 3 1 0; wait 2; chat passo-3
; wait 30; place 2 119 4 1 0; wait 2; chat passo-4; wait 8; cmd claim pa; wait 32; place 3 119 2 1 0; wait 2; chat passo-5; wait 1; cmd tp Alice -7.5 120 -8.5; wait 2; place -8 119 -9 1 0; wait 2; chat passo-6; wait 10; quit"
c "op Alice"; c "gamemode survival Alice"; c "tp Alice 0.5 120 2.5"
c "fill -10 119 -10 10 119 10 minecraft:dirt"; c "fill -10 120 -10 10 126 10 minecraft:air"; c "setblock 2 120 0 minecraft:chest"
c "item replace entity Alice weapon.mainhand with minecraft:golden_shovel"
ate() { for _ in $(seq 160); do grep -q "^CHAT .*passo-$1" "$W/Alice.log" && return; sleep 0.5; done; return 1; }
avisos() { [ "$(sed "/^CHAT .*passo-$1\$/q" "$W/Alice.log" | grep -c "^BAR .*nao marca mais terreno.*/claim pa")" -eq "$2" ]; }
confere "Alice abriu o bau com a pa comum" eval 'ate 1 && grep -q "^WINDOW " "$W/Alice.log"'
confere "bau: sem aviso" avisos 1 0
ate 2; confere "no chao: o aviso ensina o /claim pa" avisos 2 1
confere "a pa comum nao marca canto, nem com a opcao antiga" eval '! grep -q "Primeiro canto" "$W/Alice.log"'
confere "a pa comum continua abrindo caminho" bloco "2 119 2" minecraft:dirt_path
ate 3; confere "outro clique logo depois: o aviso nao se repete" avisos 3 1
ate 4; confere "30 segundos depois: avisa de novo" avisos 4 2
c "clear Alice"
ate 5; confere "Alice clicou com a Pa de Terreno" grep -q "Primeiro canto" "$W/Alice.log"
confere "com a Pa de Terreno: sem aviso" avisos 5 2
# criado com a pa, o terreno e anunciado com as mesmas linhas do /claim criar (antes, uma linha so, sem tamanho)
ate 6; confere "terreno criado com a pa: tamanho e saldo, como no comando" eval 'grep -q "Terreno criado: 12 x 12" "$W/Alice.log" && grep -q "Saldo: 2\.3[0-9][0-9] blocos" "$W/Alice.log"'
confere "terreno criado com a pa: botao do amigo" grep -q "DEIXAR UM AMIGO CONSTRUIR" "$W/Alice.log"
fim
