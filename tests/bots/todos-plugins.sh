#!/bin/bash
# Os 13 plugins juntos, com as configs do servidor: cadastro, chat, clan, terreno, /trust clan,
# economia, chat de perto, /tpa, tumulo, recompensa e os scripts. Confere pelas respostas no chat.
# Fica em x=1000, z=1000: o spawn e protegido pelo regions.
source "$(dirname "$0")/lib.sh"
servidor basics blocklog claims clans eventos graves login oldpvp perms regions rewards scripts skins
SENHA="bot${RANDOM}x${RANDOM}"  # so para esta rodada
sleep 2
confere "os 13 plugins carregam" test "$(grep -c "Loaded [a-z]* (0" server.log)" -eq 13
bot Alice "wait 4; cmd register $SENHA $SENHA; wait 2; chat ola de alice; wait 1; cmd clan create MVT Minevates; wait 2; cmd clan invite Bob; wait 6; cmd claim criar; wait 2; cmd trust clan; wait 2; cmd balance; wait 2; cmd p perto de voce; wait 2; cmd clantutorial; wait 3; cmd evento; wait 30; quit"
c "op Alice"; c "tp Alice 1000.5 120 1000.5"; c "give Alice minecraft:golden_shovel 1"; sleep 1
c "fill 990 119 990 1020 119 1020 minecraft:stone"; c "fill 990 120 990 1020 125 1020 minecraft:air"
sleep 2
bot Bob "wait 3; cmd register $SENHA $SENHA; wait 6; cmd clan join MVT; wait 6; dig 1002 119 1002; wait 2; cmd tpa Alice; wait 3; chat bob fala; wait 2; cmd grave abrir; wait 25; quit"
c "tp Bob 1003.5 120 1003.5"; c "gamemode creative Bob"
sleep 2
bot Eve "wait 3; cmd register $SENHA $SENHA; wait 20; dig 1001 119 1001; wait 3; chat eve aqui; wait 5; quit"
c "tp Eve 1001.5 120 1001.5"; c "gamemode creative Eve"
sleep 4; confere "o chao da Eve e pedra antes de ela cavar" bloco "1001 119 1001" minecraft:stone
# Com os bots ainda la: depois que saem o chunk descarrega, e toda pergunta sobre bloco responde "failed"
sleep 25; confere "o lugar esta carregado" bloco "1003 119 1003" minecraft:stone
confere "claims: Bob (clan, com /trust clan) quebra no terreno" tem "execute unless block 1002 119 1002 minecraft:stone" "Test passed"
confere "claims: Eve (fora do clan) nao quebra" bloco "1001 119 1001" minecraft:stone
sleep 13
A=$W/Alice.log B=$W/Bob.log E=$W/Eve.log
confere "login: pede cadastro ao entrar" grep -q "Digite /register" "$A"
confere "login: cadastro feito" grep -q "Cadastro feito" "$A"
confere "basics: tutorial de boas-vindas" grep -q "Bem-vindo ao Minevates, Alice" "$A"
confere "basics: tutorial ensina o /claim amigo" grep -q "Deixe amigos construir: /claim amigo" "$A"
confere "rewards: avisa da recompensa diaria" grep -q "recompensa diaria" "$A"
confere "clans: cria o clan" grep -q "Clan \[MVT\] criado" "$A"
confere "clans: convite chega" grep -q "te convidou para o clan \[MVT\]" "$B"
confere "clans: entra no clan" grep -q "Bob entrou no clan" "$A"
confere "clans: chat com a tag do clan" grep -q "\[MVT\] Bob: bob fala" "$E"
confere "basics: chat de perto" grep -q "\[P\].*perto de voce" "$B"
confere "basics: /tpa" grep -q "Pedido enviado para Alice" "$B"
confere "basics: /balance responde" grep -qi "saldo\|pilas" "$A"
confere "scripts: /clantutorial" grep -q "Terreno: /claim amigo cla" "$A"
confere "eventos: /evento responde" grep -qi "evento" <(grep "^CHAT" "$A" | tail -15)
confere "graves: /grave responde" grep -q "\[Graves\]" "$B"
confere "nenhum panic no servidor" nao grep -qi "panic" server.log
fim
