#!/bin/bash
# Spawners temporarios (plugin spawners, issue #47): abates liberam, pilas pagam, o bloco nasce com
# o mob certo, some no fim do tempo, e so o dono coloca e quebra. Um "minuto" aqui dura 4 s.
source "$(dirname "$0")/lib.sh"
DADOS=$(mktemp -d); mkdir -p "$DADOS/spawners"
sed -e 's/^kills = 50/kills = 1/' -e 's/^seconds-per-minute = 60/seconds-per-minute = 4/' \
    -e '1,/min-seconds = 10, max-seconds = 40/s//min-seconds = 2, max-seconds = 3/' \
    "$RAIZ/tests/bots/spawners-catalogo.toml" > "$DADOS/spawners/config.toml"
servidor basics clans claims perms spawners
ZUMBI=${ZUMBI:-154}; ESQUELETO=${ESQUELETO:-118}   # numeros no registro do jogo (26.3)

# cena <nome> "<roteiro>": o bot entra, faz e sai; CENA tem o que ele recebeu
cena() { "$MCBOT" "127.0.0.1:$PORTA" "$1" "wait 3; $2; wait 1; quit" > "$W/cena.log" 2>&1; cat "$W/cena.log" >> "$W/$1.log"; CENA=$W/cena.log; sleep 1; }
disse() { grep -q -- "$1" "$CENA"; }
saldo() { python3 - "$W" "$1" "$2" <<'PY'
import glob, json, sys
for f in glob.glob(sys.argv[1] + "/plugins/data/basics/players/*.json"):
    d = json.load(open(f))
    if d.get("name") == sys.argv[2]:
        sys.exit(0 if abs(d["balance"] - float(sys.argv[3])) < 0.01 else 1)
sys.exit(1)
PY
}
vendidos() { [ "$(python3 -c "import json;print(len(json.load(open('$W/plugins/data/spawners/spawners.json'))['issued']))" 2>/dev/null || echo 0)" = "$1" ]; }
no_bau() { tem "data get entity $1 Inventory" "minecraft:spawner"; }

# sala fechada e escura, longe do spawn do mundo
# Zed fica na sala o teste todo: sem ninguem, o chunk descarrega e o console nao ve o bloco
bot Zed "wait 900; quit"
c "gamemode creative Zed"
c "gamerule spawn_mobs false"; c "difficulty hard"
c "tp Zed 206.5 120 206.5"; sleep 3
c "fill 192 119 192 208 126 208 minecraft:stone"; c "fill 193 120 193 207 125 207 minecraft:air"
sleep 8
# alvo <mob>: 6 s depois de o bot entrar, tira os mobs naturais (o bot ataca o ultimo que viu) e poe um quase morto
alvo() { sleep 6; c "kill @e[type=!minecraft:player]"; sleep 1; c "summon minecraft:$1 202.5 120 200.5 {Health:0.5f,NoAI:1b}"; }
entra() { bot "$1" "wait 8; quit"; c "gamemode survival $1"; c "tp $1 $2"; c "clear $1"; c "eco set $1 $3"; sleep 8; }
entra Ana "203.5 120 200.5" 5000; entra Bia "203.5 120 203.5" 5000

echo "- liberar"
cena Ana "cmd spawners; wait 2; click 0; wait 1; click 46; wait 1"
confere "sem abates, o menu recusa" disse "Abates: 0/1"
confere "e nada foi cobrado nem entregue" eval 'saldo Ana 5000 && vendidos 0'
alvo skeleton &
cena Ana "wait 7; attack type=$ESQUELETO; wait 1; attack type=$ESQUELETO; wait 1; cmd spawners; wait 2; click 0; wait 1"
confere "abate de esqueleto nao conta para zumbi" disse "Abates: 0/1"
for _ in 1 2 3; do
  alvo zombie &
  cena Ana "wait 7; attack type=$ZUMBI; wait 1; attack type=$ZUMBI; wait 1; attack type=$ZUMBI; wait 1; cmd spawners; wait 2; click 0; wait 1"
  disse "Abates: 0/1" || break
done
confere "um abate de zumbi libera" nao disse "Abates: 0/1"
c "kill @e[type=!minecraft:player]"

echo "- comprar"
ESTADO=$W/plugins/data/spawners/spawners.json; gravado() { python3 -c 'import os,sys; s=os.stat(sys.argv[1]); print(s.st_mtime_ns, s.st_ino)' "$ESTADO" 2>/dev/null || echo ausente; }; ANTES=$(gravado)
( sleep 3; c "eco set Ana 499" ) & cena Ana "wait 2; cmd spawners; wait 2; click 0; wait 1; click 46; wait 1"
confere "499 pilas: recusa" disse "precisa de 500 pilas e tem 499"
confere "499 pilas: nao cobra" eval 'saldo Ana 499 && vendidos 0'
confere "499 pilas: nem grava no disco" eval '[ "$(gravado)" = "$ANTES" ]'
( sleep 3; c "eco set Ana 5000"; c "give Ana minecraft:dirt 2304" ) & cena Ana "wait 4; cmd spawners; wait 2; click 0; wait 1; click 46; wait 1"
confere "inventario cheio: recusa sem cobrar" eval 'disse "inventário está cheio" && saldo Ana 5000 && vendidos 0'
( sleep 3; c "clear Ana"; c "eco set Ana 5000" ) & cena Ana "wait 3; cmd spawners; wait 2; click 0; wait 1; click 46; click 46; click 46; wait 2"
confere "tres cliques seguidos compram um so" eval 'saldo Ana 4500 && vendidos 1'
( sleep 4; no_bau Ana && touch "$W/tem-item" ) & cena Ana "wait 5"
confere "o item esta no inventario" test -e "$W/tem-item"

