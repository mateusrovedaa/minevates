#!/bin/bash
# Saldo sem gravar (issue #74): se o basics nao consegue gravar o saldo, recusa a cobranca de outro
# plugin em vez de confirmar. Aqui a pasta dos saldos fica sem permissao de escrita, a Ana tenta
# criar um clan pago, o servidor cai, e na volta o saldo e o clan tem que bater.
# Com o basics antigo: o clan e criado, o saldo em memoria cai para 200, e depois da queda a Ana
# tem o clan e os 500 de volta.
source "$(dirname "$0")/lib.sh"
DADOS=$(mktemp -d)
mkdir "$DADOS/clans"
sed 's/^create-cost = .*/create-cost = 300.0/' "$RAIZ/server/plugins/data/clans/config.toml" > "$DADOS/clans/config.toml"
servidor basics clans
rm -rf "$DADOS"
bot Ana "wait 10; cmd clan create PIL Pilas; wait 15; quit"
sleep 4
c "eco set Ana 500"
confere "saldo inicial 500" tem "balance Ana" "500"
chmod 555 plugins/data/basics/players
for _ in $(seq 30); do grep -q "nao respondeu" "$W/Ana.log" && break; sleep 1; done
confere "basics nao confirmou a cobranca" grep -q "nao respondeu" "$W/Ana.log"
confere "falha de gravacao no log" grep -q "could not write players/" server.log
confere "saldo em memoria continua 500" tem "balance Ana" "500"
# o servidor cai sem salvar nada e volta
chmod 755 plugins/data/basics/players
kill -9 "$SP"; wait "$SP" 2>/dev/null
"$PUMPKIN_BIN" < console.in >> server.log 2>&1 &
SP=$!
for _ in $(seq 120); do [ "$(grep -c "Server is now running" server.log)" -ge 2 ] && break; sleep 1; done
confere "depois da queda: saldo 500" tem "balance Ana" "500"
confere "depois da queda: clan nao existe" nao grep -rq "PIL" plugins/data/clans
fim
