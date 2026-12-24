#!/bin/bash
# Reprodução de carga de uma farm de ferro: quatro pods (zumbi em barco, três
# aldeões vendo-o) e dois jogadores a ~130 blocos. Imprime o /perfil de 30 s.
# Uso: PUMPKIN_BIN=... PORTA=25701 bash tests/bots/ferro-perf.sh
source "$(dirname "$0")/lib.sh"
servidor

# Os dois jogadores deixam a área dentro de simulation_distance=10, sem
# participarem da entidade/IA do pod.
bot VigiaA "wait 180; quit"
bot VigiaB "wait 180; quit"
if [ "${MEDIR_PORTAO:-0}" = 1 ]; then
  # Pacotes reais de UseItemOn, não setblock pelo console: é esse caminho que
  # continha os travamentos observados no servidor.
  bot Portao "wait 60; use -32 62 -2; wait .5; use -32 62 -2; wait .5; use -32 62 -2; wait .5; use -32 62 -2; wait .5; use -32 62 -2; wait .5; use -32 62 -2; wait .5; use -32 62 -2; wait .5; use -32 62 -2; wait .5; use -32 62 -2; wait .5; use -32 62 -2; wait 20; quit"
fi
sleep 5
c "gamemode creative VigiaA"; c "gamemode creative VigiaB"
c "tp VigiaA 130 90 0"; c "tp VigiaB -130 90 0"
if [ "${MEDIR_PORTAO:-0}" = 1 ]; then c "gamemode creative Portao"; c "tp Portao -32.5 62 -1.5"; fi
c "difficulty hard"; c "gamerule spawn_mobs false"; c "time set 1000"
c "kill @e[type=!minecraft:player]"

pod() {
  local x=$1 z=$2 barco=${3:-oak_boat}
  # Aldeões ficam em uma cela aberta para o zumbi e separados do barco por vidro:
  # há LOS, mas não há caminho possível até eles.
  c "fill $((x-5)) 61 $((z-5)) $((x+5)) 66 $((z+5)) minecraft:glass"
  # O teto opaco mantém o zumbi persistente vivo de dia, como na instalação
  # subterrânea, sem esconder os aldeões pela parede lateral de vidro.
  c "fill $((x-5)) 66 $((z-5)) $((x+5)) 66 $((z+5)) minecraft:stone"
  c "fill $((x-4)) 62 $((z-4)) $((x+4)) 65 $((z+4)) minecraft:air"
  c "fill $((x-1)) 62 $((z-4)) $((x+1)) 65 $((z-2)) minecraft:air"
  # Parede de vidro: vêem o zumbi, mas nem ele alcança os aldeões nem estes
  # entram no barco durante a janela de perfil.
  c "fill $((x-4)) 62 $((z-2)) $((x+4)) 65 $((z-2)) minecraft:glass"
  # Geometria da farm real: o piso dos aldeões é água. O patch 0042 deve
  # permitir a tentativa de golem mesmo nesse piso.
  c "fill $((x-4)) 61 $((z-1)) $((x+4)) 61 $((z+4)) minecraft:water"
  # O comando summon em y=61 ajusta a entidade para dentro do piso de vidro.
  # y=62 deixa o barco apoiado acima dele e mantém os quatro zumbis vivos.
  if [ "${CALMO:-0}" != 1 ]; then
    c "summon minecraft:${barco} $x 62 $((z-3))"
    c "summon minecraft:zombie $x 62 $((z-3)) {PersistenceRequired:1b}"
    c "ride @e[type=minecraft:zombie,x=$x,y=62,z=$((z-3)),distance=..2,limit=1] mount @e[type=minecraft:${barco},x=$x,y=62,z=$((z-3)),distance=..2,limit=1]"
  fi
  # A instalação real tem três aldeões por pod (12 no total), não nove.
  for dx in -2 0 2; do
    c "summon minecraft:villager $((x+dx)) 61 $((z+1)) {PersistenceRequired:1b}"
  done
}

pod -32 -32 oak_boat
pod 32 -32 oak_boat
pod -32 32 oak_boat
pod 32 32 jungle_boat
sleep 15
# Deixa a fila de comandos acabar antes de zerar o acumulador. O intervalo
# seguinte contém apenas os quatro pods e os dois vigias, sem spawn natural.
q "perfil" > /dev/null
sleep 3
q "perfil" > /dev/null
sleep 30
R=$(ESPERA=2 q "perfil")
echo "$R" | sed 's/^\[[^]]*\] //'
if [ "${MEDIR_PORTAO:-0}" = 1 ]; then
  # Mede separadamente a rajada de dez cliques sem misturar os 30 s da farm.
  q "perfil" > /dev/null
  sleep 12
  G=$(ESPERA=2 q "perfil")
  echo "== clique de portão (10 alterações)"
  echo "$G" | sed 's/^\[[^]]*\] //'
fi
if [ "${CALMO:-0}" != 1 ]; then
  confere "os quatro zumbis existem" tem "execute if entity @e[type=minecraft:zombie]" "Count: 4"
  confere "perfil aponta entidades em série" grep -q "minecart/montado/pacifico.*100" <<< "$R"
fi
fim
