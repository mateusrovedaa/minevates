#!/bin/bash
# Mapas de exploracao e tesouro (patch 0077): baus geram map_id/item_name e segurar *_map envia CMapItemData.
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 120; quit"
c "tp Olho 0.5 120 0.5"; c "gamemode survival Olho"; sleep 2
c "fill -2 119 -2 3 119 2 minecraft:stone"; c "fill -2 120 -2 3 123 2 minecraft:air"
c 'setblock 1 120 0 minecraft:chest{LootTable:"minecraft:chests/shipwreck_map"}'
c 'setblock -1 120 0 minecraft:chest{LootTable:"minecraft:chests/abandoned_camp_common_chest"}'
sleep 2

c "perfil lento 100"
q "perfil" > /dev/null

bot Abre "wait 3; place 1 120 0; wait 2; closewin; wait 1; place -1 120 0; wait 2; closewin; wait 1; quit"
ABRE_PID=$!
c "tp Abre 0.5 120 0.5"; c "gamemode survival Abre"

CAMP=""
for _ in $(seq 20); do
  CAMP=$(q "data get block -1 120 0 Items")
  echo "$CAMP" | grep -q "abandoned_camp_map" && break
  sleep 1
done
wait "$ABRE_PID" 2>/dev/null || true
SHIP=$(q "data get block 1 120 0 Items")

PERFIL=$(ESPERA=2 q "perfil")
echo "$PERFIL" | grep -E "Perfil dos|TOTAL do tick|pacotes  |pior tick" || true
echo "ticks lentos (overworld): $(grep -c "tick lento em minecraft:overworld" "$W/server.log" 2>/dev/null || true)"
confere "abrir baus de mapa nao gera tick lento (> 100 ms)" nao grep -q "tick lento em minecraft:overworld" "$W/server.log"

confere "bau de naufragio gera buried_treasure_map com map_id" bash -c 'echo "$1" | grep -q "buried_treasure_map" && echo "$1" | grep -q "map_id:"' _ "$SHIP"
confere "bau de acampamento gera abandoned_camp_map com map_id e item_name" bash -c 'echo "$1" | grep -q "abandoned_camp_map" && echo "$1" | grep -q "map_id:" && echo "$1" | grep -q "_camp_map"' _ "$CAMP"

acha_slot() {
  local item="$1" data="$2"
  awk -v target="$item" '
  {
    depth = 0; chunk = ""
    for (i = 1; i <= length($0); i++) {
      ch = substr($0, i, 1)
      if (ch == "{") {
        if (depth == 0) chunk = ""
        depth++
      }
      if (depth > 0) chunk = chunk ch
      if (ch == "}") {
        depth--
        if (depth == 0 && index(chunk, target) > 0) {
          if (match(chunk, /Slot: *[0-9]+b/)) {
            s = substr(chunk, RSTART, RLENGTH)
            gsub(/[^0-9]/, "", s)
            print s
            exit
          }
        }
      }
    }
  }
  ' <<< "$data"
}

# desenho <log do bot>: uma linha por envio dos pixels: quantos, a soma das cores e o marcador do destino
# (o ultimo icone; o do jogador vem antes e muda com a posicao)
desenho() { sed -nE 's/^MAP [0-9]+ .*bytes=16384 (filled=[0-9]+ sum=[0-9]+) list=\[.*;([0-9]+:[^];]+)\].*/\1 marcador=\2/p' "$1"; }

# aborta "<motivo>": a preparacao falhou, os testes seguintes dariam falhas enganosas
aborta() { echo "ABORTADO: $1"; tail -n 20 "$W/server.log"; exit 2; }

CAMP_SLOT=$(acha_slot "abandoned_camp_map" "$CAMP")
if [ -n "$CAMP_SLOT" ]; then
  bot Acamp "wait 3; place -1 120 0; wait 2; click $CAMP_SLOT 0 1; wait 1; closewin; slot 8; wait 4; quit"
  ACAMP_PID=$!
  c "tp Acamp 0.5 120 0.5"; c "gamemode survival Acamp"
  for _ in $(seq 30); do
    grep -qE '^MAP [0-9]+ icons=[2-9].*bytes=16384 filled=[1-9]' "$W/Acamp.log" 2>/dev/null && break
    kill -0 "$ACAMP_PID" 2>/dev/null || break
    sleep 1
  done
  wait "$ACAMP_PID" 2>/dev/null || true
  confere "segurar abandoned_camp_map envia CMapItemData com icone de destino e previa" grep -qE '^MAP [0-9]+ icons=[2-9].*bytes=16384 filled=[1-9]' "$W/Acamp.log"
else
  confere "achou slot do abandoned_camp_map no bau" false
