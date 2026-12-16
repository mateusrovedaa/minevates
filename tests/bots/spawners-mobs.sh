#!/bin/bash
# O spawner do jogo aceita o mob e o ritmo pelo `data merge block` do console, e cada mob vendido
# pelo plugin spawners nasce dele (issue #47). Sem plugin nenhum: prova so o servidor.
#   MOBS="zombie cow" spawners-mobs.sh   testa so esses
source "$(dirname "$0")/lib.sh"
MOBS=${MOBS:-"zombie skeleton spider cow pig chicken enderman guardian magma_cube phantom creeper blaze ghast witch slime iron_golem breeze drowned shulker evoker wither_skeleton"}
servidor
bot Zed "wait 3000; quit"
c "gamemode creative Zed"; c "difficulty hard"; c "gamerule spawn_mobs false"

# nasce <dimensao> <mob>: monta a area, poe o spawner e espera ate 25 s
nasce() {
  local em="execute in minecraft:$1 run" mob=$2 chao=minecraft:stone meio=minecraft:air
  case $mob in guardian|drowned) meio=minecraft:water ;; cow|pig|chicken) chao=minecraft:grass_block ;; esac
  c "$em fill -7 119 -7 7 128 7 minecraft:stone"
  c "$em fill -6 119 -6 6 119 6 $chao"
  c "$em fill -6 120 -6 6 127 6 $meio"
  # como no jogo, animais so nascem na grama e com luz, mesmo de spawner
  [ "$chao" = minecraft:grass_block ] && c "$em fill -6 124 -6 6 124 6 minecraft:glowstone"
  local ok=1 ha="execute in minecraft:$1 positioned 0 121 0 if entity @e[type=minecraft:$mob,distance=..12]"
  tem "$ha" "Test passed" && { echo "  (ja havia $mob antes do spawner)"; return 1; }
  c "$em setblock 0 121 0 minecraft:spawner"; c "$em data merge block 0 121 0 {SpawnData:{entity:{id:\"minecraft:$mob\"}},Delay:20s,MinSpawnDelay:20s,MaxSpawnDelay:40s,SpawnCount:4s}"
  for _ in $(seq 25); do
    tem "$ha" "Test passed" && { ok=0; break; }
  done
  c "$em setblock 0 121 0 minecraft:air"; c "kill @e[type=!minecraft:player]"; sleep 1; c "kill @e[type=!minecraft:player]"
  return $ok
}

c "execute in minecraft:overworld run tp Zed 4.5 120 4.5"; sleep 3
for m in $MOBS; do confere "$m nasce do spawner" nasce overworld "$m"; done
c "execute in minecraft:the_nether run tp Zed 4.5 121 4.5"; sleep 5
confere "no Nether o comando funciona (blaze)" nasce the_nether blaze
c "execute in minecraft:the_end run tp Zed 4.5 121 4.5"; sleep 5
confere "no End o comando funciona (enderman)" nasce the_end enderman
fim
