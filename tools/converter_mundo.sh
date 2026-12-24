#!/bin/bash
# Converte um mundo do nosso Pumpkin 26.3 para o 26.4.1, fora do servidor, e confere.
# Roteiro completo em docs/migracao-mundo-26.4.md.
#
#   PUMPKIN_263=... PUMPKIN_264=... FONTE_PUMPKIN=... tools/converter_mundo.sh MUNDO PASTA_NOVA
#
# MUNDO é a pasta world/ baixada do servidor parado (não é alterada). PASTA_NOVA
# não pode existir; o mundo convertido fica em PASTA_NOVA/world.
set -euo pipefail

[ $# = 2 ] || { sed -n '2,10p' "$0"; exit 2; }
: "${PUMPKIN_263:?binário do Pumpkin 26.3 em produção}" "${PUMPKIN_264:?binário do 26.4.1}"
: "${FONTE_PUMPKIN:?clone do Pumpkin com o commit do 26.3}"
MUNDO=$1 DESTINO=$2 PORTA=${PORTA:-25610}
TOOLS=$(cd "$(dirname "$0")" && pwd)

[ -f "$MUNDO/level.dat" ] || { echo "sem level.dat em $MUNDO" >&2; exit 1; }
mkdir "$DESTINO"
MUNDO=$(cd "$MUNDO" && pwd)
cp -R "$MUNDO" "$DESTINO/world"
chmod -R u+w "$DESTINO/world"
cd "$DESTINO"

# Configuração só para converter: nada ouve fora de 127.0.0.1, sem plugins.
cat > pumpkin.toml <<EOF
default_level_name = "world"

[world.chunk]
type = "pump"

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

echo "== 1. 26.3: pump -> anvil (apaga os .pump desta cópia)"
"$PUMPKIN_263" --convert-world anvil 2>&1 | tee 1-anvil.log
grep -q "Converted .* to anvil format" 1-anvil.log

echo "== 2. 26.4.1: --force-upgrade, volta para pump ao subir, e para"
mkfifo console
exec 3<>console
"$PUMPKIN_264" --force-upgrade < console > 2-upgrade.log 2>&1 &
PID=$!
until grep -q "Started server" 2-upgrade.log; do
    kill -0 $PID 2>/dev/null || { cat 2-upgrade.log >&2; exit 1; }
    sleep 1
done
echo stop >&3
wait $PID
exec 3>&-
rm console
if grep -E "ERROR|panicked" 2-upgrade.log; then exit 1; fi
[ -z "$(find world -name 'r.*.mca' -path '*/region/*')" ] || { echo "sobrou região anvil" >&2; exit 1; }

echo "== 3. compara o original com o convertido"
# Depois de subir o servidor, relógios e raids andam: veja a lista no roteiro.
python3 "$TOOLS/comparar_mundo.py" "$MUNDO" world --fonte263 "$FONTE_PUMPKIN" | tee 3-comparacao.txt || true
echo "mundo convertido em $PWD/world; leia $PWD/3-comparacao.txt antes de enviar"
