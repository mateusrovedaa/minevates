#!/bin/bash
# Ctrl+Q no resultado da mesa de trabalho (exploit de 15/12): o jogo oficial fabrica e joga fora
# ate acabarem os ingredientes. No Pumpkin o resultado so era recalculado depois, e o laco jogava
# itens no chao para sempre: duplicava e travava o servidor (patch 0040, PR #61).
# Janela da mesa: 0 e o resultado, 1-9 a grade, 37 o primeiro lugar da barra de itens.
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 8; use 2 120 0; wait 2; click 37; wait 1; click 1; wait 1; click 0 1 4; wait 3; closewin; wait 10; quit"
c "tp Zed 0.5 120 0.5"; c "gamemode survival Zed"; sleep 2
c "fill -3 119 -3 3 119 3 minecraft:stone"; c "fill -3 120 -3 3 123 3 minecraft:air"
c "setblock 2 120 0 minecraft:crafting_table"; c "give Zed minecraft:oak_planks 2"
sleep 12
# 2 tabuas dao 2 botoes; com o defeito o servidor trava e nao responde
confere "o servidor continua respondendo" tem "list" "players online"
# Soma os botoes no chao (o fill tambem solta sementes do mato, que nao contam)
botoes() { q "execute as @e[type=minecraft:item] run data get entity @s Item" | grep -o 'count: [0-9]*, id: "minecraft:oak_button"' | awk '{s+=$2} END{print s+0}'; }
confere "Ctrl+Q fez so 2 botoes" test "$(botoes)" = 2
fim
