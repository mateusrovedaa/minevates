#!/bin/bash
# Config antigo (claims): um config.toml de antes das linhas mostra as linhas de vidro, e a chave de
# emergencia (claim-lines = false e /claims reload) tira todas com o servidor ligado, sem particulas no lugar.
source "$(dirname "$0")/lib.sh"
DADOS=$(mktemp -d); mkdir "$DADOS/claims"
grep -vE '^(view-radius|adjacent-margin|center-markers|claim-lines|border-always) ' \
  "$RAIZ/server/plugins/data/claims/config.toml" > "$DADOS/claims/config.toml"
servidor claims
rm -rf "$DADOS"
MCBOT_META=1 bot Alice "wait 8; cmd claim criar 11; wait 3; cmd claim ver; wait 2; counts; wait 5; counts; chat passo-1; wait 10; counts; wait 5; counts; chat passo-2; wait 1; quit"
c "op Alice"; c "gamemode creative Alice"; c "tp Alice 0.5 120 0.5"
c "fill -10 119 -10 10 119 10 minecraft:stone"; c "fill -10 120 -10 10 126 10 minecraft:air"
ate() { for _ in $(seq 120); do grep -q "^CHAT .*$1" "$W/Alice.log" && return; sleep 0.5; done; return 1; }
ultimo() { grep "^BLOCK 5 119 0 " "$W/Alice.log" | tail -1 | cut -d' ' -f5; }
conta() { grep "^COUNTS" "$W/Alice.log" | sed -n "$1p" | grep -q "particles="; }
confere "Alice criou o terreno e ligou as linhas" ate passo-1
VIDRO=$(ultimo)
confere "config antigo: sem particulas" nao conta 2
CFG=plugins/data/claims/config.toml
confere "config antigo: a opcao nova entrou ligada no arquivo" grep -q "^claim-lines = true" $CFG
sed 's/^claim-lines = .*/claim-lines = false/' $CFG > cfg.tmp && mv cfg.tmp $CFG
confere "/claims reload" tem "claims reload" "recarregada"
confere "o roteiro foi ate o fim" ate passo-2
confere "com false: o vidro saiu da tela" eval '[ -n "$VIDRO" ] && [ "$(ultimo)" != "$VIDRO" ]'
confere "com false: nenhuma particula no lugar" nao conta 4
fim
