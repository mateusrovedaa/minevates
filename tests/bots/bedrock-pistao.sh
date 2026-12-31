#!/bin/bash
# Quebra de bedrock com pistao e TNT (patch 0095, issue #200): a montagem manual da Wiki, com o bot
# no lugar do autoclicker. Um pistao estendido sobre o alvo (bedrock, moldura do portal do End ou
# end gateway), virado para cima, ligado por uma alavanca em cima de um bloco de terra; a TNT do
# lado destroi alavanca, terra e pistao. Se a alavanca ou a terra somem antes do pistao, o pistao
# perde a energia e pede para recolher (o evento fica na fila); no tick seguinte o bot, que tenta
# colocar um pistao virado para baixo a cada 20 ms, coloca um novo no lugar. Com a chave ligada, o
# evento roda depois dos pacotes dos jogadores, chega ao pistao novo e ele apaga o alvo. Sem a chave
# (e sem o patch), o evento roda no comeco do tick, antes do pistao novo, e o alvo fica.
# A explosao quebra os blocos em ordem sorteada (como no jogo oficial): o pistao pode sumir antes da
# alavanca e da terra, e aí nao ha evento. Por isso cada rodada tenta varias vezes.
source "$(dirname "$0")/lib.sh"

# uma tentativa: monta, liga a TNT e deixa o bot clicando; responde se o alvo sumiu
tentativa() {   # tentativa <bot> <alvo>
  local bot=$1 alvo=$2 spam="" _
  c "fill -4 119 -6 5 119 5 minecraft:stone"; c "fill -4 120 -6 5 126 5 minecraft:air"
  c "fill -3 120 -2 3 124 -2 minecraft:obsidian"           # o bot fica atras, sem levar a explosao
  c "setblock 0 120 0 minecraft:$alvo"
  c "setblock 0 121 0 minecraft:piston[facing=up]"
  c "setblock 1 121 0 minecraft:dirt"
  c "setblock 1 122 0 minecraft:lever[face=floor,facing=north,powered=true]"
  c "setblock -1 120 0 minecraft:stone"; c "setblock -1 121 0 minecraft:tnt"
  sleep 1
  confere "[$chave/$bot] pistao estendido sobre $alvo" bloco "0 122 0" minecraft:piston_head
  for _ in $(seq 300); do spam="$spam; place 0 120 0 1; wait 0.02"; done
  bot "$bot" "wait 4; look 0 -90$spam; quit"
  local bp=$!
  c "gamemode creative $bot"; c "give $bot minecraft:piston 64"; c "tp $bot 0.5 120 -3.5"
  c "setblock -2 121 0 minecraft:redstone_block"          # acende a TNT: explode em 4 s
  for _ in $(seq 20); do kill -0 "$bp" 2>/dev/null || break; sleep 1; done
  # chunk descarregado le como ar e pareceria que o alvo sumiu: a parede de obsidiana tem de estar la
  confere "[$chave/$bot] chunk carregado" bloco "0 120 -2" minecraft:obsidian || return 1
  confere "[$chave/$bot] a TNT explodiu" nao bloco "1 121 0" minecraft:dirt
  bloco "0 120 0" "minecraft:$alvo" || return 0
  # o alvo ficou: o pistao novo tem de estar la, virado para ele (prova que a montagem rodou e que
  # so a ordem dos eventos o salvou). Quando ele some, o bot segue clicando no buraco e mexe ali.
  confere "[$chave/$bot] o bot pos um pistao virado para $alvo" bloco "0 121 0" "minecraft:piston[facing=down]"
  return 1
}

for chave in false true; do
  AJUSTE="s/^vanilla_piston_block_events = .*/vanilla_piston_block_events = $chave/" servidor
  confere "[$chave] chave no pumpkin.toml" grep -qx "vanilla_piston_block_events = $chave" pumpkin.toml
  bot Olho "wait 3600; quit"   # sem o patch a rodada ligada faz as 45 tentativas (~17 min)
  sleep 3
  c "tp Olho 0.5 120 -5.5"
  if [ "$chave" = true ]; then
    for alvo in bedrock end_portal_frame end_gateway; do
      quebrou=0
      for n in $(seq 15); do
        if tentativa "M${alvo:4:3}$n" "$alvo"; then quebrou=$n; break; fi
      done
      confere "[true] $alvo some (tentativa $quebrou de ate 15)" test "$quebrou" -gt 0
    done
  else
    ficou=0
    for n in $(seq 8); do tentativa "Mbed$n" bedrock || ficou=$((ficou + 1)); done
    confere "[false] a bedrock fica nas 8 tentativas ($ficou)" test "$ficou" -eq 8
  fi
  echo stop >&3
  for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
  kill -9 "$SP" 2>/dev/null; wait "$SP" 2>/dev/null   # a proxima rodada apaga a pasta e usa a porta
done
echo "$NOME: $OKS ok, $FALHAS falha(s)  (logs em $W)"
[ "$FALHAS" -eq 0 ]
