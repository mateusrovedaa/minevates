#!/bin/bash
# Checagens mecanicas de um PR (docs/principios.md, "Principios de contribuicao").
# Uso: BASE=<ref da base> PR_BODY=<descricao do PR> tools/ci/checagens.sh
# Roda no CI sem segredos; tambem roda local: BASE=origin/main PR_BODY="Closes #1" tools/ci/checagens.sh
set -u
BASE=${BASE:-origin/main}
FALHAS=0
falha() { echo "::error::$1"; FALHAS=$((FALHAS + 1)); }
MUDOU=$(git diff --name-only --diff-filter=AMR "$BASE"...HEAD)

# 1. Ligado a uma issue
if ! grep -Eiq '(closes|fixes|resolves|refs) +#[0-9]+' <<<"${PR_BODY:-}"; then
  falha "A descricao do PR nao liga a uma issue. Use 'Closes #N' (resolve a issue) ou 'Refs #N' (so relacionada). Sem issue? Abra uma antes (CONTRIBUTING.md)."
fi

# 2. Scripts com quebra de linha do Windows
for f in $(grep '\.sh$' <<<"$MUDOU"); do
  if grep -q $'\r' "$f"; then
    falha "$f tem quebra de linha do Windows (CRLF) e o bash nao roda. Salve com LF (no git: core.autocrlf=input)."
  fi
done

# 3. Plugin compilado sem o sha256 no PLUGINS.txt
for f in $(grep '^plugins-patch/.*\.wasm$' <<<"$MUDOU"); do
  sha=$(sha256sum "$f" | cut -d' ' -f1)
  if ! grep -q "$sha" server/plugins/PLUGINS.txt; then
    falha "$f mudou, mas o sha256 dele ($sha) nao esta em server/plugins/PLUGINS.txt."
  fi
done

# 4. Patch do Pumpkin sem explicacao no README
for f in $(grep -E '^pumpkin-patch/[0-9]{4}-.*\.patch$' <<<"$MUDOU"); do
  n=$(basename "$f" | cut -c1-4)
  if ! grep -q "\b$n\b" pumpkin-patch/README.md; then
    falha "$f nao aparece no pumpkin-patch/README.md. Explique o patch $n la (o que muda para quem joga e o teste)."
  fi
done

[ "$FALHAS" -eq 0 ] && echo "Checagens ok." || echo "$FALHAS checagem(ns) falharam."
exit $(( FALHAS > 0 ))
