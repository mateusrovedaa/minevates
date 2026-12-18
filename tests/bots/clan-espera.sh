#!/bin/bash
# Espera para entrar em clan (issue #76): quem sai com /clan leave e avisado, confirma e depois
# nao entra em outro clan nem cria um ate passar espera-entrar-min (60); quem foi expulso so nao
# volta ao mesmo clan; a staff libera antes com /clan liberar; a espera fica no clans.json.
source "$(dirname "$0")/lib.sh"
servidor clans
# Tempos absolutos (os bots entram a cada 1,5 s): Ana 0, Bia 1,5, Caio 3, Zeca 4,5
# Ana: lider do RED. Convida Bia e Caio, expulsa Caio, convida os dois de novo e Bia depois do liberar.
bot Ana "wait 5; cmd clan create RED Red; wait 5; cmd clan invite Bia; wait 1; cmd clan invite Caio; wait 16; cmd clan kick Caio; wait 3; cmd clan invite Bia; wait 1; cmd clan invite Caio; wait 15; cmd clan invite Bia; wait 15; quit"
# Bia: entra (13), sai sem confirmar (17), confirma (20), tenta criar (23), tenta voltar (34), volta depois do liberar (49)
bot Bia "wait 12; cmd clan join RED; wait 4; cmd clan leave; wait 3; cmd clan leave confirmar; wait 3; cmd clan create BIA Bia; wait 11; cmd clan join RED; wait 15; cmd clan join RED; wait 5; quit"
# Caio: entra (15), e expulso (27), tenta voltar ao RED (35), entra no BLU (41)
bot Caio "wait 12; cmd clan join RED; wait 20; cmd clan join RED; wait 6; cmd clan join BLU; wait 10; quit"
# Zeca: lider do BLU, convida Caio (38)
bot Zeca "wait 4; cmd clan create BLU Azul; wait 30; cmd clan invite Caio; wait 15; quit"
sleep 37
confere "/clan leave avisa da espera antes de sair" grep -q "Se sair, voce espera 1 h" "$W/Bia.log"
confere "quem saiu nao cria clan" grep -q "Voce saiu de um clan ha pouco. Espere mais" "$W/Bia.log"
confere "a espera fica gravada no clans.json" grep -q '"saidas"' "$W/plugins/data/clans/clans.json"
confere "expulso nao volta ao mesmo clan" grep -q "Espere mais" "$W/Caio.log"
confere "a staff libera pelo console" tem "clan liberar Bia" "ja pode entrar"
sleep 10
confere "expulso entra em outro clan" tem "clan list" "BLU Azul (2)"
confere "liberada, Bia volta ao RED" tem "clan list" "RED Red (2)"
fim
