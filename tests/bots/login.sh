#!/bin/bash
# Login: cadastro, senha errada e certa, nada passa antes da senha (chat, comando, quebrar, soltar
# item, andar), sair e voltar rapido, mesmo nome ja online e recarga do plugin.
source "$(dirname "$0")/lib.sh"
servidor login
# entra <log> "<roteiro>": sempre a mesma conta, um log por visita
entra() { "$MCBOT" "127.0.0.1:$PORTA" Eve "$2" > "$W/$1.log" 2>&1 & sleep 1.5; }
# espera "<texto no server.log>": ate 60 s
espera() { for _ in $(seq 120); do grep -q -- "$1" server.log && return 0; sleep 0.5; done; echo "  (nao apareceu: $1)"; return 1; }
entra 1 "wait 10; chat segredo-antes; wait 1; cmd gamemode creative; wait 1; dig 8 119 8 2; wait 1; drop; wait 1; move 3 0 0; wait 20; cmd register senha123 senha123; wait 3; chat depois-ok; wait 1; drop; wait 1; dig 8 119 8 2; wait 2; move 3 0 0; wait 2; cmd gamemode creative; wait 14; quit"
confere "entrou" espera "Eve joined the game"
c "op Eve"; c "tp Eve 8.5 120 8.5"; sleep 3
c "fill 4 119 4 14 119 14 minecraft:dirt"; c "fill 4 120 4 14 124 14 minecraft:air"; c "give Eve minecraft:diamond 1"
sleep 12
ITEM="entity @e[type=minecraft:item,x=8.5,y=120,z=8.5,distance=..8]"
NOLUGAR="execute if entity @a[name=Eve,x=7.5,y=118,z=7.5,dx=1,dy=4,dz=1]"
confere "pediu cadastro" grep -q "register" "$W/1.log"
confere "antes: chat nao sai" nao grep -q "segredo-antes" server.log
confere "antes: comando de op nao roda" tem "execute if entity @a[name=Eve,gamemode=survival]" "Test passed"
confere "antes: nao quebra" bloco "8 119 8" minecraft:dirt
confere "antes: nao solta item" tem "execute unless $ITEM" "Test passed"
confere "antes: nao anda" tem "$NOLUGAR" "Test passed"
confere "antes: conferido antes da senha" nao grep -q "Eve registered" server.log
espera "Eve registered"; sleep 10
# controles: os mesmos atos, depois da senha, tem efeito
confere "depois (controle): chat sai" grep -q "depois-ok" server.log
confere "depois (controle): solta item" tem "execute if $ITEM" "Test passed"
confere "depois (controle): quebra" tem "execute unless block 8 119 8 minecraft:dirt" "Test passed"
confere "depois (controle): anda" tem "execute unless entity @a[name=Eve,x=7.5,y=118,z=7.5,dx=1,dy=4,dz=1]" "Test passed"
confere "depois (controle): comando de op roda" tem "execute if entity @a[name=Eve,gamemode=creative]" "Test passed"
c "gamemode survival Eve"
sleep 12

entra 2 "wait 4; chat sem-senha; cmd login errada999; wait 2; chat apos-errada; dig 9 119 9 2; wait 2; cmd login senha123; wait 2; chat certa-ok; wait 12; quit"
sleep 15
confere "senha errada: avisa" grep -q "Senha errada" "$W/2.log"
confere "sem senha: chat nao sai" nao grep -q "sem-senha" server.log
confere "senha errada: chat nao sai" nao grep -q "apos-errada" server.log
confere "senha errada: nao quebra" bloco "9 119 9" minecraft:dirt
confere "senha certa: chat sai" grep -q "certa-ok" server.log

# sair e voltar em seguida, varias vezes
for i in 1 2 3 4 5 6; do entra "r$i" "wait 1; chat rapido-$i; wait 1; quit"; sleep 1; done
sleep 3
confere "volta rapida: chat nao sai sem senha" nao grep -q "rapido-" server.log
entra 3 "wait 3; cmd login senha123; wait 2; chat ainda-entra; wait 2; quit"
sleep 10
confere "volta rapida: depois a senha certa vale" grep -q "ainda-entra" server.log
sleep 3

# mesmo nome ja online
entra 4 "wait 3; cmd login senha123; wait 9; chat primeiro-segue; wait 2; quit"
sleep 5
entra 5 "wait 3; chat segundo-fala; wait 3; quit"
sleep 12
confere "mesmo nome: a 2a conexao e recusada" grep -q "KICK" "$W/5.log"
confere "mesmo nome: a 2a conexao nao fala" nao grep -q "segundo-fala" server.log
confere "mesmo nome: a 1a continua" grep -q "primeiro-segue" server.log
sleep 3

# troca de mundo e morte depois do login nao pedem a senha de novo. Com session-minutes = 0 (server/plugins/data),
# um id de entidade novo deixaria o jogador preso: isto prova que o id nao muda.
entra 6 "wait 3; cmd login senha123; wait 12; chat outro-mundo; wait 8; respawn; wait 4; chat apos-morte; wait 2; quit"
sleep 7
c "execute in minecraft:the_nether run tp Eve 0.5 100 0.5"; sleep 10
confere "troca de mundo: continua dentro" grep -q "outro-mundo" server.log
c "kill Eve"; sleep 12
confere "morte: continua dentro" grep -q "apos-morte" server.log
sleep 3

# recarga do plugin, com outro .wasm, com gente online e gente entrando no meio: todos digitam a senha
for n in Dentro $(seq -f "Meio%g" 12); do c "auth register $n senha123"; done; sleep 3
"$MCBOT" "127.0.0.1:$PORTA" Dentro "wait 3; cmd login senha123; wait 27; chat GAP-dentro; wait 2; cmd login senha123; wait 2; chat dentro-de-novo; wait 2; quit" > "$W/Dentro.log" 2>&1 &
entra 7 "wait 30; chat GAP-preso; wait 2; cmd login senha123; wait 2; chat solto-recarga; wait 2; quit"
sleep 8
confere "recarga (controle): um ja estava dentro" grep -q "Login feito" "$W/Dentro.log"
# uma secao custom vazia no fim muda os bytes sem mudar o plugin, e o host compila de novo
cp plugins/login.wasm outro.wasm; printf '\000\003\001x\000' >> outro.wasm
c "plugin hotreload enable"; sleep 2
cp outro.wasm plugins/login.wasm
for n in $(seq 12); do
  "$MCBOT" "127.0.0.1:$PORTA" "Meio$n" "wait 12; chat GAP-$n; wait 2; quit" > "$W/Meio$n.log" 2>&1 &
  sleep 0.6
done
sleep 30
confere "recarga (controle): aconteceu" grep -q "Hot-reloading plugin: login" server.log
confere "recarga (controle): os 12 entraram" test "$(grep -c "Meio[0-9]* joined the game" server.log)" -eq 12
confere "recarga: ninguem fala sem senha" nao grep -q "GAP-" server.log
confere "recarga: quem estava preso entra com a senha" grep -q "solto-recarga" server.log
confere "recarga: quem estava dentro entra com a senha" grep -q "dentro-de-novo" server.log

confere "senha fora do log" nao grep -q "senha123\|errada999" server.log
confere "nenhum panic no servidor" nao grep -qi "panicked\|wasm trap" server.log
fim
