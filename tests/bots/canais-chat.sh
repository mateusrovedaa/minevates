#!/bin/bash
# Canais de chat (#60): [P] e o padrao, /g, /p e /cc trocam o canal ou enviam uma mensagem so,
# /chats explica, silenciado nao fala no clan e o canal volta ao Perto ao entrar de novo.
# Nas 3 primeiras mensagens no Perto, quem nao escolheu canal e avisado disso e do /g.
# O chat do clan respeita o /ignore e a permissao clans:use.
# Ana e Bia ficam perto (clan AAA); Caio fica longe, no clan; Duda fica longe, sem clan.
source "$(dirname "$0")/lib.sh"
servidor basics clans
c "gamerule spawn_mobs false"
c "fill 990 119 990 1020 119 1020 minecraft:stone"
bot Ana "wait 4; cmd clan create AAA; wait 1; cmd clan invite Bia; wait 1; cmd clan invite Caio; wait 14; chat um-perto; wait 1; cmd g dois-global; wait 1; chat tres-perto; wait 1; cmd cc quatro-clan; wait 1; cmd clan c cinco-clan; wait 1; cmd g; wait 1; chat seis-global; wait 1; cmd cc; wait 1; chat sete-clan; wait 1; cmd p oito-perto; wait 1; chat nove-clan; wait 1; cmd chats; wait 10; chat dez-mudo; wait 1; cmd cc onze-mudo; wait 1; cmd clan c doze-mudo; wait 1; quit"
bot Bia "wait 8; cmd clan join AAA; wait 25; cmd ignore Caio; wait 75; quit"
bot Caio "wait 8; cmd clan join AAA; wait 20; cmd cc caio-um; wait 6; cmd cc caio-dois; wait 10; cmd cc caio-tres; wait 1; cmd cc; wait 33; quit"
bot Duda "wait 18; cmd cc; wait 1; chat duda-perto; wait 70; quit"
c "tp Ana 1000.5 120 1000.5"; c "tp Bia 1003.5 120 1003.5"; c "tp Caio 3000.5 200 3000.5"; c "tp Duda -3000.5 200 3000.5"
A=$W/Ana.log B=$W/Bia.log C=$W/Caio.log D=$W/Duda.log
for _ in $(seq 60); do grep -q "caio-dois" "$A" && break; sleep 1; done
c "perm Caio clans:use false"
for _ in $(seq 60); do grep -q "Canais de chat" "$A" && break; sleep 1; done
sleep 2; c "mute Ana 10m"
sleep 18
cp "$A" "$W/Ana1.log"   # o bot de novo com o mesmo nome escreve por cima
c "unmute Ana"
bot Ana "wait 4; cmd chats; wait 1; chat volta-1; wait 1; chat volta-2; wait 1; chat volta-3; wait 1; chat volta-4; wait 3; quit"; sleep 14
avisos() { [ "$(grep -c "^CHAT.*Você está falando no \[P\] Perto.*/g" "$2")" = "$1" ]; }
confere "padrao e o Perto: Bia ouve" grep -q "\[P\].*Ana: um-perto" "$B"
confere "padrao e o Perto: Duda, longe, nao ouve" nao grep -q "um-perto" "$D"
confere "/g <msg> chega a todos" grep -q "\[G\].*Ana: dois-global" "$D"
confere "/g <msg> nao troca o canal" nao grep -q "tres-perto" "$D"
confere "/cc <msg> chega ao clan longe" grep -q "\[C\].*\[AAA\].*quatro-clan" "$C"
confere "/cc <msg> nao chega a quem e de fora" nao grep -q "quatro-clan" "$D"
confere "/clan c continua valendo" grep -q "\[C\].*cinco-clan" "$C"
confere "/g sozinho troca para o Global" grep -q "\[G\].*seis-global" "$D"
confere "/cc sozinho troca para o Clan" grep -q "\[C\].*sete-clan" "$C"
confere "chat do clan nao vaza" nao grep -q "sete-clan\|nove-clan" "$D"
confere "/p <msg> so para perto" grep -q "\[P\].*oito-perto" "$B"
confere "/p <msg> nao chega longe" nao grep -q "oito-perto" "$C"
confere "/p <msg> nao troca o canal" grep -q "\[C\].*nove-clan" "$C"
confere "silenciado nao fala no clan" nao grep -q "dez-mudo\|onze-mudo\|doze-mudo" "$B"
confere "antes do /ignore, Bia ouve o Caio" grep -q "caio-um" "$B"
confere "depois do /ignore, Bia nao ouve o Caio no clan" nao grep -q "caio-dois" "$B"
confere "quem nao ignorou continua ouvindo" grep -q "\[C\].*caio-dois" "$W/Ana1.log"
confere "sem clans:use, /cc nao envia" nao grep -q "^CHAT.*caio-tres" "$C" "$W/Ana1.log" "$B"
confere "sem clans:use, /cc nao troca o canal" nao grep -q "no canal \[C\]" "$C"
confere "sem clans:use, /cc avisa" grep -qi "permiss" "$C"
confere "sem clan, /cc avisa" grep -q "não está em nenhum clan" "$D"
confere "sem ninguem perto, avisa do /g" grep -q "Para falar com todos: /g" "$D"
confere "sem ninguem perto, ninguem recebe" nao grep -q "duda-perto" "$B"
confere "sem ninguem perto, o aviso diz o canal" grep -q "Você falou no \[P\] Perto e ninguém" "$D"
confere "avisa do Perto ate escolher um canal" avisos 2 "$W/Ana1.log"
confere "ao entrar de novo, Bia ouve as 4 mensagens" grep -q "volta-4" "$B"
confere "avisa do Perto so nas 3 primeiras" avisos 3 "$A"
confere "/chats mostra o canal atual" grep -q "o seu agora: \[C\] Clan" "$W/Ana1.log"
confere "ao entrar de novo, volta ao Perto" grep -q "o seu agora: \[P\] Perto" "$A"
confere "nenhum panic no servidor" nao grep -qi "panic" server.log
fim
