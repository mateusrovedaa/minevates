#!/bin/bash
# Pa de Terreno na fornalha, na bigorna e no funil (claims). Pela tela, ela nao entra. Pelo funil ela chega: com o
# inventario cheio, fechar a tela com a pa no mouse a derruba sem avisar o plugin. A fornalha entao a apaga e nao sai
# pepita. A pa de ouro comum continua derretendo (Con), e a fornalha que apagou uma pa continua funcionando.
# No Crafter (Cri), duas pas viravam uma pa comum "consertada", que derrete: ele tambem apaga a Pa de Terreno.
# A Nina deixa a dela numa fornalha apagada do Nether, nas mesmas coordenadas da do Con: derreter uma nao mexe na outra.
source "$(dirname "$0")/lib.sh"
servidor claims basics   # com outro plugin ouvindo os cliques, o Pumpkin nao diz ao claims qual e o item
passo() { for _ in $(seq 160); do grep -q "SENT $2\$" "$W/$1.log" && return 0; sleep 0.5; done; return 1; }
dentro() { local i; for i in 1 2 3; do q "data get block $1 Items" | grep "has the following" && return; done; }
eve() { local i; for i in 1 2 3; do q "data get entity Eve Inventory" | grep "has the following" && return; done; }

# Funil: cada um numa cela em cima de um funil ligado a uma fornalha com carvao
N="execute in minecraft:the_nether run"
FECHA="wait 3; click 36 0 0; wait 1; chat no-mouse; wait 10; closewin; wait 1; chat fechou; wait 25; quit"
bot Pri "wait 14; cmd claim pa; $FECHA"; bot Bia "wait 13; cmd claim pa; $FECHA"; bot Con "wait 12; $FECHA"; bot Cri "wait 11; cmd claim pa; $FECHA"; bot Nina "wait 10; cmd claim pa; ${FECHA/wait 25/wait 45}"   # so ela segura o chunk do Nether
echo "tp Pri 20.5 121 0.5" >&3; echo "tp Bia 30.5 121 0.5" >&3; echo "tp Con 40.5 121 0.5" >&3; echo "tp Cri 50.5 121 0.5" >&3; echo "gamemode creative Nina" >&3; echo "$N tp Nina 40.5 121 0.5" >&3; sleep 2   # criativo: chega dentro da pedra
for b in "Pri 20 furnace" "Bia 30 blast_furnace" "Con 40 furnace" "Cri 50 crafter"; do
  read -r nome x forno <<< "$b"
  for cmd in "fill $((x - 1)) 118 -1 $((x + 1)) 124 1 minecraft:glass" "fill $x 121 0 $x 123 0 minecraft:air" "setblock $x 119 0 minecraft:$forno" \
    "setblock $x 120 0 minecraft:hopper[facing=down]" "item replace block $x 119 0 container.1 with minecraft:coal 8" \
    "gamemode survival $nome" "tp $nome $x.5 121 0.5"; do echo "$cmd" >&3; sleep 0.1; done
done
for cmd in "fill 39 118 -1 41 124 1 minecraft:glass" "fill 40 121 0 40 123 0 minecraft:air" "setblock 40 119 0 minecraft:furnace" "setblock 40 120 0 minecraft:hopper[facing=down]" \
  "gamemode survival Nina" "tp Nina 40.5 121 0.5"; do echo "$N $cmd" >&3; sleep 0.1; done
c "item replace entity Con hotbar.0 with minecraft:golden_shovel"
c "item replace block 50 119 0 container.1 with minecraft:golden_shovel[damage=5]"; c "setblock 44 119 0 minecraft:crafter"   # controle: 2 comuns
for i in 0 1; do c "item replace block 44 119 0 container.$i with minecraft:golden_shovel[damage=5]"; done
for b in Nina Cri Con Bia Pri; do passo $b no-mouse; echo "give $b minecraft:dirt 2304" >&3; done
for b in Nina Cri Con Bia Pri; do passo $b fechou; done; sleep 2; dentro "20 119 0" > pri.txt
nether() { local i; for i in 1 2 3; do q "$N data get block 40 119 0 Items" | grep "has the following" && return; done; }
nether > nina.txt; confere "e a fornalha do Nether" grep -q claim_shovel nina.txt
confere "a pa chegou a fornalha pelo funil" grep -q claim_shovel pri.txt
dentro "50 119 0" > cri.txt; confere "e ao Crafter" grep -q claim_shovel cri.txt
echo "setblock 50 118 0 minecraft:redstone_block" >&3; echo "setblock 44 118 0 minecraft:redstone_block" >&3

