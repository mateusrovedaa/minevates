#!/bin/bash
# Converte um mundo do nosso Pumpkin 26.3 para o 26.4.1, fora do servidor, e confere.
# Roteiro completo em docs/migracao-mundo-26.4.md.
#
#   PUMPKIN_263=... PUMPKIN_264=... FONTE_PUMPKIN=... tools/converter_mundo.sh MUNDO PASTA_NOVA
#
# MUNDO é a pasta world/ baixada do servidor parado (não é alterada). PASTA_NOVA
# não pode existir; o mundo convertido fica em PASTA_NOVA/world. Sai com 0 só se a
# comparação não achou nada inesperado.
set -euo pipefail

erro() { echo "ERRO: $*" >&2; exit 1; }
absoluto() { echo "$(cd "$(dirname "$1")" && pwd -P)/$(basename "$1")"; }

[ $# = 2 ] || { sed -n '2,11p' "$0"; exit 2; }
: "${PUMPKIN_263:?binário do Pumpkin 26.3 em produção}" "${PUMPKIN_264:?binário do 26.4.1}"
: "${FONTE_PUMPKIN:?clone do Pumpkin com o commit do 26.3}"
PORTA=${PORTA:-25610}
ESPERA=${ESPERA:-1800} # segundos para a master subir ou parar
TOOLS=$(cd "$(dirname "$0")" && pwd -P)
# o script muda de pasta: caminhos relativos deixariam de valer
PUMPKIN_263=$(absoluto "$PUMPKIN_263")
PUMPKIN_264=$(absoluto "$PUMPKIN_264")
FONTE_PUMPKIN=$(cd "$FONTE_PUMPKIN" && pwd -P)

# pwd -P: se MUNDO for um link, copiar o link faria a conversão apagar o original
MUNDO=$(cd "$1" && pwd -P) || erro "não achei $1"
[ -f "$MUNDO/level.dat" ] || erro "sem level.dat em $1"
[ -z "$(find "$MUNDO" -type l | head -1)" ] || erro "há link simbólico dentro de $1; a cópia apontaria para fora"
[ ! -e "$2" ] || erro "$2 já existe"
DESTINO=$(absoluto "$2") || erro "a pasta acima de $2 não existe"
case "$DESTINO/" in "$MUNDO"/*) erro "$2 fica dentro do mundo de origem" ;; esac

PRECISA=$((5 * $(du -sk "$MUNDO" | cut -f1)))
LIVRE=${LIVRE_KB:-$(df -Pk "$(dirname "$DESTINO")" | awk 'NR==2 {print $4}')}
[ "$LIVRE" -ge "$PRECISA" ] || erro "pouco disco: precisa de $((PRECISA / 1024)) MB (5x o mundo), há $((LIVRE / 1024)) MB"

mkdir "$DESTINO" "$DESTINO/world"
cp -R "$MUNDO/." "$DESTINO/world"
chmod -R u+w "$DESTINO/world"
cd "$DESTINO"

# Configuração só para converter: nada ouve fora de 127.0.0.1, sem plugins.
configurar() {
    cat > pumpkin.toml <<EOF
default_level_name = "world"

[world.chunk]
type = "$1"

[networking.java]
address = "127.0.0.1:$PORTA"

[networking.bedrock]
enabled = false

[networking.bedrock.nethernet]
enabled = false

[plugins]
enabled = false

[telemetry]
enabled = false

[update_checker]
enabled = false
EOF
}

sobrou_anvil() { find world -name 'r.*.mca' \( -path '*/region/*' -o -path '*/entities/*' \) | head -1; }

echo "== 1. 26.3: pump -> anvil (apaga os .pump desta cópia)"
configurar pump
"$PUMPKIN_263" --convert-world anvil 2>&1 | tee 1-anvil.log
grep -q "Converted .* to anvil format" 1-anvil.log || erro "o 26.3 não converteu"
if grep -q "invalid entry" 1-anvil.log; then erro "o 26.3 pulou um chunk do .pump (1-anvil.log)"; fi

echo "== 2. mantém escuro o que ainda não foi iluminado"
python3 "$TOOLS/preparar_luz.py" world

echo "== 3. 26.4.1: --force-upgrade, volta para pump ao subir, e para"
mkfifo console
exec 3<>console
PID=
trap '[ -z "$PID" ] || kill "$PID" 2>/dev/null || true' EXIT
"$PUMPKIN_264" --force-upgrade < console > 2-upgrade.log 2>&1 &
PID=$!
n=0
until grep -q "Started server" 2-upgrade.log; do
    kill -0 $PID 2>/dev/null || { cat 2-upgrade.log >&2; erro "a master saiu antes de subir"; }
    [ $((n += 1)) -le "$ESPERA" ] || erro "a master não subiu em $ESPERA s (2-upgrade.log)"
    sleep 1
done
echo stop >&3
n=0
while kill -0 $PID 2>/dev/null; do
    [ $((n += 1)) -le "$ESPERA" ] || erro "a master não parou em $ESPERA s"
    sleep 1
done
wait $PID || erro "a master saiu com erro (2-upgrade.log)"
PID=
exec 3>&-
rm console
if grep -E "ERROR|panicked" 2-upgrade.log; then erro "erro no log da master"; fi
[ -z "$(sobrou_anvil)" ] || erro "sobrou região anvil: $(sobrou_anvil)"

echo "== 4. compara o original com o convertido"
RC=0
python3 "$TOOLS/comparar_mundo.py" "$MUNDO" world --fonte263 "$FONTE_PUMPKIN" | tee 3-comparacao.txt || RC=$?
[ $RC = 0 ] || { echo "NÃO ENVIE o mundo: veja INESPERADAS em $PWD/3-comparacao.txt" >&2; exit $RC; }

# para conferir depois do envio (antes de ligar o servidor)
(cd world && find . -type f ! -name session.lock -print0 | sort -z | xargs -0 shasum -a 256) > manifesto.sha256
echo "mundo convertido em $PWD/world; manifesto em $PWD/manifesto.sha256"
TERRAIN=$(awk '/chunk \| status terrain \| Heightmaps sumiu/ {print $1; exit}' 3-comparacao.txt)
if [ -n "$TERRAIN" ]; then
    echo "ATENÇÃO: $TERRAIN chunk(s) em status terrain. Este mundo SÓ pode subir num binário 26.4.1 com o patch" >&2
    echo "dos heightmaps; sem ele as cavernas desses chunks ficam com luz do céu 15 (este script não confere o patch)." >&2
fi
