#!/bin/bash
# Carga do desenho das linhas (claims): BOTS jogadores, cada um no meio de um terreno proprio de
# LADO x LADO com /claim ver ligado, 1 em cada ANDAM (4) andando como um jogador (4 blocos por segundo, 24
# para la e 24 para ca, cada um com o passo num decimo de segundo diferente; ANDAM=0: todos parados). Mede por SEGUNDOS, depois de ESPERA
# segundos para o mundo carregar, o que o plugin diz no log (uma linha a cada 10 s, com
# RUST_LOG=debug) e quantos "prazo de evento estourado" o servidor registrou.
#
# No RESULTADO, media_ms e pior_ms sao o tempo de um desenho (o plugin desenha a cada 10 ticks);
# desenhados_por_vez e atrasados_por_vez dizem quantos jogadores tiveram a lista refeita, ou ficaram
# para a vez seguinte, em cada desenho; tps e o ritmo do servidor na medida (20 = normal). Com tps
# baixo a maquina do teste nao deu conta do mundo, e quem anda e redesenhado mais vezes por desenho.
#
#   BOTS=50 SEGUNDOS=60 PUMPKIN_BIN=... tests/bots/claims-carga.sh
#
# LADO=60 VAO=2 faz uma vila: terrenos colados (VAO blocos entre eles), em que cada um ve tambem os vizinhos.
# MEXE=1 poe mais um bot, longe dos outros e sem linha, criando e apagando um terreno sem parar.
# TODOS=1 liga os 13 plugins do servidor, que dividem a mesma trava, e cada bot faz o cadastro ao entrar.
# prazo_estourado conta so a medida; prazo_na_entrada, o que veio antes dela. O servidor escreve no
# maximo 20 avisos desses por hora: se eles acabaram, a contagem nao vale e o teste falha.
#
# A ultima linha, "RESULTADO ...", traz os numeros: tools/claims_carga.py junta varias numa tabela.
# Cada terreno e de um jogador diferente: e o pior caso, porque a altura do chao guardada pelo
# plugin nao e aproveitada entre eles.
#
# As medidas do PR #121 foram feitas com 10, 20, 50 e 100 bots. 100 jogadores com a linha ligada ao
# mesmo tempo e bem mais do que o Minevates recebe hoje: e o teto do teste de proposito, para a
# folga aparecer nos numeros.
BOTS=${BOTS:-10}; LADO=${LADO:-200}; SEGUNDOS=${SEGUNDOS:-60}; ESPERA=${ESPERA_MUNDO:-60}; ANDAM=${ANDAM:-4}; VAO=${VAO:-8}; MEXE=${MEXE:-0}; TODOS=${TODOS:-0}
LIMITE_MS=${LIMITE_MS:-50}
export RUST_LOG=debug
source "$(dirname "$0")/lib.sh"
entrada="wait 14"
if [ "$TODOS" = 1 ]; then
  # Todos os bots saem do mesmo IP, e o login aceita 3 contas por IP: aqui, sem limite
  if [ -z "${DADOS:-}" ]; then
    DADOS=$(mktemp -d) && mkdir "$DADOS/login"
    sed 's/^max-accounts-per-ip = .*/max-accounts-per-ip = 0/' "$RAIZ/server/plugins/data/login/config.toml" > "$DADOS/login/config.toml"
  fi
  SENHA="bot${RANDOM}x${RANDOM}"  # so para esta rodada
  entrada="wait 4; cmd register $SENHA $SENHA; wait 10"
  servidor basics blocklog claims clans eventos graves login oldpvp perms regions rewards scripts skins
  confere "os 13 plugins carregam" test "$(grep -c "Loaded [a-z]* (0" server.log)" -eq 13
else
  servidor claims
fi

# Um pedaco de pedra no ar, na divisa norte de cada terreno, antes de ele existir: em cima do mar nao ha
# linha (a agua nao e trocada por vidro), e o bot desse terreno ficaria fora da conta de quem tem linha.
# O chunk leva uns segundos para carregar: a pedra de um bot vai 4 bots depois dele, e de novo 6 depois.
pedra=()
pedras() { local j; for j in $(($1 - 4)) $(($1 - 6)); do [ "$j" -ge 0 ] && [ "$j" -lt "$BOTS" ] && echo "${pedra[j]}" >&3; done; return 0; }

COLS=$(awk -v n="$BOTS" 'BEGIN{c=int(sqrt(n)); if(c*c<n)c++; print c}')
PASSO=$((LADO + VAO))
# Os bots entram um a um (1,5 s cada): quem anda tem de andar ate o fim da medida do ultimo
ida=$(for _ in 1 2 3 4 5 6; do printf '; move 4 0 0; wait 1'; done); volta=${ida//move 4/move -4}
anda=$(for _ in $(seq $(( (BOTS * 2 + ESPERA + SEGUNDOS + 120) / 12 + 1 ))); do printf '%s' "$ida$volta"; done)
for i in $(seq 0 $((BOTS - 1))); do
  x=$((1000 + (i % COLS) * PASSO)); z=$((1000 + (i / COLS) * PASSO))
  roteiro="$entrada; cmd claim criar $LADO; wait 3; cmd claim ver"
  if [ "$ANDAM" -gt 0 ] && [ $((i % ANDAM)) -eq 0 ]; then roteiro="$roteiro; wait 0.$(( (i / ANDAM * 3) % 10 ))$anda; quit"; else roteiro="$roteiro; wait $((ESPERA + SEGUNDOS + 600)); quit"; fi
  bot "Carga$i" "$roteiro"
  printf 'gamemode creative Carga%s\ntp Carga%s %s.5 200 %s.5\nadjustclaimblocks Carga%s 1000000\n' "$i" "$i" "$x" "$z" "$i" >&3
  pedra[i]="fill $((x - 4)) 190 $((z - LADO / 2)) $((x + 4)) 190 $((z - LADO / 2)) minecraft:stone"
  pedras "$i"
done
for i in $(seq "$BOTS" $((BOTS + 5))); do sleep 1.5; pedras "$i"; done

if [ "$MEXE" = 1 ]; then
  bot Mexe "$entrada$(for _ in $(seq $(( (ESPERA + SEGUNDOS) / 4 + 20 ))); do printf '; cmd claim criar 11; wait 2; cmd claim apagar; wait 1; cmd claim apagar confirmar; wait 1'; done); quit"
  printf 'gamemode creative Mexe\ntp Mexe 0.5 200 0.5\n' >&3
fi

# Todos com terreno e com a linha pedida, depois o mundo carrega
for _ in $(seq 120); do [ "$(cat "$W"/Carga*.log | grep -c 'Terreno criado')" -ge "$BOTS" ] && break; sleep 1; done
[ "$TODOS" = 1 ] && confere "os $BOTS bots fizeram o cadastro" [ "$(grep -l 'Cadastro feito' "$W"/Carga*.log | wc -l)" -ge "$BOTS" ]
confere "os $BOTS bots criaram o terreno" [ "$(cat "$W"/Carga*.log | grep -c 'Terreno criado')" -ge "$BOTS" ]
sleep "$ESPERA"
ini=$(wc -l < server.log)
sleep "$SEGUNDOS"
tail -n +$((ini + 1)) server.log > medida.log

res=$(grep -o 'linhas em 10 s: .*' medida.log | awk -v s="$SEGUNDOS" '
  { for (i = 1; i <= NF; i++) { split($i, kv, "="); v[kv[1]] = kv[2] }
    n++; media += v["media_us"]; if (v["pior_us"] > pior) pior = v["pior_us"]
    col += v["colunas"]; env += v["enviados"]; apag += v["memoria_apagada"]; linha = v["com_linha"]
    if ("desenhados" in v) { novo = 1; des += v["desenhados"]; atr += v["atrasados"] } }
  END { if (n == 0) { print "sem_medida=1"; exit }
        printf "com_linha=%d media_ms=%.2f pior_ms=%.2f colunas_por_s=%d enviados_por_s=%d memoria_apagada=%d", linha, media / n / 1000, pior / 1000, col / s, env / s, apag
        # cada linha do plugin junta 20 desenhos; a versao antiga nao tem esses dois contadores
        if (novo) printf " desenhados_por_vez=%.1f atrasados_por_vez=%.1f", des / n / 20, atr / n / 20 }')
# O ritmo do servidor: entre duas linhas do plugin passam 200 ticks
tps=$(awk -v n="$(grep -c 'linhas em 10 s' medida.log)" '
  /linhas em 10 s/ { gsub(/\033\[[0-9;]*m/, ""); split($1, h, ":"); if (h[1] ~ /^[0-9]+$/) t[++k] = h[1] * 3600 + h[2] * 60 + h[3] }
  END { de = k - n; if (de < 1) de = 1
        for (i = de + 1; i <= k; i++) { d = t[i] - t[i - 1]; if (d < 0) d += 86400; soma += d }
        if (soma > 0) printf "%.1f", 200 * (k - de) / soma; else printf "?" }' server.log)
prazo=$(grep -c 'prazo de evento estourado' medida.log)
prazo_antes=$(head -n "$ini" server.log | grep -c 'prazo de evento estourado')
pior=$(echo "$res" | sed -n 's/.*pior_ms=\([0-9.]*\).*/\1/p')

confere "o plugin mediu o desenho" nao grep -q sem_medida <<< "$res"
# Com MEXE=1, o bot que cria terreno tambem ve a linha do dele por 20 s
linhas=$(echo "$res" | sed -n 's/.*com_linha=\([0-9]*\).*/\1/p')
confere "todos os bots estao com a linha" [ "${linhas:-0}" -ge "$BOTS" ]
confere "o pior desenho ficou abaixo de $LIMITE_MS ms" awk -v p="${pior:-999}" -v l="$LIMITE_MS" 'BEGIN{exit !(p < l)}'
confere "o servidor ainda escrevia os avisos de prazo" nao grep -q 'prazo de evento: mais avisos' server.log
confere "nenhum prazo de evento estourado" [ "$prazo" -eq 0 ]
echo "RESULTADO bots=$BOTS lado=$LADO segundos=$SEGUNDOS $res tps=$tps prazo_estourado=$prazo prazo_na_entrada=$prazo_antes"
fim
