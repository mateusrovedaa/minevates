#!/bin/bash
# Spawners temporarios (issue #47): dois cliques no mesmo lugar do menu nao compram sem querer, e clans
# diferentes com o mesmo nome nao dividem o limite. Aqui cada clan pode ter um so ativo.
source "$(dirname "$0")/lib.sh"
DADOS=$(mktemp -d); mkdir -p "$DADOS/spawners"
sed -e 's/^kills = .*/kills = 0/' -e 's/^max-per-clan = .*/max-per-clan = 1/' "$RAIZ/server/plugins/data/spawners/config.toml" > "$DADOS/spawners/config.toml"
servidor basics clans spawners
ESTADO=$W/plugins/data/spawners/spawners.json
vendidos() { [ "$(python3 -c "import json;print(len(json.load(open('$ESTADO'))['issued']))" 2>/dev/null || echo 0)" = "$1" ]; }
entra() { bot "$1" "wait 8; quit"; c "gamemode survival $1"; c "tp $1 $2"; c "clear $1"; c "eco set $1 50000"; sleep 9; }
bot Zed "wait 300; quit"; c "gamemode creative Zed"; c "gamerule spawn_mobs false"; c "difficulty peaceful"; c "tp Zed 206.5 120 206.5"; sleep 3
c "fill 192 119 192 208 126 208 minecraft:stone"; c "fill 193 120 193 207 125 207 minecraft:air"
entra Ana "203.5 120 200.5"; entra Bia "203.5 120 203.5"; entra Caio "203.5 120 197.5"

# com a config do servidor, o slot 19 e o Blaze e o 21 e a Bruxa
bot Ana "wait 3; cmd spawners; wait 2; click 19; click 19; wait 2; closewin; wait 2; cmd spawners; wait 2; click 21; click 21; wait 2; quit"; sleep 18
confere "o menu abriu" grep -q "WINDOW.*Spawners tempor" "$W/Ana.log"
confere "dois cliques no mob nao compram" eval 'vendidos 0 && nao grep -q "comprou um spawner" "$W/Ana.log"'

# tags diferentes, nome igual
bot Ana "wait 3; cmd clan create AAA Lobos; wait 2; cmd clan invite Caio; wait 8; cmd spawners; wait 2; click 0; wait 1; click 52; wait 2; closewin; wait 1; slot 0; place 200 119 200; wait 4; quit" &
bot Caio "wait 8; cmd clan join AAA; wait 22; cmd spawners; wait 2; click 0; wait 1; click 52; wait 2; closewin; wait 1; slot 0; place 203 119 195; wait 4; quit"
sleep 45
confere "o clan AAA liga o primeiro" bloco "200 120 200" minecraft:spawner
confere "o segundo do mesmo clan e recusado" eval 'grep -q "limite de spawners ativos do seu clan" "$W/Caio.log" && nao bloco "203 120 195" minecraft:spawner'
bot Bia "wait 3; cmd clan create BBB Lobos; wait 2; cmd spawners; wait 2; click 0; wait 1; click 52; wait 2; closewin; wait 1; slot 0; place 203 119 206; wait 0.2; quit"; sleep 21
confere "outro clan de mesmo nome nao perde a vez" bloco "203 120 206" minecraft:spawner
# a Bia sai antes ou logo depois de o bloco ligar: de um jeito ou de outro, e avisada uma vez so
cp "$W/Bia.log" "$W/Bia1.log"; bot Bia "wait 5; quit"; sleep 7
cp "$W/Bia.log" "$W/Bia2.log"; bot Bia "wait 5; quit"; sleep 7
avisos() { cat "$W/Bia1.log" "$W/Bia2.log" "$W/Bia.log" | grep -c "Spawner ligado"; }
confere "quem saiu logo depois de colocar e avisado ao voltar, uma vez" eval '[ "$(avisos)" = 1 ]'
echo "    avisos: antes de sair $(grep -c "Spawner ligado" "$W/Bia1.log"), ao voltar $(grep -c "Spawner ligado" "$W/Bia2.log")"

# ligou com o dono fora, e depois alguem pos um bloco no lugar: nao pode dizer que esta ligado
entra Duda "203.5 120 203.5"
bot Duda "wait 4; cmd spawners; wait 2; click 0; wait 1; click 52; wait 2; closewin; wait 1; slot 0; place 201 119 205; wait 0.2; quit"; sleep 15
confere "o spawner da Duda esta no lugar" bloco "201 120 205" minecraft:spawner
confere "(e ela saiu antes do aviso)" nao grep -q "Spawner ligado" "$W/Duda.log"
c "setblock 201 120 205 minecraft:stone"; sleep 3; bot Duda "wait 5; quit"; sleep 8
confere "com um bloco no lugar, avisa da obstrucao" grep -q "não pode voltar" "$W/Duda.log"
confere "e nao diz que ligou" nao grep -q "Spawner ligado" "$W/Duda.log"
c "setblock 201 120 205 minecraft:air"; sleep 4; bot Duda "wait 5; quit"; sleep 8
confere "livre de novo, o bloco volta e avisa que ligou" eval 'bloco "201 120 205" minecraft:spawner && grep -q "Spawner ligado" "$W/Duda.log"'
confere "nenhum panic" nao grep -qi "panic" server.log
fim
