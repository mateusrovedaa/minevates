#!/bin/bash
# Nivel da garrafa agourenta (issue #197, patch 0095). No jogo oficial o loot sorteia o nivel:
# capitao saqueador I a V, cofre I ou II, cofre agourento III a V. O Pumpkin ignorava a funcao
# set_ominous_bottle_amplifier e toda garrafa vinha no nivel I. Aqui os niveis contam de 0 a 4,
# como no componente (nivel I = 0, que e o padrao do item e por isso nao aparece nos dados).
source "$(dirname "$0")/lib.sh"
servidor
bot Loot "wait 200; quit"
c "difficulty easy"; c "gamemode survival Loot"; c "tp Loot 0.5 120 1.5"; sleep 2
c "fill -3 119 -3 3 119 3 minecraft:stone"; c "fill -3 120 -3 3 123 3 minecraft:air"
c "tp Loot 0.5 120 1.5"
c "summon minecraft:pillager 2.5 120 -1.5 {NoAI:1b,PatrolLeader:1b,PersistenceRequired:1b}"

# niveis <jogador>: niveis das garrafas do inventario, sem repetir, em ordem ("0 1 2")
niveis() {
  q "data get entity $1 Inventory" | grep -oE 'components: \{[^{}]*\}, count: [0-9]+b?, id: "minecraft:ominous_bottle"' |
    sed -E -e 's/.*ominous_bottle_amplifier"?: ?([0-9]+).*/\1/' -e t -e 's/.*/0/' | sort -un | xargs
}
# sorteia <vezes> <fonte do /loot>: tudo para o Loot; espera o console responder tudo
sorteia() {
  c "clear Loot"
  for _ in $(seq "$1"); do echo "execute as Loot run loot give Loot $2" >&3; done
  echo "say fim do sorteio $2" >&3
  for _ in $(seq 60); do grep -qF "fim do sorteio $2" server.log && break; sleep 0.5; done
  N=$(niveis Loot); echo "  niveis de $2: ${N:-nenhuma garrafa}"
}
# a garrafa e 2 em 25 no cofre e 1 em 15 no agourento: 400 sorteios dao umas 30, e a chance de
# algum nivel nao aparecer fica abaixo de 1 em 10 mil
sorteia 60 "kill @e[type=minecraft:pillager,limit=1]"
confere "capitao saqueador: niveis I a V" test "$N" = "0 1 2 3 4"
sorteia 400 "loot minecraft:chests/trial_chambers/reward_common"
confere "cofre: niveis I e II" test "$N" = "0 1"
sorteia 400 "loot minecraft:chests/trial_chambers/reward_ominous_common"
confere "cofre agourento: niveis III a V" test "$N" = "2 3 4"

# beber: uma garrafa do cofre agourento da o Mau Agouro do nivel dela
c "clear Loot"
for _ in $(seq 100); do
  c "loot replace entity Loot hotbar.0 loot minecraft:chests/trial_chambers/reward_ominous_common"
  N=$(niveis Loot); [ -n "$N" ] && break
done
# sai e entra de novo, agora bebendo o que tem na mao
c "kick Loot"; sleep 1; bot Loot "wait 3; useitem; wait 4; useitem; wait 60; quit"
# nivel do Mau Agouro; o 0 (nivel I) tambem nao aparece nos dados
agouro() {
  q "data get entity Loot active_effects" | grep -oE '\{[^{}]*bad_omen[^{}]*\}' |
    sed -E -e 's/.*amplifier: ?([0-9]+).*/\1/' -e t -e 's/.*/0/' | tail -1
}
for _ in $(seq 15); do A=$(agouro); [ -n "$A" ] && break; done
echo "  garrafa ${N:-nenhuma}, Mau Agouro ${A:-nenhum}"
confere "beber a do cofre agourento da Mau Agouro III ou mais" test "${A:-0}" -ge 2
confere "o Mau Agouro tem o nivel da garrafa" test "${A:-x}" = "${N:-y}"
fim
