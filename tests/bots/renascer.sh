#!/bin/bash
# Renascer na mesma dimensao (upstream PR 5314): o cliente descarta todos os chunks no RESPAWN, entao
# o servidor tem de manda-los de novo. Sem isso o jogador renasce num mundo vazio.
source "$(dirname "$0")/lib.sh"
servidor
MCBOT_META=1 bot Zed "wait 20; counts; wait 8; respawn; wait 10; counts; quit"
sleep 22
c "kill Zed"
sleep 22
chunks() { grep "^COUNTS" "$W/Zed.log" | sed -n "$1p" | grep -o " chunk=[0-9]*" | cut -d= -f2; }
confere "controle: recebeu chunks ao entrar" test "$(chunks 1)" -gt 20
confere "recebeu os chunks de novo ao renascer" test "$(chunks 2)" -gt 20
fim