fi

# o mapa e gravado ao ser criado: um kill antes do autosave nao pode deixar o item em branco (patch 0086)
IDS=$(echo "$SHIP $CAMP" | grep -oE 'map_id: *[0-9]+' | grep -oE '[0-9]+' | sort -u)
confere "mapas dos baus chegam ao disco sem stop nem save-all" bash -c '
  [ -n "$2" ] || exit 1
  for _ in $(seq 20); do
    falta=0
    for id in $2; do [ -s "$1/world/data/map_$id.dat" ] || falta=1; done
    [ "$falta" = 0 ] && exit 0
    sleep 1
  done
  exit 1' _ "$W" "$IDS"

SLOT=$(acha_slot "buried_treasure_map" "$SHIP")

if [ -n "$SLOT" ]; then
  bot Mao "wait 3; place 1 120 0; wait 2; click $SLOT 0 1; wait 1; closewin; slot 8; wait 4; quit"
  MAO_PID=$!
  c "tp Mao 0.5 120 0.5"; c "gamemode survival Mao"
  for _ in $(seq 20); do
    grep -qE '^MAP [0-9]+ icons=[2-9].*bytes=16384 filled=[1-9]' "$W/Mao.log" 2>/dev/null && break
    kill -0 "$MAO_PID" 2>/dev/null || break
    sleep 1
  done
  wait "$MAO_PID" 2>/dev/null || true
  confere "segurar buried_treasure_map envia CMapItemData com icone de destino e previa" grep -qE '^MAP [0-9]+ icons=[2-9].*bytes=16384 filled=[1-9]' "$W/Mao.log"

  cp "$W/Mao.log" "$W/Mao-1.log"
  sleep 1
  bot Mao "wait 3; slot 8; wait 4; quit"
  MAO_PID=$!
  for _ in $(seq 20); do
    grep -qE '^MAP [0-9]+ icons=[2-9].*bytes=16384 filled=[1-9]' "$W/Mao.log" 2>/dev/null && break
    kill -0 "$MAO_PID" 2>/dev/null || break
    sleep 1
  done
  wait "$MAO_PID" 2>/dev/null || true
  confere "reconectar segurando buried_treasure_map reenvia previa de pixels" grep -qE '^MAP [0-9]+ icons=[2-9].*bytes=16384 filled=[1-9]' "$W/Mao.log"

  LOC=$(ESPERA=2 q "execute positioned 1 120 0 run locate structure minecraft:buried_treasure")
  COORDS=$(echo "$LOC" | grep -oE '\[[-0-9]+, ~, [-0-9]+\]' | head -1)
  TX=$(echo "$COORDS" | sed -E 's/\[([-0-9]+), ~, ([-0-9]+)\]/\1/')
  TZ=$(echo "$COORDS" | sed -E 's/\[([-0-9]+), ~, ([-0-9]+)\]/\2/')
  confere "locate de buried_treasure cai em +9,+9 do chunk" bash -c '
    [ -n "$1" ] && [ -n "$2" ] &&
    [ $(( (($1 % 16) + 16) % 16 )) -eq 9 ] &&
    [ $(( (($2 % 16) + 16) % 16 )) -eq 9 ]
  ' _ "$TX" "$TZ"

  if [ -n "$TX" ] && [ -n "$TZ" ]; then
    rm -f "$W/Mao.log"
    bot Mao "wait 3; slot 8; wait 12; quit"
    MAO_PID=$!
    c "gamemode creative Mao"
    c "tp Mao $TX 120 $TZ"
    for _ in $(seq 20); do
      grep -qE '^MAP [0-9]+ icons=2 .*list=\[' "$W/Mao.log" 2>/dev/null && break
      kill -0 "$MAO_PID" 2>/dev/null || break
      sleep 1
    done

    N_BEFORE=$(wc -l < "$W/server.log")
    for Y in $(seq 35 85); do
      echo "execute if block $TX $Y $TZ minecraft:chest" >&3
    done
    sleep 2
    confere "bau de tesouro nasce exatamente na coluna localizada ($TX, y, $TZ)" bash -c 'tail -n +$(( $1 + 1 )) "$2" | grep -q "Test passed"' _ "$N_BEFORE" "$W/server.log"

    wait "$MAO_PID" 2>/dev/null || true

    confere "X vermelho do mapa coincide com o jogador sobre o bau (|dx|,|dz|<=1)" bash -c '
      line=$(grep -E "^MAP [0-9]+ icons=2 .*list=\[" "$1" | tail -n 1)
      [ -n "$line" ] || exit 1
      list=$(echo "$line" | sed -E "s/.*list=\[([^]]*)\].*/\1/")
      awk -F";" '\''{
        if (NF != 2) exit 1
        split($1, a, ":"); split(a[2], p0, ",")
        split($2, b, ":"); split(b[2], p1, ",")
        dx = p0[1] - p1[1]; if (dx < 0) dx = -dx
        dz = p0[2] - p1[2]; if (dz < 0) dz = -dz
        exit !(dx <= 1 && dz <= 1)
      }'\'' <<< "$list"
    ' _ "$W/Mao.log"
  fi

  # desenho do mapa antes do reinicio. Mao vai para longe da area do mapa (nada e redesenhado la), e a
  # ultima vez que o servidor mandou os pixels e o desenho final
  rm -f "$W/Mao.log"
  bot Mao "wait 3; slot 8; wait 10; quit"
  MAO_PID=$!
  c "gamemode creative Mao"; c "tp Mao 5000 120 5000"
  wait "$MAO_PID" 2>/dev/null || true
  ANTES=$(desenho "$W/Mao.log" | tail -n 1)

  # reinicia o servidor na mesma pasta e confere que data/map_*.dat mantem previa e marcador
  echo stop >&3
  for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
  kill -0 "$SP" 2>/dev/null && aborta "o servidor nao desligou em 30 s, o reinicio nao foi testado (veja $W/server.log)"
  confere "servidor salva arquivo data/map_*.dat" bash -c 'compgen -G "$1/world/data/map_*.dat" > /dev/null' _ "$W"
  # mapa 500: o servidor parou antes de a busca terminar, e o arquivo so tem o pedido (minevates_request:
  # buried_treasure a partir de 1 120 0). Ao segurar o mapa, a busca e refeita
  mkdir -p world/data
  base64 -d > world/data/map_500.dat <<< "H4sIAAAAAAAC/+3cTU7DMBCG4bH6Q2mFRFU2XIMlKyQ4AAvENjLx0FpJY7CdEnoZrooDSD0Cm/fZjO1vNL7BLEUmsnqw2T5rTD50IpuvpUxdeTEyS7Vt1Szk3Pm9dj/5Zu87raN9zbfhoPEjxNYZuczR1o3vto8h+Vz6jJF137V+77O6p7+wPM7bUDfqyq9nw712WaOI3JXb8XQ7k3kd2hBTOQsAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAPh/S1mPGwcONmuqor73mvJEzFAiU+pnqUOpx7F3IStXYt/ZcQWBXJ9WFbz00aurclSb+qgLWTqtQ/ztm8USDUamxxD2ZehFUhvrXRWt830qc2+MXKXGv1U6+HH8tqp3fdeMkXwD0dVByEJBAAA="
  "$PUMPKIN_BIN" < console.in > server2.log 2>&1 &
  SP=$!
  for _ in $(seq 120); do
    grep -q "Server is now running" server2.log && break
    kill -0 "$SP" 2>/dev/null || break
    sleep 1
  done
  grep -q "Server is now running" server2.log || aborta "o servidor nao voltou depois do stop (veja $W/server2.log)"
  mv server.log server1.log && ln -s server2.log server.log

  # Mao entra longe do mapa, onde saiu: o primeiro desenho que chega e o do arquivo, sem nada redesenhado
  rm -f "$W/Mao.log"
  bot Mao "wait 3; slot 8; wait 4; quit"
  MAO_PID=$!
  wait "$MAO_PID" 2>/dev/null || true
  DEPOIS=$(desenho "$W/Mao.log" | head -n 1)
  echo "desenho antes: $ANTES | depois: $DEPOIS"
  confere "reiniciar o servidor preserva os mesmos pixels e o marcador do buried_treasure_map" bash -c '
    echo "$1" | grep -qE "^filled=[1-9]" && [ "$1" = "$2" ]' _ "$ANTES" "$DEPOIS"

  bot Volta "wait 6; slot 0; wait 8; quit"
  VOLTA_PID=$!
  c "tp Volta 0.5 120 0.5"; c "gamemode survival Volta"; c "clear Volta"
  c "give Volta minecraft:buried_treasure_map[minecraft:map_id=500] 1"
  for _ in $(seq 20); do
    grep -qE '^MAP 500 icons=[2-9].*bytes=16384 filled=[1-9]' "$W/Volta.log" 2>/dev/null && break
    kill -0 "$VOLTA_PID" 2>/dev/null || break
    sleep 1
  done
  wait "$VOLTA_PID" 2>/dev/null || true
  confere "mapa que parou no meio da busca e refeito ao segurar" grep -qE '^MAP 500 icons=[2-9].*bytes=16384 filled=[1-9]' "$W/Volta.log"
else
  confere "achou slot do buried_treasure_map no bau" false
fi
fim
