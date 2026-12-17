#!/bin/bash
# Vigia (patch 0055, issue #95): MINEVATES_VIGIA_TESTE faz o primeiro tick de armor_stand
# dormir 5 s; com /perfil vigia 2 a pilha dessa thread tem que aparecer no log como
# binario+offset (simbolizar com o binario sem strip: atos no Mac, addr2line no Linux).
source "$(dirname "$0")/lib.sh"
export MINEVATES_VIGIA_TESTE=armor_stand
servidor
bot Olho "wait 30; quit"
sleep 3; c "gamemode spectator Olho"; c "tp Olho 0.5 122 0.5"; c "fill -3 119 -3 3 119 3 minecraft:stone"; sleep 4
confere "comando /perfil vigia" tem "perfil vigia 2" "pilha registrada"
c "summon minecraft:armor_stand 0.5 120 0.5"
sleep 9
confere "pilha no log" grep -q "\[vigia\] armor_stand parado ha" server.log
confere "pilha com enderecos do binario" grep -q "\[vigia\].*+0x" server.log
confere "guardado na config" grep -q "vigia=2" logs/perfil/config.txt
grep "\[vigia\]" server.log | cut -c1-400
fim
