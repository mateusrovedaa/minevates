#!/bin/bash
# Spawners temporarios (issue #47): nem pilas perdidas nem spawner em dobro quando o disco nao grava,
# quando o servidor cai no meio da compra ou quando o arquivo do estado se estraga.
# Nao rode como root: ele grava mesmo com a pasta protegida.
source "$(dirname "$0")/lib.sh"
DADOS=$(mktemp -d); mkdir -p "$DADOS/spawners"
sed -e 's/^kills = .*/kills = 0/' "$RAIZ/server/plugins/data/spawners/config.toml" > "$DADOS/spawners/config.toml"
servidor basics clans spawners
LOG=server.log; PASTA=$W/plugins/data/spawners; ESTADO=$PASTA/spawners.json
trap 'chmod 755 "$PASTA" 2>/dev/null; kill -9 "$SP" 2>/dev/null' EXIT
q() { local n; n=$(wc -l < $LOG); echo "$*" >&3; sleep "${ESPERA:-1}"; tail -n +$((n + 1)) $LOG; }
cai() { kill -9 "$SP"; wait "$SP" 2>/dev/null; }
liga() {
  LOG=server$1.log; "$PUMPKIN_BIN" < console.in > $LOG 2>&1 & SP=$!
  for _ in $(seq 120); do grep -q "Server is now running" $LOG && return; sleep 1; done; echo "nao religou"; exit 2
}
cena() { "$MCBOT" "127.0.0.1:$PORTA" Ana "wait 3; $1; wait 1; quit" > "$W/Ana.log" 2>&1; sleep 1; }
disse() { grep -q -- "$1" "$W/Ana.log"; }
saldo() { python3 - "$W" "$1" <<'PY'
import glob, json, sys
for f in glob.glob(sys.argv[1] + "/plugins/data/basics/players/*.json"):
    d = json.load(open(f))
    if d.get("name") == "Ana": sys.exit(0 if abs(d["balance"] - float(sys.argv[2])) < 0.01 else 1)
sys.exit(1)
PY
}
# conta <issued|active>: quantos ha no arquivo
conta() { [ "$(python3 -c "import json;print(len(json.load(open('$ESTADO'))['$1']))" 2>/dev/null || echo 0)" = "$2" ]; }
COMPRA="cmd spawners; wait 2; click 0; wait 1; click 46; wait 2; closewin; wait 1"

bot Zed "wait 70; quit"; c "gamemode creative Zed"; c "gamerule spawn_mobs false"; c "difficulty peaceful"; c "tp Zed 206.5 120 206.5"; sleep 3
c "fill 192 119 192 208 126 208 minecraft:stone"; c "fill 193 120 193 207 125 207 minecraft:air"
bot Ana "wait 8; quit"; c "gamemode survival Ana"; c "tp Ana 203.5 120 200.5"; c "clear Ana"; c "eco set Ana 5000"; sleep 9

echo "- o disco nao grava"
chmod 555 "$PASTA"; cena "$COMPRA"; chmod 755 "$PASTA"
confere "compra recusada e nada cobrado" eval 'disse "Nada foi cobrado" && saldo 5000'
cena "$COMPRA"; confere "com o disco de volta, compra" eval 'saldo 4500 && conta issued 1'
chmod 555 "$PASTA"; cena "slot 0; place 200 119 200; wait 3"; chmod 755 "$PASTA"
confere "colocar sem poder gravar: recusa" eval 'nao disse "Spawner ligado" && nao bloco "200 120 200" minecraft:spawner && conta issued 1'
cai; liga 2; bot Zed "wait 60; quit"; sleep 4
confere "depois da queda ha um item so e nenhum bloco" eval 'conta issued 1 && conta active 0 && nao bloco "200 120 200" minecraft:spawner'

rm "$PASTA/spawners.copia.json"; mkdir -p "$PASTA/spawners.copia.json/x"; cena "slot 0; place 200 119 200; wait 3"
confere "colocar sem poder gravar a copia: recusa" eval 'nao disse "Spawner ligado" && conta issued 1 && conta active 0'
rm -r "$PASTA/spawners.copia.json"

echo "- queda entre cobrar e entregar"
c "save-all"; sleep 2; cai
python3 - "$ESTADO" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
dono = next(iter(d["issued"].values()))["owner"]
item = {"owner": dono, "mob": "zombie", "minutes": 15}
d["pending"] = [{"code": c, "item": item, "player": "Ana", "before": 5000.0, "price": 500.0} for c in ("paga", "naopaga")]
# dois spawners falharam com a Ana fora, e o tempo deles ja acabou
d["failures"] = [{"owner": dono, "mob": m, "dim": "minecraft:overworld", "pos": [190, 120, z], "ended": True} for z, m in ((190, "zombie"), (191, "cow"))]
# e este falhou, a Ana ja foi avisada, e o servidor reiniciou antes de ele voltar a funcionar
d["active"] = [{"owner": dono, "owner_name": "Ana", "clan": None, "mob": "zombie", "dim": "minecraft:overworld", "pos": [200, 120, 205],
                "left": 900, "warned": False, "notice": {"waiting": True, "failing": True, "works": False}}]
json.dump(d, open(sys.argv[1], "w"))
PY
liga 3; sleep 4
confere "a administracao ve as duas compras" eval 'tem "spawners listar" "spawners compra paga" && tem "spawners listar" "spawners compra naopaga"'
chmod 555 "$PASTA"; q "spawners compra paga vale" > "$W/resposta"; chmod 755 "$PASTA"
confere "sem poder gravar, a decisao nao vale e avisa" eval 'grep -q "nada mudou" "$W/resposta" && tem "spawners listar" "spawners compra paga"'
c "spawners compra paga vale"; c "spawners compra naopaga cancela"; sleep 1
confere "e decide uma a uma" python3 -c "
import json; d=json.load(open('$ESTADO')); assert 'paga' in d['issued'] and 'naopaga' not in d['issued'] and not d['pending']"
confere "e o saldo nao muda" saldo 4500

cena "wait 5"
confere "a falha de um spawner que ja acabou espera o dono voltar" eval 'disse "Zumbi.*já acabou" && disse "Vaca.*já acabou"'
confere "o que volta a funcionar depois do reinicio avisa" eval 'disse "Spawner ligado" && grep -q "Modified block data of 200, 120, 205" $LOG'
cena "wait 5"
confere "e avisa uma vez so" eval 'nao disse "já acabou" && nao disse "Spawner ligado"'
cai; liga 7; cena "wait 5"
confere "nem repete depois de outro reinicio" eval 'nao disse "já acabou" && nao disse "Spawner ligado"'

echo "- arquivo do estado estragado"
cai; cp "$ESTADO" "$W/certo.json"; head -c 40 "$W/certo.json" > "$ESTADO"
liga 4; sleep 3
confere "os itens pagos voltam pela copia" tem "spawners listar" "2 item(ns) vendido"
cai; echo "{}" > "$ESTADO"; liga 6; sleep 3
confere "um estado vazio nao passa por bom" tem "spawners listar" "2 item(ns) vendido"
cai; echo x > "$ESTADO"; echo x > "$PASTA/spawners.copia.json"
liga 5; sleep 3
confere "sem copia boa, o plugin nao liga e nao apaga nada" eval '[ "$(cat "$ESTADO")" = x ] && nao grep -q "Loaded spawners" server5.log'
confere "nenhum panic" nao grep -qi "panic" server.log server2.log server3.log server4.log server5.log server6.log server7.log
fim
