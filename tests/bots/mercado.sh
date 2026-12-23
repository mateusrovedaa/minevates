#!/bin/bash
# Mercado entre jogadores (plugin market, issue #16): vender da mao com preco por unidade, faixa de
# preco por item, limite sem licenca, navegacao e licenca na interface, compra parcial sem taxa,
# cancelamento proprio e aviso de venda ao vendedor offline.
source "$(dirname "$0")/lib.sh"
servidor basics market
bot Vera "wait 12; cmd market vender 40 5; wait 1; cmd market vender 35 3; wait 1; cmd market vender 30 1; wait 1; cmd market vender 200 1; wait 1; cmd market; wait 2; click 0; wait 2; click 0; wait 2; click 15; wait 2; click 50; wait 2; click 10; wait 2; click 11; wait 2; closewin; wait 1; cmd market vender 45 1; wait 2; cmd shop mercado; wait 2; closewin; wait 35; quit"
bot Dina "wait 15; cmd market vender 20 4; wait 3; quit"
bot Raul "wait 35; cmd market; wait 2; click 1; wait 2; click 0; wait 2; click 11; wait 2; click 51; wait 2; click 0; wait 2; click 5; wait 2; click 15; wait 2; click 31; wait 2; click 48; wait 2; click 0; wait 2; click 15; wait 2; click 45; wait 40; quit"
bot Caio "wait 40; cmd shop; wait 2; click 30; wait 2; click 31; wait 2; click 47; wait 2; click 31; wait 2; click 0; wait 2; click 0; wait 2; click 0; wait 2; click 11; wait 3; closewin; wait 40; quit"
c "eco set Vera 1000"; c "eco set Caio 500"; c "eco set Raul 500"; c "give Vera minecraft:diamond 10"; c "give Dina minecraft:gold_ingot 4"
c "tp Vera 0.5 120 0.5"; c "tp Caio 2.5 120 0.5"
( sleep 46; "$MCBOT" "127.0.0.1:$PORTA" Dina "wait 6; quit" > "$W/Dina-retorno.log" 2>&1 ) &
sleep 59
c "market abrir Caio"; sleep 3
V=$W/Vera.log; C=$W/Caio.log
confere "anuncia 5 diamantes a 40 a unidade (200 no total)" grep -q "Anunciado (#1): 5 por 200 pilas" "$V"
confere "anuncia 3 a 35 a unidade" grep -q "3 por 105 pilas (35 pilas a unidade)" "$V"
confere "sem licenca, o 3o anuncio e recusado" grep -q "Voce ja tem 2 anuncio(s), o seu limite" "$V"
confere "preco fora da faixa do diamante (30 a 150) e recusado" grep -q "vai de 30 pilas a 150 pilas" "$V"
confere "clique na licenca abre confirmacao" grep -q "WINDOW .*Confirmar licenca" "$V"
confere "proprio anuncio abre confirmacao de cancelamento" grep -q "WINDOW .*Cancelar seu anuncio" "$V"
confere "proprio anuncio nao abre confirmacao de compra" nao grep -q "WINDOW .*Confirmar a compra" "$V"
navegacao() { awk '/^WINDOW .*Loja do Minevates/ { if (n == 0 || n == 2) n++ } /^WINDOW .*Mercado 1\/1/ { if (n == 1 || n == 3) n++ } END { exit n == 4 ? 0 : 1 }' "$C"; }
painel_ignorado() { awk '/^CLICKED .* 30$/ {seen=1; next} seen && /^WINDOW / {exit 1} seen && /^CLICKED .* 31$/ {ok=1; exit} END {if (!ok) exit 1}' "$C"; }
confere "painel decorativo nao abre outra janela" painel_ignorado
confere "loja abre mercado e mercado retorna a loja" navegacao
confere "vendedor offline recebe aviso ao voltar" grep -q "Enquanto voce estava fora: vendeu 4x Lingote de ouro por 80 pilas" "$W/Dina-retorno.log"
confere "venda pela interface com preco e quantidade" grep -q "2 por 72 pilas (36 pilas a unidade)" "$W/Raul.log"
anuncio_gui() { python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert any(x["seller_name"] == "Raul" and x["item"].split("|")[0] == "gold_ingot" and x["count"] == 2 and x["price"] == 72 for x in d["listings"])' "$W/plugins/data/market/market.json"; }
inventario_gui() { awk '/^SLOT 0 .* 36 count=4$/ { seen=1 } seen && /^SLOT 0 .* 36 count=2$/ { ok=1 } END { exit ok ? 0 : 1 }' "$W/Raul.log"; }
cancelamento_meus() { awk '/^WINDOW .*Meus anuncios/ { if (n == 0 || n == 2) n++ } /^WINDOW .*Cancelar seu anuncio/ { if (n == 1) n++ } END { exit n == 3 ? 0 : 1 }' "$W/Raul.log"; }
confere "meus anuncios pede confirmacao e nao volta a cancelar" cancelamento_meus
confere "anuncio pela interface salvo com item, preco e quantidade" anuncio_gui
confere "venda pela interface retirou 2 dos 4 itens" inventario_gui
atalho_nomeado() { awk '/^WINDOW .*Licencas do mercado/ {seen=1} seen && /^WINDOW .*Mercado 1\/1/ {ok=1} END { exit ok ? 0 : 1 }' "$V"; }
confere "shop mercado abre diretamente o mercado" atalho_nomeado
confere "confirmacao compra a licenca" grep -q "Comprado: licenca de +5 anuncios (total 7)" "$V"
confere "com a licenca, o 3o anuncio entra" grep -q "1 por 45 pilas (45 pilas a unidade)" "$V"
confere "compra parcial da oferta mais barata (1 por 35)" grep -q "Comprado por 35 pilas" "$C"
confere "o vendedor recebe tudo, sem taxa" grep -q "Caio comprou seu anuncio: voce recebeu 35 pilas" "$V"
restante() { python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert any(x["seller_name"] == "Vera" and x["count"] == 2 and x["price"] == 70 for x in d["listings"])' "$W/plugins/data/market/market.json"; }
confere "compra parcial deixou 2 diamantes por 70" restante
diamantes_exatos() { q "data get entity Caio Inventory" | python3 -c 'import re,sys; text=sys.stdin.read(); counts=re.findall(r"count:\s*(\d+),\s*id:\s*\"minecraft:diamond\"", text); sys.exit(0 if counts and sum(map(int, counts)) == 1 else 1)'; }
confere "comprador recebeu exatamente um diamante" diamantes_exatos
confere "saldo do comprador: 500 - 35" tem "bal Caio" "465"
confere "saldo do vendedor: 1000 - 800 + 35" tem "bal Vera" "235"
ultima() { grep "^WINDOW" "$C" | tail -1 | grep -q "Mercado 1/1"; }   # a anterior era a lista do diamante
confere "market abrir (o botao do /shop) abre o mercado" ultima
fim
