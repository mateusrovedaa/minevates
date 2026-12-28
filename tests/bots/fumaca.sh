#!/bin/bash
# Teste de fumaca do deploy automatico: o binario liga com os nossos plugins (os de plugins-patch/),
# todos carregam e nada entra em panico em 20 s. Roda no Linux do GitHub e no Mac.
source "$(dirname "$0")/lib.sh"
ps=$(ls "$WASM_DIR"/*.wasm | xargs -n1 basename | sed -E 's/(-[0-9.]+)?-minevates\.wasm$|\.wasm$//' | sort -u)
servidor $ps
sleep 20
confere "os $(echo $ps | wc -w | tr -d ' ') plugins carregam" test "$(grep -c "Loaded [a-z]* (0" server.log)" -eq "$(echo $ps | wc -w)"
confere "nenhum panic" nao grep -qi "panic" server.log
fim
