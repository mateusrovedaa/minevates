#!/bin/bash
# /admin (basics): invisivel, sem dano e sem fome, continuando no survival; /admin de novo desliga.
source "$(dirname "$0")/lib.sh"
servidor basics
bot Alice "wait 5; cmd admin; wait 25; cmd admin; wait 12; quit"
MCBOT_META=1 bot Bob "wait 45; quit"
c "op Alice"; c "tp Alice 0.5 125 0.5"; c "tp Bob 3.5 125 3.5"; c "gamemode survival Alice"
sleep 8
confere "ligado: invisivel" tem "data get entity Alice active_effects" "minecraft:invisibility"
confere "ligado: saciado" tem "data get entity Alice active_effects" "minecraft:saturation"
c "damage Alice 6"
confere "ligado: nao perde vida" tem "data get entity Alice Health" "data: 20"
c "effect give Alice minecraft:hunger 10 100 true"; sleep 8
confere "ligado: nao perde fome" tem "data get entity Alice foodLevel" "data: 20$"
confere "ligado: some do mundo para quem esta online" grep -q "^REMOVED" "$W/Bob.log"
confere "ligado: some do tab" grep -q "^LISTED false\|^INFOREMOVE" "$W/Bob.log"
sleep 12
confere "desligado: fica visivel" sem "data get entity Alice" "minecraft:invisibility"
c "damage Alice 6"
confere "desligado: leva dano de novo" sem "data get entity Alice Health" "data: 20"
fim
