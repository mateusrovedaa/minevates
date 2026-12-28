#!/bin/bash
# Confirmacoes (claims): o botao do /claim apagar so apaga o terreno que a pergunta mostrou, o botao
# do /claim max so cria a previa da propria mensagem, e um tamanho acima do maximo nao cria nada.
source "$(dirname "$0")/lib.sh"
servidor claims

# Com 2 milhoes de blocos, o maior terreno e sempre o limite de 1.024 de lado: a previa feita em
# (5000, 0) vai de 4488, -512, e o botao dela manda /claim confirmar 1024,4488,-512,overworld.
bot Alice "wait 8; cmd tp Alice 0.5 120 0.5; wait 2; cmd claim criar 11; wait 2; cmd tp Alice 40.5 120 0.5; wait 2; cmd claim criar 12; wait 2
; cmd tp Alice 0.5 120 0.5; wait 2; cmd claim apagar; wait 1; cmd tp Alice 40.5 120 0.5; wait 2; chat passo-1; wait 1; cmd claim apagar confirmar 1; wait 2; chat passo-2; wait 1
; cmd claim apagar; wait 1; cmd claim cancelar; wait 1; cmd claim apagar confirmar 2; wait 2; chat passo-3; wait 1
; cmd tp Alice 0.5 120 0.5; wait 2; cmd claim apagar; wait 1; cmd claim apagar confirmar 1; wait 2; chat passo-4; wait 1; cmd claimslist; wait 2; chat passo-5; wait 1
; cmd tp Alice 5000.5 120 0.5; wait 3; cmd claim max; wait 3; cmd tp Alice 5000.5 120 3000.5; wait 3; cmd claim max; wait 2; chat passo-6; wait 1
; cmd claim confirmar 1024,4488,-512,overworld; wait 2; chat passo-7; wait 1; cmd claim confirmar 1024,4488,2488,overworld; wait 2; cmd claim info; wait 2; chat passo-8; wait 1
; cmd tp Alice 5000.5 120 6000.5; wait 3; cmd claim criar 1025; wait 2; chat passo-9; wait 1; cmd claim criar 20; wait 2; chat passo-10; wait 1; quit"
c "op Alice"; c "gamemode creative Alice"; c "adjustclaimblocks Alice 2000000"
for _ in $(seq 120); do grep -q "passo-10" "$W/Alice.log" && break; sleep 1; done

trecho() { sed -n "/passo-$1\$/,/passo-$2\$/p" "$W/Alice.log"; }
diz() { trecho "$1" "$2" | grep -q -- "$3"; }       # diz <de> <ate> <texto>
confere "o roteiro foi ate o fim" grep -q "passo-10" "$W/Alice.log"
botao() { grep -v "^SENT" "$W/Alice.log" | grep -qE -- "$1"; }   # o comando que a mensagem traz no botao
confere "apagar: o botao leva o terreno da pergunta" botao "/claim apagar confirmar 1\b"
confere "apagar: em outro terreno, o botao nao apaga nada" nao diz 1 2 "Terreno removido"
confere "apagar: e explica o motivo" diz 1 2 "Nada foi apagado"
confere "apagar: depois de cancelar, o botao nao apaga" nao diz 2 3 "Terreno removido"
confere "apagar: no terreno mostrado, o botao apaga" diz 3 4 "Terreno removido"
confere "apagar: sobrou so o outro terreno" bash -c '[ "$(grep -c "12 *x *12" <<<"$1")" -ge 1 ] && ! grep -q "11 *x *11" <<<"$1"' _ "$(trecho 4 5)"
confere "previa: cada botao leva a sua previa" eval 'botao "/claim confirmar 1024,4488,-512,overworld" && botao "/claim confirmar 1024,4488,2488,overworld"'
confere "previa: o botao da antiga nao cria nada" nao diz 6 7 "Terreno criado"
confere "previa: e avisa que ela e antiga" diz 6 7 "previa antiga"
confere "previa: o botao da nova cria" diz 7 8 "Terreno criado"
confere "previa: no lugar certo" diz 7 8 "4488, 2488"
confere "tamanho: 1025 nao cria nem cobra" nao diz 8 9 "Terreno criado"
confere "tamanho: e diz qual e o maximo" diz 8 9 "1.024"
confere "tamanho: dentro do limite continua criando" diz 9 10 "20 x 20"

# O Caio marca 11 x 12 com a pa, pergunta, aumenta para 14 x 15 e so entao confirma
bot Caio "wait 12; cmd claim pa; wait 2; place 202 119 202; wait 1; cmd tp Caio 192.5 120 191.5; wait 2; place 192 119 191; wait 2; cmd claim apagar; wait 1
; place 192 119 191; wait 1; cmd tp Caio 189.5 120 188.5; wait 2; place 189 119 188; wait 2; chat passo-1; wait 1; cmd claim apagar confirmar; wait 2; chat passo-2; wait 1
; cmd claim apagar; wait 1; cmd claim apagar confirmar; wait 2; chat passo-3; wait 1; quit"
c "op Caio"; c "gamemode survival Caio"; c "tp Caio 200.5 120 200.5"
c "fill 184 119 184 208 119 208 minecraft:stone"; c "fill 184 120 184 208 125 208 minecraft:air"
for _ in $(seq 120); do grep -q "SENT passo-3" "$W/Caio.log" && break; sleep 0.5; done
caio() { sed -n "/SENT passo-$1\$/,/SENT passo-$2\$/p" "$W/Caio.log" | grep -q -- "$3"; }
confere "apagar: o Caio aumentou o terreno depois da pergunta" eval 'grep -q "14 *x *15" "$W/Caio.log"'
confere "apagar: o terreno maior nao e apagado pela pergunta antiga" nao caio 1 2 "Terreno removido"
confere "apagar: e explica que o tamanho mudou" caio 1 2 "mudou de tamanho"
confere "apagar: perguntando de novo, apaga" caio 2 3 "Terreno removido"
fim
