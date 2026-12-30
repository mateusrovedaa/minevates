#!/bin/bash
# Mural dos Contribuidores (#208): os comandos do tools/mural.py montam a estante dentro da area
# protegida do spawn, e clicar na placa manda no chat o link de quem esta nela.
source "$(dirname "$0")/lib.sh"
RAFAEL=https://www.linkedin.com/in/rafael-miotti; CAMILO=https://www.linkedin.com/in/jo%C3%A3o-camilo-mallmann/
export MCBOT_FIND=$RAFAEL,$CAMILO
servidor basics regions claims
bot Ana "wait 25; use 1 122 1; wait 2; use 2 122 1; wait 2; dig 1 122 1 1; dig 1 123 0 1; wait 3; quit"; ANA=$!
sleep 3
c "gamemode survival Ana"
c "setblock 3 119 4 minecraft:stone"; c "tp Ana 3.5 120 4.5 180 0"; sleep 2
# ja havia uma placa de outra madeira: a nova tem de ficar com o texto
c "setblock 1 122 0 minecraft:bookshelf"; c "setblock 1 122 1 minecraft:dark_oak_wall_sign[facing=south]"
python3 "$RAIZ/tools/mural.py" 0 120 0 | while IFS= read -r l; do echo "$l" >&3; sleep 0.1; done
sleep 2
confere "cabeca do zohael em cima da estante" bloco "1 123 0" "minecraft:player_head[rotation=8]"   # 8 = olha para o sul, como a placa
confere "a cabeca leva o nick" tem "data get block 1 123 0" zohael
confere "placa da fileira de baixo" tem "data get block 1 120 1" GustavoRizzonKlein
confere "sem cabeca em cima dela (nick desconhecido)" bloco "1 121 0" minecraft:air
confere "teclado RGB: 14 almofadas" [ "$(q 'execute as @e[type=minecraft:cushion,tag=mural] run data get entity @s Color' | grep -c 'entity data: ')" = 14 ]
confere "teclado: 30 teclas" [ "$(q 'execute as @e[type=minecraft:block_display,tag=mural] run data get entity @s Pos' | grep -c 'entity data: ')" = 30 ]
confere "teclado: 30 letras" [ "$(q 'execute as @e[type=minecraft:text_display,tag=mural] run data get entity @s Pos' | grep -c 'entity data: ')" = 30 ]
confere "lampada da tecla acesa" bloco "0 119 2" "minecraft:redstone_lamp[lit=true]"
wait "$ANA"   # o bot ja clicou, tentou quebrar e saiu
# o mcbot imprime nick e link em qualquer ordem (campos do NBT); o cliente mostra o nick antes
confere "o clique mandou o aviso no chat" grep -Eq "^CHAT (zohael: abrir o LinkedIn|abrir o LinkedInzohael: )" Ana.log
confere "o aviso leva o link clicavel" grep -q "^FOUND $RAFAEL in chat" Ana.log
confere "link com acento codificado (%) chega inteiro" grep -qF "FOUND $CAMILO in chat" Ana.log
confere "um aviso por clique" [ "$(grep -c 'abrir o LinkedIn' Ana.log)" = 2 ]
bot Olho "wait 15; quit"; sleep 2; c "tp Olho 3.5 120 4.5"; sleep 2
confere "jogador nao quebra a placa" bloco "1 122 1" minecraft:birch_wall_sign
confere "jogador nao quebra a cabeca" bloco "1 123 0" minecraft:player_head
fim
