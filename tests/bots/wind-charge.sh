#!/bin/bash
# Wind charge (patches 0097 a 0099, issue #220).
# 0097: o wind charge nao acende TNT (no jogo oficial, `BlockBehaviour.onExplosionHit` pula `wasExploded`).
# 0098: onde um plugin barra a explosao (Terreno, spawn, arena), ele ainda estoura e empurra quem jogou, e
#       so quem jogou: blocos, mobs e outros jogadores ficam como estao. Creeper e TNT continuam barrados.
# 0099: a bola sai com o movimento de quem joga somado (`Projectile.shootFromRotation`).
# Sem os patches: o TNT explode, no Terreno e no spawn nada acontece, e a bola sai igual parado ou correndo.
# Todos jogam no mesmo servidor ao mesmo tempo, cada um no seu lugar, para o teste levar cerca de 1 min.
source "$(dirname "$0")/lib.sh"
ESPERA=0.4
servidor regions claims
T0=$SECONDS
ate() { echo $(($1 - SECONDS + T0)); }   # segundos que faltam para o instante $1 do teste
l() { echo "$*" >&3; sleep 0.1; }
JOGA="useitem 0 90"   # para baixo, estoura nos pes de quem joga

# Plataforma de pedra em x z, na altura 149, com uma vela acesa e um suporte de armadura ao lado de quem joga
plataforma() {
  l "fill $(($1 - 6)) 149 $(($2 - 6)) $(($1 + 6)) 149 $(($2 + 6)) minecraft:stone"
  l "fill $(($1 - 6)) 150 $(($2 - 6)) $(($1 + 6)) 154 $(($2 + 6)) minecraft:air"
  l "setblock $(($1 - 1)) 150 $2 minecraft:candle[lit=true]"
  l "summon minecraft:armor_stand $1.5 150 $(($2 - 2)).5"
}
acesa() { bloco "$(($1 - 1)) 150 $2" "minecraft:candle[lit=true]"; }
suporte_parado() { tem "execute positioned $1.5 150 $(($2 - 2)).5 if entity @e[type=minecraft:armor_stand,distance=..0.05]" "Test passed"; }
vezes() { [ "$(grep -c "^$2" "$W/$1.log")" -eq "$3" ]; }   # vezes <bot> <linha> <n>
empurrado() { grep -q "^PUSHED" "$W/$1.log"; }
espera() { for _ in $(seq 60); do grep -q "^USEDITEM" "$W/$1.log" && break; sleep 0.5; done; }
lugares() {
  l "tp Leo 500.5 150 500.5"; l "tp Vera 500.5 150 502.0"
  l "tp Bob 3000.5 150 3000.5"; l "tp Ana 3000.5 150 3002.5"
  l "tp Caio 10.5 150 10.5"; l "tp Tito 800.5 150 800.5"
  l "tp Rui 500.5 180 800.5"; l "tp Ivo 540.5 180 800.5"
}

bot Leo "wait $(ate 34); $JOGA; wait 60; quit"; bot Vera "wait 90; quit"
bot Ana "wait $(ate 26); cmd claim 10; wait 8; $JOGA; wait 60; quit"
bot Bob "wait $(ate 40); $JOGA; wait 60; quit"
bot Caio "wait $(ate 34); $JOGA; wait 60; quit"
bot Tito "wait $(ate 34); $JOGA; wait 60; quit"
bot Rui "wait $(ate 34); useitem 0 0; wait 60; quit"
bot Ivo "wait $(ate 34); move 0 0 0.5; useitem 0 0; wait 60; quit"
for n in Leo Ana Bob Caio Tito Rui Ivo; do l "op $n"; l "give $n minecraft:wind_charge 16"; done
lugares; sleep 4
plataforma 500 500; plataforma 3000 3000; plataforma 10 10; plataforma 800 800
l "setblock 2999 150 3002 minecraft:candle[lit=true]"; l "setblock 801 150 800 minecraft:tnt"
l "fill 498 179 795 542 179 805 minecraft:stone"
lugares
echo "  preparado em $((SECONDS - T0)) s (a primeira jogada e aos 34)"

