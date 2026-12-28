#!/bin/bash
# Travadas do tick esperando plugin (issue #95, patches 0057-0059): os 13 plugins do painel, bots
# andando (PlayerMoveEvent), golems na lava (EntityDamageEvent), agua correndo (BlockFromToEvent)
# e blocos quebrados (BlockBreakEvent), por SEGUNDOS (padrao 90), BOTS bots (padrao 6). Mede o
# /perfil e conta as travadas da vigia e os avisos de prazo dos eventos. E medicao: rode com o
# binario velho e o novo e compare a saida.
source "$(dirname "$0")/lib.sh"
SEGUNDOS=${SEGUNDOS:-90}
BOTS=${BOTS:-6}
servidor basics blocklog claims clans eventos graves login oldpvp perms regions rewards scripts skins
c "perfil vigia 2"
c "fill 990 119 990 1030 119 1030 minecraft:stone"; c "fill 990 120 990 1030 130 1030 minecraft:air"
# poco de lava com golems (dano a cada tick de contato)
c "fill 1020 118 1020 1026 118 1026 minecraft:lava"; c "fill 1019 119 1019 1027 121 1027 minecraft:glass hollow"
c "fill 1020 119 1020 1026 119 1026 minecraft:lava"
for i in $(seq 8); do c "summon minecraft:iron_golem 102$((i % 6)).5 119 102$((i / 2)).5"; done
# agua escorrendo: fontes em cima de uma escada de pedra, recolocadas durante o teste
agua() { c "fill 995 125 995 1005 125 995 minecraft:water"; }
passos=""
for _ in $(seq $((SEGUNDOS * 5))); do passos="$passos move 0.2 0 0; wait 0.1; move -0.2 0 0; wait 0.1;"; done
for b in $(seq "$BOTS"); do
  bot "Carga$b" "wait 3; cmd register senha123 senha123; wait 3; $passos quit"
  c "tp Carga$b 100$b.5 120 1010.5"; c "gamemode creative Carga$b"
done
sleep 8
q "perfil" > /dev/null   # zera
fim_em=$(( $(date +%s) + SEGUNDOS ))
while [ "$(date +%s)" -lt "$fim_em" ]; do
  agua; sleep 3
  c "fill 995 125 995 1005 125 995 minecraft:air"; c "fill 990 120 990 1010 124 1000 minecraft:air"
  c "fill 1001 119 1005 1009 119 1005 minecraft:air"; c "fill 1001 119 1005 1009 119 1005 minecraft:stone"
done
R=$(ESPERA=3 q "perfil")
echo "$R" | sed 's/^\[[^]]*\] //' | grep -E "TOTAL do tick|pior tick|iron_golem |^  [0-9.]+ ms " | head -12
echo "  travadas da vigia: $(grep -c '\[vigia\].*parado ha' server.log)"
echo "  ticks lentos: $(grep -c 'tick lento' server.log)"
echo "  prazo de evento estourado: $(grep -c '\[plugins\] prazo' server.log)"
grep -E "\[plugins\] prazo|tick lento" server.log | sed 's/^.*\] //' | head -5
confere "nenhum panic no servidor" nao grep -qi "panic" server.log
fim
