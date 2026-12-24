#!/bin/bash
# /daily: aberta duas vezes (fechar a anterior nao esquece a nova) o clique coleta; fechada, o
# clique em outra janela nao coleta.
source "$(dirname "$0")/lib.sh"
servidor rewards
bot Ana "wait 8; cmd daily; wait 3; cmd daily; wait 3; click 0; wait 4; closewin; wait 2; quit"
bot Bia "wait 8; cmd daily; wait 3; closewin; wait 2; click 0; wait 4; quit"
sleep 26
confere "reaberta: o clique coleta" grep -q "^CHAT.*Dia 1:" "$W/Ana.log"
confere "fechada: o clique nao coleta" nao grep -q "^CHAT.*Dia 1:" "$W/Bia.log"
fim
