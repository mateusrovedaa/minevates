#!/bin/bash
# Cama no Nether (#146): ao clicar ela explode, e o cliente precisa saber que as duas metades
# sumiram. Antes o servidor apagava a cabeca sem avisar, e ela ficava como bloco fantasma.
# O mcbot imprime cada bloco que o servidor manda ("BLOCK x y z estado"; 0 = ar).
source "$(dirname "$0")/lib.sh"
servidor
N="execute in minecraft:the_nether run"
bot Cama "wait 18; use 2 70 0; wait 4; quit"
sleep 5
c "gamemode creative Cama"
c "$N tp Cama 0.5 70 0.5"
sleep 4   # o tp carrega os chunks do Nether; antes disso o fill responde "not loaded"
c "$N fill -6 69 -6 8 69 6 minecraft:netherrack"; c "$N fill -6 70 -6 8 74 6 minecraft:air"
c "$N setblock 2 70 0 minecraft:red_bed[part=foot,facing=east]"; c "$N setblock 3 70 0 minecraft:red_bed[part=head,facing=east]"
sleep 12
nether() { tem "execute in minecraft:the_nether if block $1 $2" "Test passed"; }
confere "a cama explodiu: pe sumiu no servidor" nether "2 70 0" minecraft:air
confere "a cama explodiu: cabeca sumiu no servidor" nether "3 70 0" minecraft:air
confere "o cliente soube que o pe sumiu" grep -q "^BLOCK 2 70 0 0$" Cama.log
confere "o cliente soube que a cabeca sumiu (#146)" grep -q "^BLOCK 3 70 0 0$" Cama.log
fim
