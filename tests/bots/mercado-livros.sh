#!/bin/bash
# Mercado (plugin market, issue #16): livros encantados ficam separados por encantamento na primeira
# tela. Vera anuncia um livro de Remendo (100) e um de Inquebrável (40); Raul abre o /market e
# clica no segundo ícone. Com o agrupamento só por nome havia um ícone só e o clique não abria nada;
# agora o segundo ícone é o outro livro, e Raul compra exatamente ele.
source "$(dirname "$0")/lib.sh"
servidor basics market
bot Vera "wait 12; cmd market vender 100 1; wait 2; slot 1; wait 1; cmd market vender 40 1; wait 20; quit"
bot Raul "wait 20; cmd market; wait 3; click 1; wait 3; click 0; wait 3; click 11; wait 15; quit"
c "eco set Raul 500"
c 'give Vera minecraft:enchanted_book[minecraft:stored_enchantments={"minecraft:mending":1}] 1'
c 'give Vera minecraft:enchanted_book[minecraft:stored_enchantments={"minecraft:unbreaking":3}] 1'
V=$W/Vera.log; R=$W/Raul.log; J=$W/plugins/data/market/market.json
# os dois anúncios entram até uns 15 s; Raul compra depois dos 26 s
sleep 19; cp "$J" "$W/mercado-antes.json"; sleep 16
confere "anuncia o livro de Remendo" grep -q "1 por 100 pilas" "$V"
confere "anuncia o livro de Inquebravel" grep -q "1 por 40 pilas" "$V"
# O segundo ícone, na ordem do mercado, é o item de texto maior entre os dois livros
segundo_preco() { python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); ls=sorted(d["listings"], key=lambda x: x["item"]); print(int(ls[-1]["price"]))' "$W/mercado-antes.json"; }
confere "dois livros anunciados, com encantamentos diferentes" python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); its={x["item"] for x in d["listings"]}; assert len(its)==2 and all(i.startswith("enchanted_book|") for i in its)' "$W/mercado-antes.json"
P=$(segundo_preco)
confere "o segundo icone abre as ofertas daquele livro" grep -q "WINDOW .*Confirmar a compra" "$R"
confere "Raul compra o livro do segundo icone (por $P)" grep -q "Comprado por $P pilas" "$R"
livro_certo() { q "data get entity Raul Inventory" | grep -q "$([ "$P" = 100 ] && echo mending || echo unbreaking)"; }
confere "Raul recebe o livro com o encantamento certo" livro_certo
fim