echo "- colocar"
c "clear Bia"; c "kill @e[type=minecraft:item]"   # a terra que nao coube tambem caiu no chao
( sleep 3; c "clear Bia"; c "kill @e[type=minecraft:item]"; sleep 7; for _ in 1 2 3; do c "tp Bia @e[type=minecraft:item,limit=1]"; sleep 1; done; c "tp Bia 203.5 120 203.5" ) & "$MCBOT" "127.0.0.1:$PORTA" Bia "wait 20; place 203 119 201; wait 3; quit" > "$W/Bia.log" 2>&1 &
cena Ana "wait 4; drop; wait 1"
sleep 16
confere "outro jogador nao coloca o item" grep -q "Só quem comprou" "$W/Bia.log"
confere "e o bloco nao aparece" nao bloco "203 120 201" minecraft:spawner
cena Ana "cmd spawners; wait 2; click 53; wait 1"
confere "item pago e perdido volta de graca" eval 'disse "entregue(s) de novo" && saldo Ana 4500'
# resistencia: o zumbi que nasce matava a Ana, e bot morto nao cava nas cenas seguintes
( sleep 3; c "effect give Ana minecraft:resistance 60 4" ) & cena Ana "wait 4; place 200 119 200; wait 6"
confere "o spawner liga" disse "Spawner ligado"
confere "o bloco fica" bloco "200 120 200" minecraft:spawner
confere "o mob e zumbi" tem "execute positioned 200 120 200 if entity @e[type=minecraft:zombie,distance=..12]" "Test passed"
confere "ha um texto, e so um" tem "execute positioned 200 121 200 if entity @e[type=minecraft:text_display,distance=..3]" "Count: 1$"
# no pacifico os zumbis somem e nao matam os bots enquanto eles cavam
c "difficulty peaceful"
picareta() { sleep 3; c "clear $1"; c "give $1 minecraft:diamond_pickaxe"; c "tp $1 203.5 120 200.5"; }
picareta Ana & cena Ana "wait 4; slot 0; dig 200 120 200 3; wait 1"
confere "a primeira quebra so pede confirmacao" disse "solte o bot"
picareta Bia & cena Bia "wait 4; slot 0; dig 200 120 200 3; wait 1"
confere "outro jogador nao quebra" eval 'disse "de outro jogador" && bloco "200 120 200" minecraft:spawner'
c "setblock 200 120 200 minecraft:air"; sleep 3
confere "explosao: o bloco volta" bloco "200 120 200" minecraft:spawner
confere "e volta com o mesmo mob" tem "data get block 200 120 200" "minecraft:zombie"
sleep 45
confere "no fim do tempo o bloco some" nao bloco "200 120 200" minecraft:spawner
cena Ana "wait 4"
confere "e o texto tambem" nao tem "execute positioned 200 121 200 if entity @e[type=minecraft:text_display,distance=..3]" "Test passed"

echo "- limite, copia e quebra"
c "kill @e[type=!minecraft:player]"
( sleep 3; c "clear Ana"; c "eco set Ana 5000" ) & cena Ana "wait 3; cmd spawners; wait 2; click 0; wait 1; click 52; wait 2; click 52; wait 2; closewin; wait 1; slot 0; place 200 119 200; wait 2; slot 1; place 203 119 198; wait 2; slot 0"
confere "dois de 60 min custam 3400" saldo Ana 1600
confere "o segundo ativo e recusado" disse "limite de spawners ativos"
confere "e continua guardado" eval 'vendidos 1 && nao bloco "203 120 198" minecraft:spawner'
c "kill @e[type=minecraft:experience_orb]"; c "kill @e[type=minecraft:item]"
picareta Ana & cena Ana "wait 4; slot 0; dig 200 120 200 3; wait 2; dig 200 120 200 3; wait 3"
confere "a segunda quebra do dono encerra" eval 'disse "Spawner encerrado" && nao bloco "200 120 200" minecraft:spawner'
confere "sem XP e sem item no chao" eval 'nao tem "execute positioned 200 120 200 if entity @e[type=minecraft:experience_orb,distance=..10]" "Test passed" && nao tem "execute positioned 200 120 200 if entity @e[type=minecraft:item,distance=..10]" "Test passed"'
echo "- terreno e loja"
cena Bia "wait 3; cmd claim; wait 3"
picareta Ana & cena Ana "wait 5; cmd spawners; wait 2; click 53; wait 2; closewin; wait 1; slot 1; place 203 119 198; wait 3; slot 0"
confere "no terreno de outro jogador nao coloca" eval 'nao bloco "203 120 198" minecraft:spawner && vendidos 1 && nao disse "Spawner ligado"'
( sleep 4; no_bau Ana && touch "$W/guardado" ) & cena Ana "wait 6"
confere "e o item fica com o dono" test -e "$W/guardado"
cena Ana "cmd shop vantagens; wait 2; click 10; wait 2; click 9; wait 1"
confere "o botao da /shop abre o menu" eval 'disse "WINDOW.*Spawners tempor" && disse "spawner de Enderman"'
confere "nenhum panic" nao grep -qi "panic" server.log
fim
