#!/bin/bash
# Farm de raid (issue #165, patch 0087). Cada caso fica num lugar (x 0, 600, 1200, 1800) com a vila
# no ceu: uma bancada ocupada em (x, 281, 0), numa caixa de vidro com teto em y 284. O terreno
# natural fica a mais de 96 blocos abaixo do centro e nao vale, e vidro nunca e chao de nascer.
#  1. plataforma lisa de pedra (sem grama nem tapete em cima) cercada de agua: a onda nasce nela.
#     Antes o Pumpkin punha os pes dentro do bloco do topo e recusava pedra lisa.
#  2. um unico bloco de pedra em (x-2, 304, -2), num poco de vidro: so o arredondamento para baixo
#     (floor) do jogo oficial alcanca essa coluna, 1 s antes da onda.
#  3. so vidro: na 6a busca sem lugar a raid acaba e a barra some (antes a barra ficava ali).
#  4. o jogador ativa a raid em (x+16, 281, 0), na vila mas longe da bancada; a pedra fica em
#     (x-2..x, 304, -2..0). O centro e a bancada (media dos pontos ocupados da vila), e dali a
#     pedra e alcancada; do jogador, nenhum sorteio cai nela.
# Nos casos 2 e 4 a onda tem ~2% de chance de nao achar a pedra (o mesmo que no jogo oficial) e a
# raid acaba; o teste tenta ate 3 raids. No binario antigo a raid nunca acaba e o teste espera 2 min.
source "$(dirname "$0")/lib.sh"
servidor
bot Raid "wait 1500; quit"
c "difficulty easy"; c "gamerule do_daylight_cycle false"; c "time set 1000"; c "gamemode creative Raid"

# teste "<execute if ...>": "Test passed" ou "Test failed", esperando ate 10 s a resposta do console
# (com a maquina ocupada ela pode passar de 1 s); vazio se a consulta deu erro, e ai nada confere.
teste() {
  local n r; n=$(wc -l < server.log); echo "$1" >&3
  for _ in $(seq 20); do
    r=$(tail -n +$((n + 1)) server.log | grep -oE "Test (passed|failed)" | head -1)
    [ -n "$r" ] && { echo "$r"; return; }
    sleep 0.5
  done
}
e() { [ "$(teste "execute if block $1 $2")" = "Test passed" ]; }

lugar() {
  X=$1; perto="x=$X,y=290,z=0,distance=..64"
  c "tp Raid $X.5 285 0.5"
  carregou() {
    for _ in $(seq 60); do
      sleep 1
      for k in -20 20; do [ "$(teste "execute if loaded $((X + k)) 280 $k")" = "Test passed" ] || continue 2; done
      return
    done
    return 1
  }
  confere "x $X: chunks carregadas" carregou
}
# a vila: so ha vila (e raid) quando o aldeao ocupa a bancada
vila() {
  c "fill $((X - 2)) 280 -2 $((X + 2)) 284 2 minecraft:glass"
  c "fill $((X - 1)) 281 -1 $((X + 1)) 283 1 minecraft:air"
  c "setblock $X 281 0 minecraft:smithing_table"
  confere "x $X: caixa da vila no lugar" e "$X 284 0" minecraft:glass
  c "summon minecraft:villager $((X - 1)).5 281 -0.5"
  ocupou() {
    for _ in $(seq 60); do
      tem "data get entity @e[type=minecraft:villager,$perto,limit=1] Brain.memories" "job_site" && return
      sleep 1
    done
    return 1
  }
  confere "x $X: o aldeao ocupou a bancada (ha vila)" ocupou
}
# poco: pedra em (x1..x2, 304, z1..z2) com vidro embaixo e em volta ate y 306; a onda fica presa nele
poco() {
  c "fill $(($1 - 1)) 304 $(($3 - 1)) $(($2 + 1)) 306 $(($4 + 1)) minecraft:glass"
  c "fill $1 304 $3 $2 304 $4 minecraft:stone"
  c "fill $1 305 $3 $2 306 $4 minecraft:air"
  confere "pedra do poco no lugar" e "$1 304 $3" minecraft:stone
}
# sumiu: a barra da raid (BOSS <id> 0 no log do bot) chegou e saiu (BOSS <id> 1) depois da linha N
sumiu() { tail -n +$((N + 1)) "$W/Raid.log" | awk '$1=="BOSS"{ if($3==0) a[$2]=1; else if($3==1 && ($2 in a)) ok=1 } END{exit !ok}'; }
# a barra da raid chegou ao jogador depois da linha N (a raid comecou)
barra() { tail -n +$((N + 1)) "$W/Raid.log" | grep -q "^BOSS [0-9a-f]* 0$"; }
# onda: Bad Omen (30 s de omen + 15 s de contagem) e espera ate 2 min a onda nascer ou a barra sumir
onda() {
  N=$(wc -l < "$W/Raid.log")
  c "effect give Raid minecraft:bad_omen 600 0"
  for _ in $(seq 120); do
    [ "$(teste "execute if entity @e[type=minecraft:pillager,$perto]")" = "Test passed" ] && return 0
    sumiu && return 1
    sleep 1
  done
  return 1
}
# ate 3 raids: so tenta de novo se a anterior acabou (no jogo oficial tambem acaba se nao acha lugar)
nasceu() { for _ in 1 2 3; do onda && return; sumiu || return 1; done; return 1; }
# posicao (em blocos) de um saqueador no chao (OnGround 1b) perto da vila: px py pz
no_chao() {
  for _ in $(seq 20); do
    local d p
    d=$(q "data get entity @e[type=minecraft:pillager,$perto,limit=1]")
    echo "$d" | grep -qE 'OnGround: ?1b' && p=$(echo "$d" | grep -oE 'Pos: ?\[[^]]*\]' | tail -1) && [ -n "$p" ] || continue
    read -r px py pz <<< "$(echo "$p" | sed 's/Pos://' | tr -d '[]d,' | awk 'function f(v){return v<int(v)?int(v)-1:int(v)} {print f($1), f($2), f($3)}')"
    return
  done
  return 1
}
entre() { [ -n "$1" ] && [ "$1" -ge "$2" ] && [ "$1" -le "$3" ]; }

