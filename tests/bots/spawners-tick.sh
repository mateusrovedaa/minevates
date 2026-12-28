#!/bin/bash
# Mede o tick com um spawner de cada classe da primeira versao (vaca, cubo de magma, bruxa, afogado)
# ligados juntos, no ritmo do config.toml. A: mobs ficam (teto de 6). B: mobs morrem a cada 5 s (farm).
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 3000; quit"
c "gamemode creative Zed"; c "difficulty hard"; c "gamerule spawn_mobs false"
c "tp Zed 0.5 121 0.5"; sleep 3
sala() { # sala <x> <z> <mob> <minS> <maxS> <count> <chao> <meio>
  local x=$1 z=$2
  c "fill $((x-6)) 119 $((z-6)) $((x+6)) 128 $((z+6)) minecraft:stone"
  c "fill $((x-5)) 119 $((z-5)) $((x+5)) 119 $((z+5)) $7"
  c "fill $((x-5)) 120 $((z-5)) $((x+5)) 127 $((z+5)) $8"
  [ "$7" = minecraft:grass_block ] && c "fill $((x-5)) 124 $((z-5)) $((x+5)) 124 $((z+5)) minecraft:glowstone"
  c "setblock $x 121 $z minecraft:spawner"
  c "data merge block $x 121 $z {SpawnData:{entity:{id:\"minecraft:$3\"}},Delay:$(( $4*20 ))s,MinSpawnDelay:$(( $4*20 ))s,MaxSpawnDelay:$(( $5*20 ))s,SpawnCount:$6s}"
}
q "perfil" > /dev/null; sleep 30; BASE=$(ESPERA=2 q "perfil")
sala -8 -8 cow 10 40 4 minecraft:grass_block minecraft:air
sala 8 -8 magma_cube 15 45 3 minecraft:stone minecraft:air
sala -8 8 witch 15 45 2 minecraft:stone minecraft:air
sala 8 8 drowned 20 40 1 minecraft:stone minecraft:water
sleep 150
q "perfil" > /dev/null; sleep 30; A=$(ESPERA=2 q "perfil")
for m in cow magma_cube witch drowned; do echo "A $m: $(q "execute if entity @e[type=minecraft:$m]" | grep -o 'Count: [0-9]*')"; done
q "perfil" > /dev/null
for _ in $(seq 24); do sleep 5; c "kill @e[type=!minecraft:player]"; done
B=$(ESPERA=2 q "perfil")
echo "== base (sem spawners)"; echo "$BASE" | sed 's/^\[[^]]*\] //' | head -12
echo "== A: mobs no teto"; echo "$A" | sed 's/^\[[^]]*\] //' | head -12
echo "== B: farm, mobs mortos a cada 5 s (120 s)"; echo "$B" | sed 's/^\[[^]]*\] //' | head -12
fim
