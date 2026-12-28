#!/bin/bash
# Mapas depois de um kill -9, antes de qualquer autosave (patch 0086): o arquivo ja esta no disco, e o ID
# de um mapa nunca vai para outro, nem quando o kill veio antes de o arquivo existir.
source "$(dirname "$0")/lib.sh"

# aborta "<motivo>": a preparacao falhou, os testes seguintes dariam falhas enganosas
aborta() { echo "ABORTADO: $1"; tail -n 20 "$W/server.log"; exit 2; }

religa() {
  "$PUMPKIN_BIN" < console.in > server.log 2>&1 &
  SP=$!
  for _ in $(seq 120); do
    grep -q "Server is now running" server.log && return
    kill -0 "$SP" 2>/dev/null || break
    sleep 1
  done
  aborta "o servidor nao voltou (veja $W/server.log)"
}

ids() { for f in world/data/map_*.dat; do [ -s "$f" ] && basename "$f" .dat | cut -c5-; done | sort -n; }

# usa_mapa <bot>: usa um mapa vazio e deixa em NOVO o ID do arquivo que apareceu (vazio se nenhum em 20 s)
usa_mapa() {
  local antes; antes=$(ids)
  bot "$1" "wait 4; slot 0; useitem; wait 6; quit"
  local pid=$!
  c "tp $1 0.5 120 0.5"; c "gamemode creative $1"; c "clear $1"; c "give $1 minecraft:map 1"
  NOVO=
  for _ in $(seq 80); do
    NOVO=$(comm -13 <(sort <<< "$antes") <(ids | sort) | head -1)
    [ -n "$NOVO" ] && break
    sleep 0.25
  done
  [ -n "${MATA:-}" ] && { kill -9 "$SP"; wait "$SP" 2>/dev/null; }
  wait "$pid" 2>/dev/null || true
}

servidor
MATA=1 usa_mapa Um
A=$NOVO
confere "kill -9 antes do autosave: o arquivo do mapa esta inteiro" bash -c '
  [ -n "$1" ] && gzip -t "world/data/map_$1.dat" && ! compgen -G "world/data/*.tmp"' _ "$A"

# como se o kill tivesse vindo antes de a gravacao terminar: so o level.dat sabe que o ID foi usado
rm -f "world/data/map_$A.dat"
religa
usa_mapa Dois
B=$NOVO
echo "IDs: antes do kill $A, depois $B"
confere "sem o arquivo, o ID do mapa antigo nao vai para outro" bash -c '[ -n "$1" ] && [ -n "$2" ] && [ "$2" -gt "$1" ]' _ "$A" "$B"

echo stop >&3
for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
kill -0 "$SP" 2>/dev/null && aborta "o servidor nao desligou em 30 s"
religa
usa_mapa Tres
echo "ID depois de um stop: $NOVO"
confere "depois de um stop os IDs seguem sem pular" bash -c '[ -n "$1" ] && [ "$2" = "$(( $1 + 1 ))" ]' _ "$B" "$NOVO"
fim
