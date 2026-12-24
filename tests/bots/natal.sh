#!/bin/bash
# Natal (eventos): a temporada monta a decoracao (pinheiro, presentes, neve, boneco de neve,
# pisca-pisca, Papai Noel), cada presente da um item uma vez por jogador, a caixa nao abre nem
# quebra, o Papai Noel da um presente por dia sem abrir a troca, sete ondas, o bau perdido vira
# presente, e desmontar tira tudo.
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
pisca = [[-4, 101, -8, 4, 101, -8]]
noel = [3, 101, 0]
noel-olha = 90.0
EOF
servidor eventos
bot Ana "wait 16; place 0 101 3 1; wait 2; place 0 101 3 1; wait 2; place 2 101 3 1; wait 2; dig 0 101 3 2; wait 2; interact type=145; wait 2; interact type=145; wait 75; quit"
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
confere "Papai Noel" tem "execute positioned 3.5 101 0.5 if entity @e[type=minecraft:villager,distance=..1.5]" "Count: 1"
# o bot clica no aldeao mais novo: tira os da vila do mundo gerado
c "execute positioned 3.5 101 0.5 run kill @e[type=minecraft:villager,distance=2..]"
confere "vela do pisca" bloco "-2 101 -8" minecraft:red_candle
sleep 14
confere "primeiro presente deu item" grep -q "Presente!.*(1/2)" "$W/Ana.log"
confere "o mesmo presente nao da de novo" grep -q "ja abriu este presente" "$W/Ana.log"
confere "segundo presente" grep -q "Presente!.*(2/2)" "$W/Ana.log"
confere "aviso de quem achou todos" grep -q "achou todos os 2 presentes" "$W/Ana.log"
confere "a caixa nao abriu" nao grep -q "WINDOW" "$W/Ana.log"
confere "a caixa nao quebrou" bloco "0 101 3" minecraft:red_shulker_box
confere "Papai Noel deu presente" grep -q "Ho ho ho! Feliz Natal, Ana" "$W/Ana.log"
confere "um por dia" grep -q "Hoje voce ja ganhou" "$W/Ana.log"
# o pisca troca a vela acesa do par a cada 2 s
acesa=""; for i in 1 2 3 4 5; do tem "execute if block -4 101 -8 minecraft:red_candle[lit=true]" "Test passed" && acesa="${acesa}s" || acesa="${acesa}n"; sleep 1; done
confere "pisca-pisca pisca ($acesa)" eval '[[ $acesa == *s* && $acesa == *n* ]]'
confere "vela sem par nao apaga" bloco "4 101 -8" "minecraft:yellow_candle[lit=true]"
# sete ondas: entrar na agua 7 vezes (um buraco de 1 bloco com agua no chao)
c "setblock 8 100 -8 minecraft:water"
q "evento natal ondas" >/dev/null
for i in 1 2 3 4 5 6 7; do c "tp Ana 8.5 100.1 -7.5"; sleep 1.5; c "tp Ana 8.5 101 -5.5"; sleep 1.5; done
confere "sete ondas dao a sorte" grep -q "pulou as 7 ondas" "$W/Ana.log"
confere "bau perdido vira presente" tem "evento iniciar bau-perdido" "Presente perdido"
q "evento parar" >/dev/null
q "evento natal desmontar" >/dev/null
sleep 2
confere "pinheiro retirado" bloco "6 101 6" minecraft:air
confere "presente retirado" bloco "0 101 3" minecraft:air
confere "neve retirada" bloco "-6 101 -6" minecraft:air
confere "boneco retirado" nao tem "execute if entity @e[type=minecraft:snow_golem]" "Test passed"
confere "Papai Noel retirado" nao tem "execute positioned 3.5 101 0.5 if entity @e[type=minecraft:villager,distance=..1.5]" "Test passed"
confere "velas retiradas" bloco "-4 101 -8" minecraft:air
q "evento natal fogos" >/dev/null
sleep 3
c "kick Ana"
sleep 2
confere "sem ninguem perto nao desmonta" tem "evento natal desmontar" "Precisa de alguem"
confere "fogos estouraram" grep -q "Summoned new Firework Rocket" server.log
confere "fogos sem erro" nao grep -qiE "panicked|error" server.log
rm -rf "${DADOS:?}"
fim