# Telas: Eve tenta com shift, tecla numerica e mouse. A pa comum dela entra na bigorna: o teste chegou la.
bot Eve "wait 9; cmd claim pa; wait 2; slot 8; wait 1
; place 2 120 0; wait 2; click 30 0 1; wait 0.5; click 0 0 2; wait 0.5; click 1 0 2; wait 0.5; click 30 0 0; wait 0.5; click 0 0 0; wait 1; chat fornalha; wait 6; closewin; wait 1
; place 2 120 2; wait 2; click 31 0 1; wait 1; click 30 0 1; wait 0.5; click 1 0 2; wait 0.5; click 30 0 0; wait 0.5; click 1 0 0; wait 1; chat bigorna; wait 6; closewin; wait 1
; place 2 120 -2; wait 2; click 32 0 1; wait 0.5; click 0 0 2; wait 0.5; click 32 0 0; wait 0.5; click 0 0 0; wait 1; chat funil; wait 8; closewin; quit"
for cmd in "fill -4 119 -4 4 119 4 minecraft:stone" "fill -4 120 -4 4 124 4 minecraft:air" "setblock 2 120 0 minecraft:furnace" "setblock 2 120 2 minecraft:anvil" \
  "setblock 2 120 -2 minecraft:hopper" "gamemode survival Eve" "tp Eve 0.5 120 0.5"; do echo "$cmd" >&3; sleep 0.1; done
sleep 9; dentro "20 119 0" > pri.txt; dentro "30 119 0" > bia.txt; dentro "40 119 0" > con.txt
c "item replace block 20 119 0 container.0 with minecraft:raw_iron"; c "item replace entity Eve hotbar.1 with minecraft:golden_shovel[damage=20]"
confere "controle: a pa de ouro comum virou pepita" grep -q gold_nugget con.txt
nether > nina.txt; confere "derreter a pa comum nao apagou a pa da fornalha do Nether" grep -q claim_shovel nina.txt
dentro "50 119 0" > cri.txt; q "data get block 44 119 0" | grep minecraft:crafter > comuns.txt   # vazio, ele nao tem Items
confere "controle: o Crafter conserta duas pas comuns" eval '[ -s comuns.txt ] && ! grep -q golden_shovel comuns.txt'
confere "Crafter: a Pa de Terreno foi apagada e a comum ficou" eval 'grep -q golden_shovel cri.txt && ! grep -q claim_shovel cri.txt'
for b in "pri fornalha" "bia alto-forno"; do
  # O alto-forno e rapido demais para ver a pa la dentro: o carvao gasto (8 -> 7) prova que ela chegou
  confere "${b#* }: a pa chegou e nao saiu pepita" eval "grep -q 'count: 7, id: .minecraft:coal' ${b% *}.txt && ! grep -q gold_nugget ${b% *}.txt"
  confere "${b#* }: a pa foi apagada" eval "grep -q coal ${b% *}.txt && ! grep -q golden_shovel ${b% *}.txt"
done
passo Eve fornalha; eve > eve.txt; dentro "2 120 0" > tela.txt
confere "a Eve tem as duas pas" [ "$(grep -o minecraft:golden_shovel eve.txt | wc -l)" -eq 2 ]
confere "tela da fornalha: a pa continua com a Eve" eval 'grep -q claim_shovel eve.txt && [ -s tela.txt ] && ! grep -q golden_shovel tela.txt'
passo Eve bigorna; eve > eve.txt
confere "bigorna: a pa de ouro comum entrou, a Pa de Terreno nao" eval '[ "$(grep -o minecraft:golden_shovel eve.txt | wc -l)" -eq 1 ] && grep -q claim_shovel eve.txt'
confere "a fornalha que apagou a pa continua derretendo o resto" eval 'dentro "20 119 0" | grep -q iron_ingot'
passo Eve funil; eve > eve.txt; dentro "2 120 -2" > tela.txt
confere "tela do funil: a pa continua com a Eve" eval 'grep -q claim_shovel eve.txt && [ -s tela.txt ] && ! grep -q golden_shovel tela.txt'
confere "as 3 telas abriram" [ "$(grep -c '^WINDOW ' Eve.log)" = 3 ]
fim
