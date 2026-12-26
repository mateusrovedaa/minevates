#!/bin/bash
# Pocao e vida ao mudar de mundo (patch 0090): o jogo comeca de novo sem os efeitos, e o servidor precisa
# mandar todos outra vez, como no jogo oficial. Antes o icone sumia da tela por ate 30 segundos (de
# 30 em 30 o servidor repete cada efeito) e o efeito continuava valendo. O portal tambem enchia a vida.
source "$(dirname "$0")/lib.sh"
servidor
bot Vai "wait 26; respawn; wait 8; quit"
sleep 2
c "gamemode survival Vai"; c "gamerule minecraft:natural_health_regeneration false"; c "damage Vai 6"
NETHER="execute in minecraft:the_nether run"   # um quarto vazio la, para nada machucar o Vai
c "$NETHER forceload add 0 0"; c "$NETHER fill 0 99 0 3 103 3 minecraft:stone"; c "$NETHER fill 1 100 1 2 102 2 minecraft:air"
c "forceload add 0 0"; c "fill 0 149 0 3 149 3 minecraft:stone"
c "effect give Vai minecraft:speed 600 1"; c "effect give Vai minecraft:night_vision 600"
renasceu() { grep -c "^RESPAWN$" "$W/Vai.log"; }
vida() { tem "data get entity Vai Health" "data: $1f"; }
# quantos efeitos diferentes chegaram depois do ultimo renascimento
efeitos() { awk '$1=="RESPAWN"{split("",e)} $1=="EFFECT"{e[$3]=1} END{n=0; for(k in e)n++; print n}' "$W/Vai.log"; }
for _ in $(seq 8); do [ "$(efeitos)" -eq 2 ] && break; sleep 1; done
confere "controle: os dois efeitos chegam" test "$(efeitos)" -eq 2
confere "controle: esta machucado" vida 14
c "execute in minecraft:the_nether run tp Vai 1.5 100 1.5"; sleep 4
confere "controle: foi para o Nether" test "$(renasceu)" -eq 1
confere "no Nether os dois continuam na tela" test "$(efeitos)" -eq 2
confere "o portal nao cura" vida 14
c "effect clear Vai minecraft:speed"
c "execute in minecraft:overworld run tp Vai 1.5 150 1.5"; sleep 4
confere "controle: voltou para o Overworld" test "$(renasceu)" -eq 2
confere "de volta, so o que ainda vale aparece" test "$(efeitos)" -eq 1
c "kill Vai"; for _ in $(seq 20); do [ "$(renasceu)" -ge 3 ] && break; sleep 1; done; sleep 1
confere "quem morre renasce com a vida cheia" vida 20
fim
