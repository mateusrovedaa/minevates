#!/bin/bash
# Itens iguais no chao viram um so (patch 0049, PR #62). Cinco pilhas de 64 terras encostadas, uma pilha
# 3 blocos para o lado e uma 3 blocos acima. Com world.group_dropped_items = true as cinco viram um
# item com o nome "x320" e as outras duas ficam sozinhas (a distancia e a do jogo oficial, meio
# bloco); com false (o padrao) nada junta, porque cada pilha ja tem 64.
source "$(dirname "$0")/lib.sh"

# itens <true|false>: liga o servidor com a opcao, solta as pilhas; quantos itens sobraram vai em N.
itens() {
  CONFIG="group_dropped_items = $1" servidor
  bot Olho "wait 40; quit"   # mantem o chunk carregado
  c "tp Olho 0.5 125 -8.5"; c "gamemode spectator Olho"
  c "fill -8 119 -8 8 119 8 minecraft:stone"; c "fill -8 120 -8 8 126 8 minecraft:air"
  c "setblock 0 122 0 minecraft:stone"
  c "kill @e[type=!minecraft:player]"
  local p
  for p in "0.5 120 0.5" "0.7 120 0.5" "0.5 120 0.7" "0.3 120 0.5" "0.5 120 0.3" "3.5 120 0.5" "0.5 123 0.5"; do
    c "summon minecraft:item $p {Item:{id:\"minecraft:dirt\",count:64},Motion:[0d,0d,0d]}"
  done
  sleep 5
  # so as terras: o fill tambem solta sementes e flores do mato, que nao contam
  ITENS=$(q "execute as @e[type=minecraft:item] run data get entity @s")
  N=$(grep -c 'id: "minecraft:dirt"' <<< "$ITENS")
  ROTULO=$(grep 'id: "minecraft:dirt"' <<< "$ITENS" | grep -oE '"x[0-9]+"' | tr -d '"x' | sort -n | tail -1)
  echo stop >&3
  for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
}
itens true; LIGADO=$N; ROTULO_LIGADO=$ROTULO
itens false; DESLIGADO=$N
echo "  itens no chao: $LIGADO com a opcao, $DESLIGADO sem"
confere "com a opcao as cinco encostadas viram uma, a do lado e a de cima ficam sozinhas (3 itens)" test "$LIGADO" = 3
confere "o item agrupado mostra o total (x320)" test "$ROTULO_LIGADO" = 320
confere "sem a opcao nada junta (7 itens)" test "$DESLIGADO" = 7
fim
