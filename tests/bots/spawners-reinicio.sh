#!/bin/bash
# Spawners temporarios (issue #47) depois de reinicio, de queda (kill -9) e com o chunk descarregado:
# o spawner continua, o tempo nao volta ao comeco e o bloco nunca fica para sempre.
source "$(dirname "$0")/lib.sh"
DADOS=$(mktemp -d); mkdir -p "$DADOS/spawners"
sed -e 's/^kills = .*/kills = 0/' -e 's/^seconds-per-minute = 60/seconds-per-minute = 4/' \
    "$RAIZ/server/plugins/data/spawners/config.toml" > "$DADOS/spawners/config.toml"
servidor basics clans spawners
LOG=server.log
# as respostas do console vao para o log da execucao atual
q() { local n; n=$(wc -l < $LOG); echo "$*" >&3; sleep "${ESPERA:-1}"; tail -n +$((n + 1)) $LOG; }
liga() {
  LOG=server$1.log; "$PUMPKIN_BIN" < console.in > $LOG 2>&1 & SP=$!
  for _ in $(seq 120); do grep -q "Server is now running" $LOG && return; sleep 1; done; echo "nao religou"; exit 2
}
falta() { q "spawners listar" | grep -oE "faltam [0-9]+:[0-9]+" | tail -1 | sed 's/faltam //' | awk -F: '{print $1*60+$2}'; }
ativos() { tem "spawners listar" "] $1 spawner(s) ativo"; }
entre() { [ -n "$1" ] && [ "$1" -ge "$2" ] && [ "$1" -le "$3" ]; }
texto() { tem "execute positioned $1 if entity @e[type=minecraft:text_display,distance=..3]" "Count: 1$"; }
# compra <slot da duracao> e poe em cima de <x y z>; fica mais 4 s
compra() { "$MCBOT" "127.0.0.1:$PORTA" Ana "wait 4; cmd spawners; wait 2; click 0; wait 1; click $1; wait 2; closewin; wait 1; slot 0; place $2; wait 4; quit" > "$W/Ana.log" 2>&1; }

bot Zed "wait 60; quit"; c "gamemode creative Zed"; c "gamerule spawn_mobs false"; c "difficulty peaceful"; c "tp Zed 206.5 120 206.5"; sleep 3
c "fill 192 119 192 208 126 208 minecraft:stone"; c "fill 193 120 193 207 125 207 minecraft:air"
bot Ana "wait 8; quit"; c "gamemode survival Ana"; c "tp Ana 203.5 120 200.5"; c "clear Ana"; c "eco set Ana 50000"; sleep 9

echo "- reinicio normal (60 min = 240 s)"
compra 52 "200 119 200"
A=$(falta); confere "comecou (faltam $A s)" entre "$A" 200 240
echo stop >&3; for _ in $(seq 40); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
liga 2
bot Zed "wait 40; quit"; sleep 8
B=$(falta); confere "o tempo continua de onde parou (faltam $B s)" entre "$B" $((A - 40)) "$A"
confere "o bloco continua" bloco "200 120 200" minecraft:spawner
confere "com o mesmo mob" tem "data get block 200 120 200" "minecraft:zombie"
sleep 16
confere "e um texto so" texto "200 121 200"

echo "- queda logo depois de colocar, em cima de uma camada de neve"
c "spawners remover Ana"; sleep 2; confere "remover tira o bloco" nao bloco "200 120 200" minecraft:spawner
c "setblock 200 120 200 minecraft:snow"; sleep 1; confere "ha neve no lugar" bloco "200 120 200" minecraft:snow
c "save-all"; sleep 3
compra 52 "200 119 200"
confere "colocou de novo" grep -q "Spawner ligado" "$W/Ana.log"
kill -9 "$SP"; wait "$SP" 2>/dev/null
liga 3
bot Zed "wait 400; quit"; c "gamemode creative Zed"; sleep 8
confere "o spawner pago nao se perde" ativos 1
confere "e o bloco esta la" bloco "200 120 200" minecraft:spawner
confere "com o mob certo" tem "data get block 200 120 200" "minecraft:zombie"
D=$(falta); confere "sem passar do prazo (faltam $D s)" entre "$D" 150 240

echo "- acaba e cai antes de o chunk ser salvo"
c "setblock 200 120 200 minecraft:air"; sleep 3; confere "(ha um spawner para salvar)" bloco "200 120 200" minecraft:spawner
c "save-all"; sleep 3    # no disco, o chunk tem o spawner
c "spawners remover Ana"; sleep 3; confere "saiu" nao bloco "200 120 200" minecraft:spawner
kill -9 "$SP"; wait "$SP" 2>/dev/null
# como se o servidor tivesse passado 15 minutos sem ninguem por perto
python3 - "$W/plugins/data/spawners/spawners.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
for l in d["removing"]: l["gone"] = 895
json.dump(d, open(sys.argv[1], "w"))
PY
liga 4; sleep 10
bot Zed "wait 60; quit"; sleep 10
confere "(o chunk esta carregado)" bloco "200 119 200" minecraft:stone
confere "o bloco nao volta para sempre" nao bloco "200 120 200" minecraft:spawner

echo "- o tempo acaba com o chunk descarregado (15 min = 60 s)"
compra 46 "200 119 200"
confere "colocou" grep -q "Spawner ligado" "$W/Ana.log"
sleep 62
confere "ninguem por perto: acabou" ativos 0
bot Zed "wait 30; quit"; sleep 6
confere "(o chunk esta carregado)" bloco "200 119 200" minecraft:stone
confere "quem chega nao acha o bloco" nao bloco "200 120 200" minecraft:spawner
confere "nem o texto" nao tem "execute positioned 200 121 200 if entity @e[type=minecraft:text_display,distance=..3]" "Test passed"
confere "nenhum panic" nao grep -qi "panic" server.log server2.log server3.log server4.log
fim