echo "1. plataforma lisa de pedra cercada de agua"
lugar 0
c "fill $((X - 17)) 279 -17 $((X + 17)) 280 17 minecraft:glass"
c "fill $((X - 16)) 280 -16 $((X + 16)) 280 16 minecraft:water"
c "fill $((X - 12)) 280 -12 $((X + 12)) 280 12 minecraft:stone"
confere "plataforma de pedra no lugar" e "$((X + 12)) 280 12" minecraft:stone
confere "agua em volta" e "$((X + 14)) 280 0" minecraft:water
vila
confere "a onda nasceu" nasceu
confere "a raid comecou (a barra apareceu)" barra
px=; py=; pz=
confere "um saqueador parado no chao" no_chao; echo "  saqueador em ${px:-?} ${py:-?} ${pz:-?}"
confere "nasceu em cima da plataforma (y 281)" entre "$py" 281 281
confere "dentro da plataforma" entre "$px" $((X - 12)) $((X + 12))
confere "dentro da plataforma (z)" entre "$pz" -12 12
confere "embaixo dos pes ha pedra" e "$px 280 $pz" minecraft:stone

echo "2. um unico bloco valido, numa coluna que so o floor alcanca"
lugar 600
c "fill $((X - 4)) 280 -4 $((X + 4)) 280 4 minecraft:glass"
vila
poco $((X - 2)) $((X - 2)) -2 -2
confere "a onda nasceu" nasceu
confere "a raid comecou (a barra apareceu)" barra
px=; py=; pz=
confere "um saqueador parado no chao" no_chao; echo "  saqueador em ${px:-?} ${py:-?} ${pz:-?}"
confere "nasceu no bloco (x)" entre "$px" $((X - 2)) $((X - 2))
confere "nasceu no bloco (z)" entre "$pz" -2 -2
confere "nasceu no bloco (y 305)" entre "$py" 305 305

echo "3. nenhum lugar valido"
lugar 1200
c "fill $((X - 4)) 280 -4 $((X + 4)) 280 4 minecraft:glass"
vila
onda; r=$?
confere "a raid comecou (a barra apareceu)" barra
confere "a onda nao nasceu" test "$r" -eq 1
confere "a raid acabou e a barra sumiu" sumiu
nenhum() { [ "$(teste "execute if entity @e[type=minecraft:pillager,$perto]")" = "Test failed" ]; }
confere "nenhum saqueador na vila" nenhum

echo "4. jogador longe da bancada: o centro e o da vila"
lugar 1800
c "fill $((X - 4)) 280 -4 $((X + 18)) 280 4 minecraft:glass"
vila
poco $((X - 2)) "$X" -2 0
c "tp Raid $((X + 16)).5 281 0.5"
longe() { for _ in $(seq 10); do tem "data get entity Raid Pos" "$((X + 16)).5" && return; done; return 1; }
confere "o jogador esta a 16 blocos da bancada" longe
confere "a onda nasceu" nasceu
confere "a raid comecou (a barra apareceu)" barra
px=; py=; pz=
confere "um saqueador parado no chao" no_chao; echo "  saqueador em ${px:-?} ${py:-?} ${pz:-?}"
confere "nasceu na pedra perto da bancada (x)" entre "$px" $((X - 2)) "$X"
confere "nasceu na pedra perto da bancada (z)" entre "$pz" -2 0
confere "nasceu na pedra perto da bancada (y 305)" entre "$py" 305 305
fim
