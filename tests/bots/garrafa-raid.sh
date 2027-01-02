#!/bin/bash
# Raid com a garrafa agourenta (issue #197, patch 0095): a garrafa nivel II que o capitao solta da
# a onda extra. No Dificil a raid tem 7 ondas, e com Mau Agouro II tem 8. Antes toda garrafa vinha
# no nivel I e a onda extra nunca acontecia. O tempo do servidor corre 3 vezes mais rapido.
source "$(dirname "$0")/lib.sh"
servidor
bot Raid "wait 200; quit"
c "difficulty hard"; c "gamerule do_daylight_cycle false"; c "time set 1000"
c "gamemode survival Raid"; c "effect give Raid minecraft:resistance infinite 4 true"
c "tp Raid 0.5 120 0.5"; sleep 2
c "fill -3 119 -3 3 119 3 minecraft:stone"; c "fill -3 120 -3 3 123 3 minecraft:air"
c "tp Raid 0.5 120 0.5"; c "summon minecraft:pillager 2.5 120 -1.5 {NoAI:1b,PatrolLeader:1b}"
# sorteia do capitao ate vir uma garrafa nivel II (1 em 5)
nivel2() {
  for _ in $(seq 40); do
    c "execute as Raid run loot replace entity Raid hotbar.0 kill @e[type=minecraft:pillager,limit=1]"
    tem "data get entity Raid Inventory" 'ominous_bottle_amplifier: 1}' && return
  done
  return 1
}
confere "o capitao solta uma garrafa nivel II" nivel2
# sai e entra de novo, agora bebendo o que tem na mao; depois pergunta da raid sem parar (o
# /raid check so responde ao proprio jogador)
c "op Raid"; c "kick Raid"; sleep 1
bot Raid "wait 3; useitem; wait 4; useitem; $(for _ in $(seq 500); do printf 'wait 0.5; cmd raid check; '; done) quit"
# nivel II = amplificador 1; um III tambem daria a onda extra
bebeu() { for _ in $(seq 10); do tem "data get entity Raid active_effects" 'amplifier: 1b,[^}]*bad_omen' && return; done; return 1; }
confere "beber a garrafa nivel II da Mau Agouro II" bebeu
c "clear Raid"; c "kill @e[type=minecraft:pillager]"; c "gamemode creative Raid"

# a vila: uma bancada ocupada numa sala fechada em y 0 (como no raid-chao.sh)
c "fill -3 0 -3 3 4 3 minecraft:stone"; c "fill -2 1 -2 2 3 2 minecraft:air"
c "setblock 2 1 0 minecraft:smithing_table"
c "tick rate 60"
c "tp Raid -1.5 1 1.5"; c "summon minecraft:villager -0.5 1 0.5"
vila() { for _ in $(seq 60); do tem "data get entity @e[type=minecraft:villager,x=0,y=1,z=0,distance=..6,limit=1] Brain.memories" "job_site" && return; done; return 1; }
confere "o aldeao ocupou a bancada (ha vila)" vila
# ondas: quantas ondas ja nasceram, pela ultima resposta do /raid check no chat do bot
ondas() { grep -oE "Num groups spawned: [0-9]+" "$W/Raid.log" | grep -oE "[0-9]+" | tail -1; }
comecou() { for _ in $(seq 60); do sleep 1; [ "$(ondas)" -ge 1 ] 2>/dev/null && return; done; return 1; }
confere "a raid comecou" comecou
# mata cada onda ate a raid acabar e guarda a ultima onda contada
ONDAS=0; acabou=1
for _ in $(seq 120); do
  O=$(ondas)
  [ "${O:-0}" -gt "$ONDAS" ] && ONDAS=$O
  [ "$ONDAS" -ge 1 ] && grep ^CHAT "$W/Raid.log" | tail -3 | grep -q "Found no started raids" && { acabou=0; break; }
  for m in pillager vindicator evoker witch ravager; do echo "kill @e[type=minecraft:$m]" >&3; done
  sleep 1
done
echo "  ondas: $ONDAS"
confere "a raid acabou" test "$acabou" = 0
confere "no Dificil, a garrafa nivel II da 8 ondas" test "$ONDAS" = 8
fim
