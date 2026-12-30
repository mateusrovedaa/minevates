#!/bin/bash
# Cabeca na /shop (vantagens): clique mostra o preco, shift+clique cobra 500 e entrega uma cabeca de
# jogador com o nick de quem comprou (a skin vem da conta da Mojang com esse nome, buscada pelo jogo).
source "$(dirname "$0")/lib.sh"
servidor basics perms scripts
bot Bia "wait 40; quit"
c "tp Bia 0.5 120 0.5"; c "clear Bia"; c "eco set Bia 600"; sleep 2
c "vantagem Bia cabeca"; sleep 1
c "vantagem Bia cabeca confirmar"; sleep 2
c "vantagem Bia cabeca confirmar"; sleep 2
B=$W/Bia.log
confere "clique mostra o preco (500)" grep -q "Uma cabeca com a sua skin custa .*500" "$B"
confere "shift+clique comprou" grep -q "A cabeca foi para o seu inventario" "$B"
confere "entregou uma cabeca so" tem "clear Bia minecraft:player_head 0" "Found 1 "
confere "com o nick de quem comprou" tem "data get entity Bia Inventory" 'name: "Bia"'
confere "cobrou 500: sem dinheiro para a segunda" grep -q "Voce precisa de 500 pilas e tem 100" "$B"
fim
