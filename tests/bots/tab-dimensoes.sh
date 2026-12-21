#!/bin/bash
# TAB entre dimensoes (issue #116): no jogo original o TAB mostra todos os jogadores do servidor,
# seja qual for o mundo. Antes, quem ia para o Nether sumia do TAB de quem ficou no Overworld, e
# quem entrava no Overworld nao via quem estava no Nether. Sair do servidor continua tirando do TAB.
source "$(dirname "$0")/lib.sh"
servidor
MCBOT_META=1 bot Fica "wait 45; quit"
MCBOT_META=1 bot Vai "wait 22; quit"
sleep 5
c "execute in minecraft:the_nether run tp Vai 0.5 100 0.5"
sleep 4
confere "controle: o Vai esta no Nether" tem "execute in minecraft:the_nether if entity @a[name=Vai,distance=0..]" "Test passed"
confere "quem fica no Overworld nao perde o Vai do TAB" nao grep -q "^INFOREMOVE" "$W/Fica.log"
MCBOT_META=1 bot Chega "wait 20; quit"
sleep 6
confere "quem entra no Overworld ve no TAB quem esta no Nether" grep -q "^INFO Vai " "$W/Chega.log"
sleep 10
# O Vai saiu do servidor (do Nether): sai do TAB de quem esta no Overworld
confere "sair do servidor tira do TAB dos outros mundos" grep -q "^INFOREMOVE" "$W/Fica.log"
fim
