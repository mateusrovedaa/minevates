#!/bin/bash
# Visualizacao de terrenos (claims): daltonismo, cla, /claim ver, adjacentes + smooth e protecao real.
source "$(dirname "$0")/lib.sh"
servidor claims clans

c "adjustclaimblocks Alice 10000"
c "adjustclaimblocks Bob 10000"
c "adjustclaimblocks Eve 10000"

# Piso solido plano e limpeza de ar em 2 blocos (< 32.768 blocos cada) ao redor de (0, 120, 0), antes do
# roteiro dos outros. O Pedreiro fica ate o fim: chunk sem jogador por perto descarrega.
bot Pedreiro "wait 180; quit"
c "gamemode creative Pedreiro"; c "tp Pedreiro 10.5 120 10.5"
piso() {
  for _ in $(seq 30); do
    c "fill -50 119 -30 50 119 30 minecraft:stone"
    bloco "0 119 -20" minecraft:stone && bloco "40 119 0" minecraft:stone && return
  done
  return 1
}
confere "piso de pedra no lugar" piso
c "fill -50 120 -30 0 125 30 minecraft:air"
c "fill 1 120 -30 50 125 30 minecraft:air"

# Cada bot cria 2 terrenos (6 no total, dentro do raio) e valida /claim ver ligado -> desligado -> /claim pa.
MCBOT_META=1 bot Alice "wait 4; cmd clan create MVT Minevates; wait 2; cmd clan invite Bob; wait 4; cmd claim 11; wait 8; cmd claim 11; wait 24; counts; cmd claim ver; wait 4; counts; cmd claim ver; wait 3; counts; slot 0; cmd claim pa; wait 2; drop; wait 2; counts; chat fim-da-alice; wait 20; quit"
c "op Alice"; c "tp Alice 0.5 120 -20.5"; c "gamemode creative Alice"

bot Bob "wait 10; cmd clan join MVT; wait 2; cmd claim 11; wait 8; cmd claim 11; wait 32; dig 0 119 -20; wait 30; quit"
c "op Bob"; c "tp Bob 20.5 120 0.5"; c "gamemode creative Bob"

bot Eve "wait 10; cmd claim 11; wait 8; cmd claim 11; wait 30; cmd claim; wait 1; cmd claim max; wait 2; cmd claim confirmar; wait 25; quit"
c "op Eve"; c "tp Eve 40.5 120 0.5"; c "gamemode creative Eve"

# Segunda leva de terrenos (2o terreno de cada bot) apos 15 s
sleep 16
c "tp Alice -20.5 120 -20.5"
c "tp Bob 20.5 120 20.5"
c "tp Eve 40.5 120 -20.5"

# Alice passeia pelos terrenos de Bob (cla) e Eve (outro) para validar a action bar e volta ao centro
sleep 10
c "tp Alice 20.5 120 0.5"; sleep 2
c "tp Alice 40.5 120 0.5"; sleep 2
c "tp Alice 0.5 120 -20.5"

# Antes do dig do Bob (~52s do roteiro), posiciona Bob a 2 blocos da divisa do terreno da Alice
sleep 2
c "tp Bob 0.5 120 -18.5"
c "tp Eve 0.5 120 20.5"   # area livre, para o /claim max

# O bloco so pode ser conferido com o Bob ainda ali: sem jogador perto o chunk descarrega
for _ in $(seq 40); do grep -q "^DUG 0 119 -20" "$W/Bob.log" && break; sleep 1; done
sleep 1
confere "Bob do cla nao quebra no terreno da Alice sem /trust clan (ao alcance)" bloco "0 119 -20" minecraft:stone
confere "Bob foi avisado de quem e o terreno" grep -q "^BAR .*pertence a Alice" "$W/Bob.log"
for _ in $(seq 80); do grep -q "SENT fim-da-alice" "$W/Alice.log" && break; sleep 0.5; done

confere "o roteiro da Alice foi ate o fim" grep -q "SENT fim-da-alice" "$W/Alice.log"
confere "action bar mostra cla MVT e dono Bob" grep -qE "\[Cla .*MVT.*\]" "$W/Alice.log"
confere "action bar mostra Outro e dona Eve" grep -qE "\[Outro\].*Eve" "$W/Alice.log"
confere "comando /claim ver liga e desliga" grep -q "Linhas dos terrenos ligadas" "$W/Alice.log"
confere "comando /claim ver desliga" grep -q "Linhas dos terrenos desligadas" "$W/Alice.log"
# O primeiro COUNTS sai depois que a linha de criar o terreno (20 s) apagou: dali ate o segundo so ha o /claim ver
# ligado, e ate o terceiro, ele desligado. Conta os blocos do piso (y 119, pedra = estado 1) que viraram outra
# coisa na tela da Alice e quantos terminaram como pedra de novo.
vidro() { awk -v quer="$1" '/^COUNTS/{f++} /^BLOCK /&&$3==119&&(f==1||f==2){p=$2" "$4; if(f==1&&$5!=1)on[p]=1; fim[p]=$5}
  END{for(p in on){n++; if(fim[p]==1)v++} exit !(quer=="ligado" ? n>0 : n>0&&v==n)}' "$W/Alice.log"; }
confere "linhas de vidro enviadas com /claim ver ligado" vidro ligado
confere "e cada bloco volta ao normal com ele desligado" vidro desligado
confere "sem particulas: a borda e so de blocos" bash -c '! grep "COUNTS " "$1" | grep -q "particles="' _ "$W/Alice.log"
confere "/claim sozinho mostra o menu" grep -q "Terrenos | saldo: " "$W/Eve.log"
confere "/claim max mostra o maior terreno" grep -q "Maior terreno aqui" "$W/Eve.log"
confere "/claim confirmar cria o terreno da previa" eval 'sed -n "/^SENT .claim confirmar/,\$p" "$W/Eve.log" | grep -q "Terreno criado"'
confere "Pa de Terreno entregue por /claim pa" grep -q "Pa de Terreno" "$W/Alice.log"
confere "Pa de Terreno some ao ser jogada fora" grep -q "Pa de Terreno sumiu" "$W/Alice.log"
fim
