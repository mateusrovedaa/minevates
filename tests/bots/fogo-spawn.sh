#!/bin/bash
# fire-spread no clique (regions): isqueiro e bola de fogo sao negados no spawn do Overworld, nas
# duas maos; nas mesmas coordenadas no Nether, e fora do spawn, acendem.
source "$(dirname "$0")/lib.sh"
servidor regions

# acende <nome> <mundo> <x> <z> <slot> <item> <mao 0|1>: um bot clica no topo do bloco x 100 z
acende() {
  local em="execute in minecraft:$2 run"
  bot "$1" "wait 8; use $3 100 $4 1 $7; wait 4; quit"
  c "op $1"; c "gamemode survival $1"
  c "$em forceload add $3 $4"; sleep 1
  c "$em fill $(($3 - 2)) 100 $(($4 - 2)) $(($3 + 2)) 100 $(($4 + 2)) minecraft:netherrack"
  c "$em fill $(($3 - 2)) 101 $(($4 - 2)) $(($3 + 2)) 104 $(($4 + 2)) minecraft:air"
  c "$em tp $1 $3.5 101 $(($4 + 2)).5"
  c "item replace entity $1 $5 with minecraft:$6"
  sleep 8
}
fogo() { tem "execute in minecraft:$1 if block $2 101 $3 minecraft:fire" "Test passed"; }

acende Ana overworld 5 5 hotbar.0 flint_and_steel 0
acende Bia overworld 10 5 weapon.offhand flint_and_steel 1
acende Caio overworld 15 5 hotbar.0 fire_charge 0
acende Dani the_nether 5 5 hotbar.0 flint_and_steel 0
acende Eva overworld 200 200 weapon.offhand flint_and_steel 1

confere "spawn: isqueiro na mao principal e negado" nao fogo overworld 5 5
confere "spawn: isqueiro na outra mao e negado" nao fogo overworld 10 5
confere "spawn: bola de fogo e negada" nao fogo overworld 15 5
confere "Nether, mesmas coordenadas: acende" fogo the_nether 5 5
confere "fora do spawn: acende (e a outra mao do bot funciona)" fogo overworld 200 200
fim
