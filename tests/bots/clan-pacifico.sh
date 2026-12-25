#!/bin/bash
# Clan pacifico (issue #103): o lider liga com /clan pacifico confirmar; o PvP do clan trava em
# desligado; no terreno dos membros e ate 16 blocos em volta, quem e de fora nao quebra e ve o
# aviso ao entrar; a staff recebe o alerta; fora da faixa, tudo normal; um holograma aparece na
# casa do clan.
source "$(dirname "$0")/lib.sh"
servidor basics claims clans
# Ana: lider (op, para ver o alerta). O /claim criar faz o terreno de -5 a 5 em volta dela.
bot Ana "wait 5; cmd clan create PAZ Paz; wait 2; cmd claim criar; wait 2; cmd clan sethome; wait 1; cmd clan pacifico confirmar; wait 2; cmd clan pvp ligado; wait 2; cmd clan info; wait 40; dig 12 119 2; wait 30; quit"
sleep 2
c "op Ana"; c "tp Ana 0.5 120 0.5"; c "give Ana minecraft:golden_shovel 1"
# Zeca: de fora, no criativo para quebrar na hora
bot Zeca "wait 22; dig 27 119 0; wait 8; dig 14 119 0; wait 2; dig 13 119 1; wait 20; quit"
sleep 2
c "tp Zeca 25.5 120 0.5"; c "gamemode creative Zeca"
# o chao depois que os bots entram (chunk sem jogador por perto nao carrega)
c "fill -30 119 -10 30 119 10 minecraft:stone"; c "fill -30 120 -10 30 125 10 minecraft:air"
sleep 22
confere "PvP do clan pacifico travado" grep -q "Clan pacifico tem o PvP sempre desligado" "$W/Ana.log"
confere "/clan info mostra pacifico" grep -q "Clan pacifico:" "$W/Ana.log"
confere "chao de pedra no lugar" bloco "20 119 0" minecraft:stone
confere "fora da faixa (21+ blocos): Zeca quebra" tem "execute unless block 27 119 0 minecraft:stone" "Test passed"
c "tp Zeca 12.5 120 0.5"
sleep 9
confere "Zeca viu o aviso ao entrar" grep -q "Voce entrou no territorio pacifico do clan \[PAZ\]" "$W/Zeca.log"
confere "na faixa: Zeca nao quebra" bloco "14 119 0" minecraft:stone
confere "na faixa: Zeca nao quebra (outro bloco)" bloco "13 119 1" minecraft:stone
confere "staff recebeu o alerta" grep -q "\[Alerta\].*Zeca tentou mexer no territorio pacifico do \[PAZ\]" "$W/Ana.log"
c "tp Ana 10.5 120 0.5"; c "gamemode creative Ana"
sleep 20
confere "membro quebra na faixa" tem "execute unless block 12 119 2 minecraft:stone" "Test passed"
confere "holograma na casa do clan" tem "holo list" "pacifico_paz"
fim
