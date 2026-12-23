#!/bin/bash
# Mercado entre jogadores (plugin market, issue #16): vender da mao com preco por unidade, faixa de
# preco por item, limite de anuncios sem licenca (2), licenca comprada pelo comando que o /shop roda,
# a lista de um item do mais barato por unidade, compra sem taxa e "market abrir" (o botao do /shop).
source "$(dirname "$0")/lib.sh"
servidor basics market
bot Vera "wait 6; cmd market vender 40 5; wait 1; cmd market vender 35 3; wait 1; cmd market vender 30 1; wait 1; cmd market vender 200 1; wait 1; cmd market; wait 2; click 0; wait 2; click 0; wait 2; click 11; wait 2; click 50; wait 2; click 10; wait 2; click 11; wait 2; closewin; wait 1; cmd market vender 45 1; wait 35; quit"
bot Caio "wait 34; cmd shop; wait 2; click 7; wait 2; click 0; wait 2; click 47; wait 2; click 7; wait 2; click 0; wait 2; click 0; wait 2; click 0; wait 2; click 11; wait 3; closewin; wait 15; quit"
c "eco set Vera 1000"; c "eco set Caio 500"; c "give Vera minecraft:diamond 10"
c "tp Vera 0.5 120 0.5"; c "tp Caio 2.5 120 0.5"
sleep 59
c "market abrir Caio"; sleep 3
V=$W/Vera.log; C=$W/Caio.log
confere "anuncia 5 diamantes a 40 a unidade (200 no total)" grep -q "Anunciado (#1): 5 por 200 pilas" "$V"
confere "anuncia 3 a 35 a unidade" grep -q "Anunciado (#2): 3 por 105 pilas" "$V"
confere "sem licenca, o 3o anuncio e recusado" grep -q "Voce ja tem 2 anuncio(s), o seu limite" "$V"
confere "preco fora da faixa do diamante (30 a 150) e recusado" grep -q "vai de 30 pilas a 150 pilas" "$V"
confere "clique na licenca abre confirmacao" grep -q "WINDOW .*Confirmar licenca" "$V"
confere "o proprio anuncio nao pode ser comprado" grep -q "Esse anuncio e seu" "$V"
navegacao() { awk '/^WINDOW .*Loja do Minevates/ { if (n == 0 || n == 2) n++ } /^WINDOW .*Mercado 1\/1/ { if (n == 1 || n == 3) n++ } END { exit n == 4 ? 0 : 1 }' "$C"; }
confere "loja abre mercado e mercado retorna a loja" navegacao
confere "confirmacao compra a licenca" grep -q "Comprado: licenca de 5 anuncios" "$V"
confere "com a licenca, o 3o anuncio entra" grep -q "Anunciado (#3)" "$V"
confere "a primeira oferta e a mais barata por unidade (3 por 105)" grep -q "Comprado por 105 pilas" "$C"
confere "o vendedor recebe tudo, sem taxa" grep -q "Caio comprou seu anuncio: voce recebeu 105 pilas" "$V"
confere "o diamante chegou ao comprador" tem "data get entity Caio Inventory" "diamond"
confere "saldo do comprador: 500 - 105" tem "bal Caio" "395"
confere "saldo do vendedor: 1000 - 800 + 105" tem "bal Vera" "305"
ultima() { grep "^WINDOW" "$C" | tail -1 | grep -q "Mercado 1/1"; }   # a anterior era a lista do diamante
confere "market abrir (o botao do /shop) abre o mercado" ultima
fim
