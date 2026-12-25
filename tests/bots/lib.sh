# Base dos testes com bots: cada teste faz `source lib.sh`, sobe um servidor local limpo
# com os plugins que escolher, roda bots e confere o resultado no console.
#
#   PUMPKIN_BIN  binario do Pumpkin para o Mac (obrigatorio; o de 26.4.1)
#   MCBOT        bot (padrao: plugins/target/release/mcbot; `cargo build --release -p mcbot`)
#   WASM_DIR     onde estao os .wasm (padrao: plugins-patch, os que estao no painel; os oficiais
#                sem modificacao, como o scripts, vem de tests/bots/wasm/, baixados do painel)
#   PORTA        porta local (padrao 25599)
#   MUNDO        pasta de mundo copiada como world/ antes de ligar (padrao: mundo novo)
#   CONFIG       linhas extras para a secao [world] do pumpkin.toml (ex.: "spawn_cap_only_near_players = false")
#   DADOS        pasta copiada por cima de plugins/data/ antes de ligar (configs do teste)
#   AJUSTE       expressao do sed aplicada ao pumpkin.toml (ex.: "s/^simulation_distance = .*/simulation_distance = 6/")
set -u
RAIZ=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
: "${PUMPKIN_BIN:?defina PUMPKIN_BIN com o binario do Pumpkin para o Mac}"
MCBOT=${MCBOT:-$RAIZ/plugins/target/release/mcbot}
WASM_DIR=${WASM_DIR:-$RAIZ/plugins-patch}
PORTA=${PORTA:-25599}
NOME=$(basename "$0" .sh)
W=${TMPDIR:-/tmp}/minevates-bots/$NOME-$PORTA   # a porta no nome: dois testes iguais em paralelo nao se misturam
OKS=0; FALHAS=0; SP=

# servidor <plugin>...: pasta limpa, config do repo com ajustes de laboratorio, e liga.
# Bedrock, telemetria e aviso de versao ficam desligados. Com o plugin skins o servidor ainda consulta
# a Mojang (skin pelo nome do bot).
servidor() {
  rm -rf "$W" && mkdir -p "$W/plugins/data" && cd "$W" || exit 2
  sed -e "s|^address = \"0.0.0.0:26568\"|address = \"127.0.0.1:$PORTA\"|" \
      -e 's/^encryption = true/encryption = false/' -e 's/^allow_flight = false/allow_flight = true/' \
      -e 's/^spawn_protection = 16/spawn_protection = 0/' "$RAIZ/server/pumpkin.toml" |
    awk '/^\[(networking.bedrock|telemetry|update_checker)\]/{b=1} /^\[/&&!/(bedrock|telemetry|update_checker)\]/{b=0} b&&/^enabled = true/{$0="enabled = false"} 1' > pumpkin.toml
  [ -n "${AJUSTE:-}" ] && sed -i '' -e "$AJUSTE" pumpkin.toml
  [ -n "${CONFIG:-}" ] && CONFIG="$CONFIG" awk '{print} /^\[world\]$/{print ENVIRON["CONFIG"]}' pumpkin.toml > p.tmp && mv p.tmp pumpkin.toml
  for p in "$@"; do
    # nesta ordem (o ls ordenava por caminho e um oficial velho de tests/bots/wasm passava na frente)
    local f; for f in "$WASM_DIR/$p"-*.wasm "$WASM_DIR/$p.wasm" "$RAIZ/tests/bots/wasm/$p.wasm" ""; do [ -f "$f" ] && break; done
    [ -n "$f" ] || { echo "sem wasm de $p (oficial? tools/painel.py baixar plugins/$p.wasm tests/bots/wasm/$p.wasm)"; exit 2; }
    cp "$f" "plugins/$p.wasm"
    [ -d "$RAIZ/server/plugins/data/$p" ] && cp -R "$RAIZ/server/plugins/data/$p" plugins/data/
  done
  [ -n "${DADOS:-}" ] && cp -R "$DADOS"/. plugins/data/
  [ -n "${MUNDO:-}" ] && cp -R "$MUNDO" world
  rm -f console.in && mkfifo console.in
  exec 3<>console.in
  "$PUMPKIN_BIN" < console.in > server.log 2>&1 &
  SP=$!
  trap 'kill -9 $SP 2>/dev/null; jobs -p | xargs kill 2>/dev/null' EXIT
  for _ in $(seq 120); do grep -q "Server is now running" server.log && return; sleep 1; done
  echo "servidor nao ligou (veja $W/server.log)"; exit 2
}

# c <comando>: manda no console.  q <comando>: manda e devolve o que o console respondeu.
c() { echo "$*" >&3; sleep 0.5; }
q() { local n; n=$(wc -l < server.log); echo "$*" >&3; sleep "${ESPERA:-1}"; tail -n +$((n + 1)) server.log; }

# bot <nome> "<roteiro>": bot em segundo plano, saida em <nome>.log (roteiro: veja mcbot).
# So volta com o bot dentro do jogo (um comando no console antes disso seria desfeito pelo spawn); a linha
# de entrada sai depois do teleporte inicial. O mesmo nome pode entrar de novo: so vale linha nova.
bot() {
  local n; n=$(wc -l < "$W/server.log")
  "$MCBOT" "127.0.0.1:$PORTA" "$1" "$2" > "$W/$1.log" 2>&1 &
  for _ in $(seq 150); do
    tail -n +$((n + 1)) "$W/server.log" | grep -q " $1 joined the game" && { sleep 1; return; }
    grep -q "^KICK" "$W/$1.log" && break
    sleep 0.2
  done
  echo "  FALHOU  o bot $1 nao entrou (veja $W/$1.log)"; exit 1
}

# confere "<o que>" <comando...>: OK se o comando der certo.
confere() {
  local d=$1; shift
  if "$@" > /dev/null 2>&1; then echo "  OK      $d"; OKS=$((OKS + 1)); else echo "  FALHOU  $d"; FALHAS=$((FALHAS + 1)); fi
}
nao() { ! "$@"; }                         # confere "..." nao tem ...
tem() { q "$1" | grep -q -- "$2"; }      # tem "<comando>" "<texto na resposta>"
# sem "data get ..." "<texto>": os dados vieram e nao tem o texto (quem saiu ou bloco sem carregar nao conta)
sem() { local r; r=$(q "$1"); grep -q "has the following" <<< "$r" && ! grep -q -- "$2" <<< "$r"; }
bloco() { tem "execute if block $1 $2" "Test passed"; }   # bloco "x y z" minecraft:stone

fim() {
  echo stop >&3
  for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
  echo "$NOME: $OKS ok, $FALHAS falha(s)  (logs em $W)"
  [ "$FALHAS" -eq 0 ]
}