# Embalo: velocidade em z da bola jogada para o sul; cada bola tem a sua faixa de x
velocidade() {
  local v
  for _ in $(seq 10); do
    v=$(q "data get entity @e[type=minecraft:wind_charge,x=$1,dx=20,y=170,dy=20,z=795,dz=400,limit=1] Motion" | grep -o '\[[^]]*d\]' | tail -1)
    [ -n "$v" ] && break
  done
  echo "$v" | tr -d '[]d ' | cut -d, -f3
}
entre() { awk -v v="$1" -v a="$2" -v b="$3" 'BEGIN{exit !(v != "" && v+0 > a && v+0 < b)}'; }
espera Ivo; PARADO=$(velocidade 490); CORRENDO=$(velocidade 530)
echo "  bola: parado $PARADO, correndo $CORRENDO blocos por tick"
confere "parado, a bola sai a 1,5" entre "$PARADO" 1.4 1.6
confere "correndo a 0,5, a bola sai a 2" entre "$CORRENDO" 1.9 2.1

espera Ana; sleep 1
confere "a Ana criou o Terreno" grep -q "Terreno criado" "$W/Ana.log"
confere "Terreno proprio: estoura" vezes Ana BURST 1
confere "Terreno proprio: empurra quem jogou" empurrado Ana
confere "Terreno proprio: nao empurra a visita" nao empurrado Bob
confere "Terreno proprio: a vela continua acesa" bloco "2999 150 3002" "minecraft:candle[lit=true]"
ANA=$(grep -c "^PUSHED" "$W/Ana.log")
espera Bob; sleep 1
confere "Terreno de outro: estoura" vezes Bob BURST 2   # a da Ana e a dele
confere "Terreno de outro: empurra quem jogou" empurrado Bob
confere "Terreno de outro: nao empurra a dona" vezes Ana PUSHED "$ANA"
confere "Terreno de outro: nao empurra o suporte de armadura" suporte_parado 3000 3000
confere "Terreno de outro: a vela continua acesa" acesa 3000 3000

confere "campo aberto: estoura" vezes Leo BURST 1
confere "campo aberto: empurra quem jogou" empurrado Leo
confere "campo aberto: empurra o outro jogador" empurrado Vera
confere "campo aberto: empurra o suporte de armadura" nao suporte_parado 500 500
confere "campo aberto: apaga a vela" nao acesa 500 500

confere "spawn: estoura" vezes Caio BURST 1
confere "spawn: empurra quem jogou" empurrado Caio
confere "spawn: a vela continua acesa" acesa 10 10
confere "spawn: nao empurra o suporte de armadura" suporte_parado 10 10

confere "ao lado de TNT: estoura uma vez so" vezes Tito BURST 1
confere "o TNT continua no lugar" bloco "801 150 800" minecraft:tnt
confere "e nao explodiu" bloco "801 149 800" minecraft:stone

# Creeper e TNT continuam barrados, no Terreno e no spawn
l "summon minecraft:creeper 3003.5 150 3003.5 {ignited:1b,Fuse:10}"; l "summon minecraft:tnt 3003.5 150 2997.5 {fuse:10}"
l "summon minecraft:creeper 13.5 150 13.5 {ignited:1b,Fuse:10}"; l "summon minecraft:tnt 13.5 150 7.5 {fuse:10}"; sleep 3
confere "creeper no Terreno continua barrado" bloco "3003 149 3003" minecraft:stone
confere "TNT no Terreno continua barrado" bloco "3003 149 2997" minecraft:stone
confere "creeper no spawn continua barrado" bloco "13 149 13" minecraft:stone
confere "TNT no spawn continua barrado" bloco "13 149 7" minecraft:stone
fim
