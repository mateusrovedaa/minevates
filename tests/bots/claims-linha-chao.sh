#!/bin/bash
# Linha do terreno (claims) no chao de verdade: capim e copa de arvore nao seguram a linha, que fica no
# bloco de baixo; uma camada de neve da lugar a um tapete.
source "$(dirname "$0")/lib.sh"
servidor claims

bot Alice "wait 8; cmd claim 11; wait 6; cmd claim ver; wait 60; quit"
c "op Alice"; c "gamemode creative Alice"; c "tp Alice 0.5 120 0.5"
c "fill -10 119 -10 10 119 10 minecraft:grass_block"; c "fill -10 120 -10 10 126 10 minecraft:air"
c "setblock 5 120 1 minecraft:short_grass"; c "setblock 5 120 2 minecraft:snow"; c "setblock 5 124 -1 minecraft:oak_leaves"
for _ in $(seq 60); do grep -q "Linhas dos terrenos ligadas" "$W/Alice.log" && break; sleep 0.5; done; sleep 4
# ultimo <x y z>: o ultimo estado de bloco que o servidor mostrou para a Alice ali
ultimo() { grep "^BLOCK $1 " "$W/Alice.log" | tail -1 | cut -d' ' -f5; }
VIDRO=$(ultimo "5 119 0")
confere "linha no chao liso" [ -n "$VIDRO" ]
confere "capim: a linha fica no bloco de baixo" [ "$(ultimo "5 119 1")" = "$VIDRO" ]
confere "copa de arvore: a linha fica no chao" [ "$(ultimo "5 119 -1")" = "$VIDRO" ]
confere "copa de arvore: nada e desenhado na folha" [ "$(ultimo "5 124 -1")" != "$VIDRO" ]
confere "neve: tapete no lugar da camada" bash -c 'sed -n "/Terreno criado/,\$p" "$0" | grep -q "^BLOCK 5 120 2 "' "$W/Alice.log"
confere "neve: o chao debaixo nao muda" [ "$(ultimo "5 119 2")" != "$VIDRO" ]
confere "o capim de verdade continua la" bloco "5 120 1" minecraft:short_grass
fim
