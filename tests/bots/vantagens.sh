#!/bin/bash
# Vantagens na /shop (basics + scripts + perms): clique mostra o preco, shift+clique compra.
# Home extra (4a 300 ... 7a 1500) e cor do nick (1000). Nao ha comando de jogador para isso.
source "$(dirname "$0")/lib.sh"
servidor basics perms scripts
# o slot de "vantagens" na loja: categorias sem `slot` em ordem alfabetica (basics, Shop::menu)
SLOT=$(awk '/^\[categories\./{if (c) print c; c=substr($0,13,length($0)-13)} /^slot *=/{c=""} /^\[\[items\]\]/{exit} END{if (c) print c}' \
  "$RAIZ/server/plugins/data/basics/shop.toml" | LC_ALL=C sort | awk '$0=="vantagens"{print NR-1}')
# dentro dela: cama no 0, corante azul no 1
bot Alice "wait 4; cmd sethome a; wait 1; cmd sethome b; wait 1; cmd sethome c; wait 1; cmd sethome d; wait 2; cmd vantagem Alice home confirmar; wait 2; cmd shop; wait 2; click $SLOT; wait 2; click 0; wait 2; click 0 0 1; wait 2; click 0 0 1; wait 2; click 0 0 1; wait 2; click 0 0 1; wait 2; click 1 0 1; wait 2; click 0 0 1; wait 2; closewin; wait 2; cmd sethome d; wait 1; cmd sethome e; wait 1; cmd sethome f; wait 1; cmd sethome g; wait 15; quit"
c "tp Alice 0.5 120 0.5"; c "eco set Alice 4400"   # 300+600+1000+1500 de homes e 1000 da cor: sobra 0
sleep 45
A=$W/Alice.log
confere "comeca com 3 homes: a 4a e recusada" grep -q "no maximo 3 casas" "$A"
confere "jogador nao consegue usar /vantagem" nao grep -q "Agora voce pode ter 4 homes" <(sed -n '1,/^WINDOW/p' "$A")
confere "clique mostra o preco da 4a (300)" grep -q "A 4a home custa .*300" "$A"
confere "shift+clique comprou a 4a ate a 7a" grep -q "Agora voce pode ter 7 homes" "$A"
confere "a 7a home funciona" grep -q "Casa g marcada" "$A"
confere "cor azul comprada" grep -q "Seu nick agora e" "$A"
confere "sem dinheiro para a 8a: recusa sem cobrar" grep -q "Voce precisa de 2000 pilas e tem 0" "$A"
confere "nao entrega item (cama, corante)" nao tem "data get entity Alice Inventory" "bed\|dye"
confere "o prefixo da cor foi para o perms" grep -q "prefix.50.&9" "$W"/plugins/data/perms/users/*.json
fim
