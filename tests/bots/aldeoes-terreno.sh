#!/bin/bash
# Aldeao fazendeiro colhe e replanta dentro de terreno (claims) como fora dele.
source "$(dirname "$0")/lib.sh"
servidor claims
bot Alice "wait 6; cmd claim criar; wait 150; quit"
c "op Alice"; c "tp Alice 0.5 125 0.5"; c "give Alice minecraft:golden_shovel 1"; c "gamemode creative Alice"
sleep 3
plantacao() {  # $1 = x0: trigo maduro em x0..x0+4, z -2..2, agua no meio, composteira e aldeao
  local x0=$1
  c "fill $((x0-2)) 118 -5 $((x0+6)) 118 5 minecraft:stone"
  c "fill $((x0-2)) 119 -5 $((x0+6)) 124 5 minecraft:air"
  c "fill $((x0-2)) 119 -5 $((x0+6)) 119 5 minecraft:grass_block"
  c "fill $x0 119 -2 $((x0+4)) 119 2 minecraft:farmland[moisture=7]"
  c "setblock $((x0+2)) 119 0 minecraft:water"
  c "fill $x0 120 -2 $((x0+4)) 120 2 minecraft:wheat[age=7]"
  c "setblock $((x0+2)) 120 0 minecraft:air"
  c "setblock $((x0+2)) 120 4 minecraft:composter"
  c "summon minecraft:villager $((x0+2)).5 120 3.5"
}
c "time set 1000"; c "gamerule do_daylight_cycle false"
plantacao -2    # dentro do terreno da Alice
plantacao 30    # fora
sleep 120
colhidos() {  # quantos pes de trigo nao estao mais maduros na plantacao que comeca em $1
  local n=0 x z
  for x in $(seq "$1" $(($1 + 4))); do for z in -2 -1 0 1 2; do
    ESPERA=0.3 tem "execute unless block $x 120 $z minecraft:wheat[age=7]" "Test passed" && n=$((n + 1))
  done; done
  echo $((n - 1))  # o meio e agua
}
D=$(colhidos -2); F=$(colhidos 30); echo "  colhidos: dentro $D, fora $F"
confere "aldeao colhe fora do terreno" test "$F" -gt 0
confere "aldeao colhe dentro do terreno" test "$D" -gt 0
fim
