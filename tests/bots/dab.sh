#!/bin/bash
# DAB (patch 0085, [world.dab]): longe de todos os jogadores o mob escolhe objetivos e roda o
# cérebro só a cada alguns ticks; perto, nada muda. Liga o DAB (DAB=0 desliga) e confere que o
# zumbi perto ataca, o aldeão perto abre a troca, o bicho longe cai (física a cada tick), a vaca
# longe na água fica no fundo com DAB e boia sem ele (o DAB tem efeito) e o zumbi longe acha o
# aldeão e o ataca.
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
# O Troca tenta abrir a troca uma vez por segundo; o teste espera a janela com prazo.
ROT="wait 3"; for _ in $(seq 40); do ROT="$ROT; interact type=145; wait 1"; done
bot Alvo "wait 90; quit"
bot Troca "$ROT; quit"
sleep 3
c "fill -10 120 -10 10 120 10 minecraft:stone"
c "gamemode survival Alvo"; c "tp Alvo 0.5 121 0.5"; c "gamemode creative Troca"; c "tp Troca -6.5 121 -6.5 0 0"
# Cela de vidro do aldeão perto, aberta para o Troca. O bot clica no aldeão mais novo que viu.
c "fill -8 121 -6 -6 122 -4 minecraft:glass"; c "fill -7 121 -6 -7 122 -5 minecraft:air"
c "summon minecraft:villager -6.5 121 -5.5 {PersistenceRequired:1b,VillagerData:{profession:\"minecraft:librarian\",level:2,type:\"minecraft:plains\"},Offers:{Recipes:[{buy:{id:\"minecraft:emerald\",count:1},sell:{id:\"minecraft:book\",count:1},maxUses:99}]}}"
janela() { for _ in $(seq 30); do grep -q "^WINDOW " "$W/Troca.log" && return 0; sleep 1; done; return 1; }
confere "aldeão perto abre a troca" janela
c "summon minecraft:zombie 6.5 121 0.5 {PersistenceRequired:1b}"
# Longe (90 a 110 blocos), sem alvo nem exceção: uma vaca caindo e uma vaca no fundo de uma coluna
# de água de 5 blocos. Quem a faz subir é o objetivo de nadar (SwimGoal, pula em 80% dos ticks):
# sem DAB ela boia; com DAB o objetivo roda uma vez por segundo e ela fica no fundo.
# A vaca que cai morre da queda: mede aos 2 s, ainda no ar.
c "summon minecraft:cow 90.5 200 -30.5 {PersistenceRequired:1b}"; sleep 1.5
Y1=$(y_de "@e[type=minecraft:cow,x=90,y=150,z=-30,distance=..60,limit=1]")
c "fill 88 100 -62 93 106 -57 minecraft:glass"; c "fill 89 101 -61 92 105 -58 minecraft:water"
c "summon minecraft:cow 90.5 101 -59.5 {PersistenceRequired:1b}"
sleep 8   # menos que os 15 s de ar: a vaca que se afoga leva dano e passa a pensar a cada tick
YA=$(y_de "@e[type=minecraft:cow,x=90,y=103,z=-60,distance=..6,limit=1]")
echo "  (vaca longe: y 200 -> $Y1 em 2 s; vaca na água: y $YA, fundo 101, água até 106)"
confere "bicho longe cai a cada tick (mais de 30 blocos em 2 s)" test "${Y1:-200}" -lt 170
if [ "${DAB:-1}" = 1 ]; then
  confere "DAB: a vaca longe na água nada uma vez por segundo e fica no fundo" test "${YA:-999}" -le 102
else
  confere "sem DAB: a vaca longe na água nada a cada tick e boia" test "${YA:-0}" -ge 104
fi
VIDA=$(q "data get entity Alvo Health" | grep -o 'data: [0-9.]*' | grep -o '[0-9.]*$')
echo "  (vida do Alvo: $VIDA)"
confere "zumbi perto ataca o jogador" test "${VIDA%%.*}" -lt 20
c "kill @e[type=minecraft:zombie,x=0,y=121,z=0,distance=..30]"
# Longe: um aldeão preso numa caixa de vidro e um zumbi a 12 blocos dele.
c "fill 80 120 20 100 120 40 minecraft:stone"; c "fill 80 121 20 100 123 40 minecraft:glass hollow"
c "fill 81 121 21 99 123 39 minecraft:air"
c "summon minecraft:villager 96.5 121 30.5 {PersistenceRequired:1b}"
ALDEAO="@e[type=minecraft:villager,x=90,y=121,z=30,distance=..20,limit=1]"
# vida do aldeão longe; vazio se a resposta não traz a vida (não achou o aldeão ou outra coisa)
vida_longe() { q "data get entity $ALDEAO Health" | grep -o 'entity data: [0-9.]*f' | grep -o '[0-9]*' | head -1; }
V0=$(vida_longe)
confere "o aldeão longe existe com vida cheia" test "${V0:-0}" -eq 20
c "summon minecraft:zombie 84.5 121 30.5 {PersistenceRequired:1b}"
# Atacado: vida abaixo de 20, ou o aldeão sumiu e há um zumbi-aldeão na caixa (conversão).
# Resposta sem vida e sem zumbi-aldeão é falha, não ataque.
atacado() {
  local v
  for _ in $(seq 30); do
    v=$(vida_longe)
    if [ -n "$v" ]; then [ "$v" -lt 20 ] && return 0
    else tem "execute if entity @e[type=minecraft:zombie_villager,x=90,y=121,z=30,distance=..20]" "Count: 1"; return; fi
    sleep 2
  done
  return 1
}
confere "zumbi longe acha o aldeão e ataca" atacado
ZX=$(x_de "@e[type=minecraft:zombie,x=90,y=121,z=30,distance=..20,limit=1]")
echo "  (zumbi longe em x=$ZX, saiu de 84; aldeão longe com vida $(vida_longe))"
fim
