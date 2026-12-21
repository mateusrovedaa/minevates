#!/bin/bash
# Natal (eventos): a temporada monta a decoracao (pinheiro, presentes, neve, boneco de neve),
# cada presente da um item uma vez por jogador, a caixa nao abre nem quebra, e desmontar tira tudo.
source "$(dirname "$0")/lib.sh"
DADOS=$(mktemp -d)
mkdir -p "$DADOS/eventos"
cat > "$DADOS/eventos/config.toml" <<'EOF'
relampago-ligado = false

[natal]
ligado = true
inicio = "01-01"
fim = "12-31"
fogos = [0, 100, 0]
arvores = [[6, 101, 6]]
presentes = [[0, 101, 3], [2, 101, 3]]
neve = [[-6, 101, -6, 2]]
golems = [[-6, 101, -3]]
EOF
servidor eventos
bot Ana "wait 16; place 0 101 3 1; wait 2; place 0 101 3 1; wait 2; place 2 101 3 1; wait 2; dig 0 101 3 2; wait 40; quit"
sleep 3
c "fill -12 100 -12 12 100 12 minecraft:stone"
c "tp Ana 1 101 1"
c "gamemode survival Ana"
sleep 10
confere "tronco do pinheiro" bloco "6 101 6" minecraft:spruce_log
confere "estrela no topo" bloco "6 109 6" minecraft:glowstone
confere "presente no lugar" bloco "0 101 3" minecraft:red_shulker_box
confere "neve no chao" bloco "-6 101 -6" minecraft:snow
confere "boneco de neve" tem "execute if entity @e[type=minecraft:snow_golem]" "Count: 1"
sleep 14
confere "primeiro presente deu item" grep -q "Presente!.*(1/2)" "$W/Ana.log"
confere "o mesmo presente nao da de novo" grep -q "ja abriu este presente" "$W/Ana.log"
confere "segundo presente" grep -q "Presente!.*(2/2)" "$W/Ana.log"
confere "aviso de quem achou todos" grep -q "achou todos os 2 presentes" "$W/Ana.log"
confere "a caixa nao abriu" nao grep -q "WINDOW" "$W/Ana.log"
confere "a caixa nao quebrou" bloco "0 101 3" minecraft:red_shulker_box
q "evento natal desmontar" >/dev/null
sleep 2
confere "pinheiro retirado" bloco "6 101 6" minecraft:air
confere "presente retirado" bloco "0 101 3" minecraft:air
confere "neve retirada" bloco "-6 101 -6" minecraft:air
confere "boneco retirado" nao tem "execute if entity @e[type=minecraft:snow_golem]" "Test passed"
q "evento natal fogos" >/dev/null
sleep 3
c "kick Ana"
sleep 2
confere "sem ninguem perto nao desmonta" tem "evento natal desmontar" "Precisa de alguem"
confere "fogos estouraram" grep -q "Summoned new Firework Rocket" server.log
confere "fogos sem erro" nao grep -qiE "panicked|error" server.log
rm -rf "${DADOS:?}"
fim
