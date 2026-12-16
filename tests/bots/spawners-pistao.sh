#!/bin/bash
# Spawners temporarios (issue #47) e pistoes: o Pumpkin deixa um pistao empurrar o spawner (o jogo oficial
# nao), e cada empurrao deixaria uma copia no mundo, porque o plugin poe o bloco de volta no lugar.
source "$(dirname "$0")/lib.sh"
DADOS=$(mktemp -d); mkdir -p "$DADOS/spawners"
sed -e 's/^kills = .*/kills = 0/' "$RAIZ/server/plugins/data/spawners/config.toml" > "$DADOS/spawners/config.toml"
servidor basics clans spawners
bot Zed "wait 200; quit"; c "gamemode creative Zed"; c "gamerule spawn_mobs false"; c "difficulty peaceful"; c "tp Zed 206.5 120 206.5"; sleep 3
c "fill 192 119 192 208 126 208 minecraft:stone"; c "fill 193 120 193 207 125 207 minecraft:air"
bot Ana "wait 8; quit"; c "gamemode survival Ana"; c "tp Ana 203.5 120 200.5"; c "clear Ana"; c "eco set Ana 50000"; sleep 9
bot Ana "wait 4; cmd spawners; wait 2; click 0; wait 1; click 52; wait 2; closewin; wait 1; slot 0; place 200 119 200; wait 4; quit"; sleep 18
confere "o spawner esta no lugar" bloco "200 120 200" minecraft:spawner
SP_B=minecraft:spawner
liga() { c "setblock $1 minecraft:redstone_block"; sleep 3; }
# copias: ha algum spawner em volta, fora do lugar certo?
copias() { for p in "201 120 200" "202 120 200" "200 120 201" "200 120 199" "201 121 200" "199 120 200"; do bloco "$p" $SP_B && return 0; done; return 1; }

c "setblock 196 120 196 minecraft:piston[facing=east]"; c "setblock 197 120 196 minecraft:stone"; liga "195 120 196"
confere "pistao longe da fila funciona" bloco "198 120 196" minecraft:stone
c "setblock 199 120 200 minecraft:piston[facing=east]"; liga "198 120 200"
confere "pistao nao empurra o spawner" eval 'bloco "200 120 200" $SP_B && nao copias'
c "fill 198 120 200 199 120 200 minecraft:air"
c "setblock 200 121 200 minecraft:slime_block"; c "setblock 199 121 200 minecraft:piston[facing=east]"; liga "198 121 200"
confere "nem arrasta com bloco de slime" eval 'bloco "200 120 200" $SP_B && nao copias'
c "fill 198 121 200 202 121 200 minecraft:air"
# pistao grudento ja estendido com a cabeca encostada no spawner: ao desligar, puxaria
c "setblock 198 120 200 minecraft:sticky_piston[facing=east]"; liga "197 120 200"; c "setblock 197 120 200 minecraft:air"; sleep 3
confere "nem puxa ao recolher" eval 'bloco "200 120 200" $SP_B && nao copias'
c "fill 197 120 200 199 120 200 minecraft:air"
# o que nao mexe no spawner continua funcionando, mesmo perto dele
c "setblock 196 122 204 minecraft:piston[facing=east]"; c "setblock 197 122 204 minecraft:slime_block"; liga "195 122 204"
confere "slime sem ligacao com o spawner e empurrado" bloco "198 122 204" minecraft:slime_block
c "setblock 198 120 200 minecraft:piston[facing=east]"; liga "197 120 200"; c "setblock 197 120 200 minecraft:air"; sleep 3
confere "pistao comum, que nao puxa, recolhe" bloco "199 120 200" minecraft:air
confere "nenhum panic" nao grep -qi "panic" server.log
fim
