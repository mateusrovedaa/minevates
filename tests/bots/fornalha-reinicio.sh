#!/bin/bash
# Fornalha mantem o que tem dentro depois de reiniciar o servidor (issue #4853 do Pumpkin).
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 9; place 2 120 0; wait 2; click 30; wait 1; click 0; wait 1; click 31; wait 1; click 1; wait 1; closewin; wait 40; quit"
c "tp Zed 0.5 120 0.5"; c "gamemode survival Zed"; sleep 2
c "fill -3 119 -3 3 119 3 minecraft:stone"; c "fill -3 120 -3 3 123 3 minecraft:air"
c "setblock 2 120 0 minecraft:furnace"; c "give Zed minecraft:raw_iron 8"; c "give Zed minecraft:coal 4"
sleep 30
ANTES=$(q "data get block 2 120 0 Items" | grep -o 'id: "[a-z_:]*"' | sort | tr '\n' ' ')
echo "  antes de reiniciar: $ANTES"
confere "a fornalha recebeu os itens" grep -q "raw_iron\|iron_ingot" <<< "$ANTES"
c "save-all"; sleep 2; echo stop >&3
for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
"$PUMPKIN_BIN" < console.in > server2.log 2>&1 & SP=$!
mv server.log server1.log && ln -s server2.log server.log   # bot() e q leem o server.log
for _ in $(seq 120); do grep -q "Server is now running" server2.log && break; sleep 1; done
bot Zed "wait 15; quit"; c "tp Zed 0.5 120 0.5"; sleep 4
n=$(wc -l < server2.log); echo "data get block 2 120 0 Items" >&3; sleep 1
DEPOIS=$(tail -n +$((n + 1)) server2.log | grep -o 'id: "[a-z_:]*"' | sort | tr '\n' ' ')
echo "  depois de reiniciar: $DEPOIS"
confere "depois de reiniciar continua tudo la" test -n "$ANTES" -a "$ANTES" = "$DEPOIS"
fim
