#!/bin/bash
# fire-spread no clique (regions): isqueiro e bola de fogo sao negados no spawn do Overworld, nas
# duas maos; nas mesmas coordenadas no Nether, e fora do spawn, acendem.
source "$(dirname "$0")/lib.sh"
servidor regions

# espera <segundos> <comando...>: tenta a cada meio segundo ate dar certo
espera() { local i; for i in $(seq $(($1 * 2))); do "${@:2}" > /dev/null 2>&1 && return; sleep 0.5; done; return 1; }

# acende <nome> <mundo> <x> <z> <slot> <item> <mao 0|1>: um bot clica no topo do bloco x 100 z
acende() {
  local em="execute in minecraft:$2 run"
  c "$em forceload add $3 $4"
  # o chunk pode demorar (Nether): repete ate o chao existir
  espera 60 tem "$em fill $(($3 - 2)) 100 $(($4 - 2)) $(($3 + 2)) 100 $(($4 + 2)) minecraft:netherrack" "Successfully filled"
  c "$em fill $(($3 - 2)) 101 $(($4 - 2)) $(($3 + 2)) 104 $(($4 + 2)) minecraft:air"
  bot "$1" "wait 10; use $3 100 $4 1 $7; wait 4; quit"
  espera 30 grep -q "^POS" "$W/$1.log"
  c "op $1"; c "gamemode survival $1"
  c "$em tp $1 $3.5 101 $(($4 + 2)).5"
  c "item replace entity $1 $5 with minecraft:$6"
  espera 60 grep -q "^USED" "$W/$1.log"
  sleep 3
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
