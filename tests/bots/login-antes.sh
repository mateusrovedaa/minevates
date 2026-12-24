#!/bin/bash
# antes do /login nada passa (chat, comando, quebrar, soltar item, andar); depois passa.
# Sessao nao e herdada (session-minutes = 0). Senha nao aparece no log.
source "$(dirname "$0")/lib.sh"
servidor login
bot Eve "wait 10; chat segredo-antes; wait 1; cmd gamemode creative; wait 1; dig 8 119 8 2; wait 1; drop; wait 1; move 3 0 0; wait 6; cmd register senha123 senha123; wait 3; chat depois-ok; wait 1; drop; wait 1; dig 8 119 8 2; wait 40; quit"
c "op Eve"; c "tp Eve 8.5 120 8.5"; sleep 3
c "fill 4 119 4 14 119 14 minecraft:dirt"; c "fill 4 120 4 14 124 14 minecraft:air"; c "give Eve minecraft:diamond 1"
sleep 14
confere "pediu cadastro" grep -q "register" "$W/Eve.log"
confere "antes: chat nao sai" nao grep -q "segredo-antes" server.log
confere "antes: comando de op nao roda" tem "execute if entity @a[name=Eve,gamemode=survival]" "Test passed"
confere "antes: nao quebra" bloco "8 119 8" minecraft:dirt
confere "antes: nao solta item" nao tem "execute if entity @e[type=minecraft:item,x=8.5,y=120,z=8.5,distance=..8]" "Test passed"
confere "antes: nao anda" nao tem "execute if entity @a[name=Eve,x=10.5,y=118,z=7.5,dx=2,dy=4,dz=2]" "Test passed"
sleep 14
confere "depois (controle): chat sai" grep -q "depois-ok" server.log
sleep 2   # o bot solta o item 1 s depois do chat; fica online ate o fim das conferencias (item de chunk descarregado nao aparece)
confere "depois (controle): solta item" tem "execute if entity @e[type=minecraft:item,x=8.5,y=120,z=8.5,distance=..8]" "Test passed"
confere "depois (controle): quebra" nao bloco "8 119 8" minecraft:dirt
confere "senha fora do log" nao grep -q "senha123" server.log
sleep 30
# mesma conta de novo, sem senha
bot Eve "wait 6; chat sem-senha; wait 1; dig 9 119 9 2; wait 5; quit"
sleep 11
confere "volta: pede login" grep -qi "login" "$W/Eve.log"
confere "volta: chat nao sai sem senha" nao grep -q "sem-senha" server.log
confere "volta: nao quebra sem senha" bloco "9 119 9" minecraft:dirt
sleep 4
fim
