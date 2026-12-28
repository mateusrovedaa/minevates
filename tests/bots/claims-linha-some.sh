#!/bin/bash
# A linha do terreno (claims) some com a Pa de Terreno: guardou a pa, a linha apaga na hora, mesmo logo depois
# de criar, clicar ou redimensionar, e o bloco dela volta a quebrar. O graveto diz o dono sem acender a linha.
source "$(dirname "$0")/lib.sh"
servidor claims
vai() { echo "cmd tp Alice $1 120 $1; wait 1"; }
bot Alice "wait 8; slot 0; cmd claim pa; wait 2; $(vai -4.5); place -5 119 -5 1 0; wait 1; $(vai 4.5); place 5 119 5 1 0; wait 2; chat m-criou
; slot 1; wait 2; chat m-guardou; dig 2 119 5; wait 1; chat m-cavou
; slot 0; wait 2; chat m-voltou; place 2 119 3 1 0; wait 1; slot 1; wait 2; chat m-clicou
; slot 0; wait 1; place 5 119 5 1 0; wait 1; $(vai 6.5); place 7 119 7 1 0; wait 2; chat m-aumentou; slot 1; wait 2; chat m-guardou2
; slot 2; wait 1; place 4 119 4 1 0; wait 2; chat m-graveto; cmd claim info; wait 2; chat m-info; wait 15; quit"
c "op Alice"; c "gamemode creative Alice"; c "tp Alice 0.5 120 0.5"
c "fill -10 119 -10 10 119 10 minecraft:stone"; c "fill -10 120 -10 10 125 10 minecraft:air"
c "item replace entity Alice hotbar.2 with minecraft:stick"
for _ in $(seq 100); do grep -q "SENT m-info" "$W/Alice.log" && break; sleep 0.5; done
# visto <marca> <x y z>: o ultimo estado de bloco que o servidor tinha mostrado ali quando a marca passou
visto() { sed "/SENT m-$1\$/q" "$W/Alice.log" | grep "^BLOCK $2 " | tail -1 | cut -d' ' -f5; }
VIDRO=$(visto criou "3 119 5")
acesa() { [ -n "$VIDRO" ] && [ "$(visto "$1" "$2")" = "$VIDRO" ]; }
confere "criou o terreno com a pa" grep -q "Terreno criado" "$W/Alice.log"
PEDRA=$(visto guardou "3 119 5")
confere "guardou a pa: a linha apagou" [ -n "$PEDRA" -a "$PEDRA" != "$VIDRO" ]
confere "e o bloco da linha quebra" bloco "2 119 5" minecraft:air
confere "pegou a pa de novo: a linha voltou" acesa voltou "3 119 5"
confere "clicou no terreno e guardou: a linha apagou" nao acesa clicou "3 119 5"
confere "redimensionou" grep -q "Terreno redimensionado" "$W/Alice.log"
confere "com a pa, a linha esta no lugar novo" acesa aumentou "3 119 7"
confere "redimensionou e guardou: a linha apagou" nao acesa guardou2 "3 119 7"
confere "graveto: diz de quem e" bash -c 'sed -n "/SENT m-guardou2/,/SENT m-graveto/p" "$0" | grep -q "Terreno de"' "$W/Alice.log"
confere "graveto: nao acende a linha" nao acesa graveto "3 119 7"
confere "/claim info ainda mostra a linha" acesa info "3 119 7"
fim
