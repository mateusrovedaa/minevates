#!/bin/bash
# DAB (patch 0085, [world.dab]): longe de todos os jogadores o mob escolhe objetivos e roda o
# cérebro só a cada alguns ticks; perto, nada muda. Liga o DAB (DAB=0 desliga) e confere que o
# zumbi perto ataca, o aldeão perto abre a troca, o bicho longe cai (física a cada tick) e o
# zumbi longe acha o aldeão e vai até ele.
# MEDIR=1: em vez dos testes, 300 mobs a 20-120 blocos do bot e o /perfil de 30 s.
source "$(dirname "$0")/lib.sh"
[ "${DAB:-1}" = 1 ] && AJUSTE='/^\[world.dab\]/,/^\[/s/^enabled = false/enabled = true/'
servidor
c "difficulty normal"; c "gamerule spawn_mobs false"
c "time set 18000"
# y de uma entidade (inteiro), vazio se não existe
y_de() { q "data get entity $1 Pos[1]" | grep -o 'data: -\?[0-9]*' | grep -o -- '-\?[0-9]*$'; }
x_de() { q "data get entity $1 Pos[0]" | grep -o 'data: -\?[0-9]*' | grep -o -- '-\?[0-9]*$'; }

if [ "${MEDIR:-0}" = 1 ]; then
  bot Vigia "wait 400; quit"
  sleep 3; c "gamemode creative Vigia"; c "tp Vigia 0.5 120 0.5"; sleep 8
  # Sem arena (encher 250x250 blocos afoga o bot em pacotes): os mobs nascem a y 120 e descem
  # devagar até o chão com queda lenta.
  TIPOS=(villager skeleton creeper cow)
  for i in $(seq 0 299); do
    read -r x z < <(awk -v i="$i" 'BEGIN { r = 20 + (i * 37) % 101; a = i * 2.39996; printf "%d %d", r * cos(a), r * sin(a) }')
    echo "summon minecraft:${TIPOS[$((i % 4))]} $x 120 $z {PersistenceRequired:1b}" >&3
    sleep 0.1
    [ $((i % 25)) = 24 ] && c "effect give @e minecraft:slow_falling 120 0 true"
  done
  sleep 60
  q "perfil" > /dev/null; sleep 30
  R=$(ESPERA=3 q "perfil")
  echo "$R" | sed 's/^\[[^]]*\] //' | grep -E "TOTAL do tick|entidades  |villager|skeleton|creeper|cow" | head -12
  fim; exit
fi

# Perto do jogador: zumbi ataca, aldeão troca.
bot Alvo "wait 60; quit"
bot Troca "wait 14; interact type=143; wait 1; interact type=143; wait 2; quit"
sleep 3
c "fill -10 120 -10 10 120 10 minecraft:stone"
c "gamemode survival Alvo"; c "tp Alvo 0.5 121 0.5"; c "gamemode creative Troca"; c "tp Troca -6.5 121 -6.5 0 0"
# Longe (90 blocos): um aldeão preso e um zumbi a 12 blocos dele; uma vaca caindo.
c "fill 80 120 20 100 120 40 minecraft:stone"; c "fill 80 121 20 100 123 40 minecraft:glass hollow"
c "fill 81 121 21 99 123 39 minecraft:air"
c "summon minecraft:villager 96.5 121 30.5 {PersistenceRequired:1b}"
c "summon minecraft:zombie 84.5 121 30.5 {PersistenceRequired:1b}"
c "summon minecraft:cow 90.5 200 -30.5 {PersistenceRequired:1b}"
# Cela de vidro do aldeão perto, aberta para o Troca.
c "fill -8 121 -6 -6 122 -4 minecraft:glass"; c "fill -7 121 -6 -7 122 -5 minecraft:air"
# O aldeão perto por último: o bot clica no aldeão mais novo que viu.
c "summon minecraft:villager -6.5 121 -5.5 {PersistenceRequired:1b,VillagerData:{profession:\"minecraft:librarian\",level:2,type:\"minecraft:plains\"},Offers:{Recipes:[{buy:{id:\"minecraft:emerald\",count:1},sell:{id:\"minecraft:book\",count:1},maxUses:99}]}}"
sleep 5   # o Troca abre a troca antes de o zumbi perto aparecer
c "summon minecraft:zombie 6.5 121 0.5 {PersistenceRequired:1b}"
Y1=$(y_de "@e[type=minecraft:cow,limit=1]")
echo "  (vaca longe: y 200 -> $Y1)"
confere "bicho longe cai a cada tick (mais de 50 blocos em 6 s)" test "${Y1:-200}" -lt 150
sleep 6
VIDA=$(q "data get entity Alvo Health" | grep -o 'data: [0-9.]*' | grep -o '[0-9.]*$')
echo "  (vida do Alvo: $VIDA)"
confere "zumbi perto ataca o jogador" test "${VIDA%%.*}" -lt 20
confere "aldeão perto abre a troca" grep -q "^WINDOW " "$W/Troca.log"
c "kill @e[type=minecraft:zombie,x=0,y=121,z=0,distance=..30]"
# vida do aldeão longe (0 se morreu ou virou zumbi)
vida_longe() { q "data get entity @e[type=minecraft:villager,x=90,y=121,z=30,distance=..20,limit=1] Health" | grep -o 'data: [0-9]*' | grep -o '[0-9]*$' || echo 0; }
atacado() { for _ in $(seq 10); do [ "$(vida_longe)" -lt 20 ] && return; sleep 4; done; return 1; }
confere "zumbi longe acha o aldeão e ataca" atacado
ZX=$(x_de "@e[type=minecraft:zombie,x=90,y=121,z=30,distance=..20,limit=1]")
echo "  (zumbi longe em x=$ZX, saiu de 84; aldeão longe com vida $(vida_longe))"
fim
