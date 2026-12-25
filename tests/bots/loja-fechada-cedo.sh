#!/bin/bash
# /shop fechado em menos de 500 ms deixa a janela da loja viva no Basics?
source "$(dirname "$0")/lib.sh"
servidor basics market
bot Ana "wait 10; cmd shop; wait 0.2; closewin; wait 4; cmd market; wait 2; click 1; wait 1; click 0; wait 1; click 0; wait 2; closewin; wait 2; quit"
bot Bia "wait 10; cmd shop; wait 2; closewin; wait 2; cmd market; wait 2; click 1; wait 1; click 0; wait 1; click 0; wait 2; closewin; wait 2; quit"
c "eco set Ana 100"; c "eco set Bia 100"
sleep 30
echo "--- Ana"; grep -E "WINDOW|CHAT|CLICKED" "$W/Ana.log" | tail -20
echo "--- Bia"; grep -E "WINDOW|CHAT|CLICKED" "$W/Bia.log" | tail -20
echo "--- saldos"; q "bal Ana"; q "bal Bia"
confere "controle: Bia (fechou depois de 2 s) nao comprou nada" tem "bal Bia" "100"
confere "Ana (fechou em 0,2 s) nao comprou nada clicando no mercado" tem "bal Ana" "100"
fim
