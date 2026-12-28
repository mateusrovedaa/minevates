#!/bin/bash
# Conversao dentro do carrinho (patch 0037): aldeao infectado por zumbi dentro de um minecart
# saia do carrinho como zumbi-aldeao. No vanilla o mob convertido continua montado. O raio
# (aldeao vira bruxa) passa pelo mesmo codigo de conversao e serve de segundo caso, num cavalo:
# o raio quebra o carrinho (5 de dano vezes 10, como no jogo oficial), e o cavalo aguenta.
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 90; quit"   # mantem o chunk carregado
c "tp Olho 0.5 125 -6.5"; c "gamemode spectator Olho"
c "difficulty hard"        # no dificil a infeccao e certa
c "gamerule doDaylightCycle false"; c "time set night"
c "fill -6 119 -6 6 119 6 minecraft:stone"; c "fill -6 120 -6 6 124 6 minecraft:air"
c "kill @e[type=!minecraft:player]"
montado() { q "ride @e[type=minecraft:$1,limit=1] dismount" | grep -q "stopped riding"; }

# zumbi mata o aldeao (1 de vida, sem IA) que esta no carrinho
c "summon minecraft:minecart 0.5 120 0.5"
c "summon minecraft:villager 0.5 120 0.5 {NoAI:1b,Health:1f}"
c "ride @e[type=minecraft:villager,limit=1] mount @e[type=minecraft:minecart,limit=1]"
c "summon minecraft:zombie 2.5 120 0.5"
virou() { for _ in $(seq 20); do tem "execute if entity @e[type=minecraft:zombie_villager]" "Count" && return; sleep 1; done; return 1; }
confere "aldeao vira zumbi-aldeao" virou
c "kill @e[type=minecraft:zombie]"
confere "zumbi-aldeao continua no carrinho" montado zombie_villager

# raio no aldeao montado num cavalo: vira bruxa, ainda montada
c "kill @e[type=!minecraft:player]"; sleep 1
c "summon minecraft:horse 0.5 120 0.5 {NoAI:1b,Health:30f}"
c "summon minecraft:villager 0.5 120 0.5 {NoAI:1b}"
c "ride @e[type=minecraft:villager,limit=1] mount @e[type=minecraft:horse,limit=1]"
c "summon minecraft:lightning_bolt 0.5 120 0.5"; sleep 2
confere "bruxa do raio continua no cavalo" montado witch
fim
