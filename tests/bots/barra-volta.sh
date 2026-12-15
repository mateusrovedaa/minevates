#!/bin/bash
# Barra de evento depois de sair e voltar (patch 0036, issue #58). Quem saia durante um evento relampago e
# voltava nao recebia a barra de novo, mas recebia as atualizacoes dela: o jogo caia com "Packet
# handling error" (BossHealthOverlay) e caia de novo a cada volta, ate o evento acabar.
source "$(dirname "$0")/lib.sh"
servidor eventos
c "evento iniciar drop-duplo 5"
bot Zed "wait 6; quit"
sleep 9
bot Zed "wait 8; quit"
sleep 10
# Toda atualizacao (2 vida, 3 titulo, 4 estilo, 5 flags) tem de vir depois do "0 add" da mesma barra
orfa() { awk '$1=="BOSS"{ if($3==0) tem[$2]=1; else if($3==1) delete tem[$2]; else if(!($2 in tem)) {print; achou=1} } END{exit !achou}' "$W/Zed.log"; }
confere "a volta recebe a barra do evento" grep -q "^BOSS [0-9a-f]* 0$" "$W/Zed.log"
confere "nenhuma atualizacao de barra que o jogo nao tem" nao orfa
c "evento parar"
fim
