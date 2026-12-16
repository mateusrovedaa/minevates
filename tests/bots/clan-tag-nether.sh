#!/bin/bash
# Tag e simbolo de PvP de quem esta no Nether (relato de 16/12/2026): o lider muda o PvP do clan
# e quem esta no Nether continua vendo a espada. O Pumpkin tem um placar de times por mundo e so
# manda a mudanca de time para quem esta no mundo do comando (o console roda no overworld); o
# plugin agora roda cada comando de time em todos os mundos.
source "$(dirname "$0")/lib.sh"
servidor basics clans
# Ana cria o clan no overworld; Bia fica no Nether olhando
MCBOT_FIND=Ana,MVT bot Bia "wait 40; quit"
bot Ana "wait 6; cmd clan create MVT Minevates; wait 4; cmd clan caixa depositar 600; wait 2; cmd clan pvp desligado; wait 20; quit"
sleep 2
c "eco give Ana 1000"
c "execute in minecraft:the_nether run tp Bia 0.5 120 0.5"
c "execute in minecraft:the_nether run fill -2 119 -2 2 119 2 minecraft:netherrack"
c "tp Ana 0.5 120 0.5"; c "fill -2 119 -2 2 119 2 minecraft:stone"
sleep 20
confere "time do PvP ligado existe no placar do Nether" tem "execute in minecraft:the_nether run team list cla_mvt_p" "There are no members"
confere "time do PvP desligado tem a Ana no placar do Nether" tem "execute in minecraft:the_nether run team list cla_mvt" "Ana"
confere "Bia, no Nether, recebeu o time da paz" grep -q "^TEAM cla_mvt |" "$W/Bia.log"
confere "Bia recebeu a tag [MVT]" grep -q "FOUND MVT" "$W/Bia.log"
fim
