#!/bin/bash
# Aldeao repoe as trocas (patch 0048, PR #84). Primeiro: depois de a chunk dele descarregar e voltar,
# o aldeao esquecia a bancada (job_site) e nunca mais repunha. Segundo: depois de reiniciar, o tempo de
# jogo voltava a 0 e o aldeao que ja tinha reposto no dia ficava travado.
# Longe do spawn (x 1000), para a chunk poder descarregar.
source "$(dirname "$0")/lib.sh"
servidor
X=1000; Z=1000
AL="@e[type=minecraft:villager,x=$X,y=120,z=$Z,distance=..6,limit=1]"
# usos: quantas vezes a primeira troca foi usada (vazio se o aldeao nao esta carregado)
usos() { q "data get entity $AL Offers.Recipes[0].uses" | grep -o 'data: [0-9]*' | grep -o '[0-9]*' | tail -1; }
lembra() { q "data get entity $AL Brain.memories" | grep -q 'job_site'; }
conta() { q "execute if entity $1" | grep -o 'Count: [0-9]*' | grep -o '[0-9]*' || echo 0; }
# espera <segundos> <comando...>: ate o comando dar certo
espera() { local n=$1; shift; for _ in $(seq $((n / 5))); do "$@" && return; sleep 5; done; "$@"; }
repos() { [ "$(usos)" = 0 ]; }
gasta() { c "data modify entity $AL Offers.Recipes[0].uses set value 12"; }
montar() {
  c "fill $((X-3)) 119 $((Z-3)) $((X+3)) 119 $((Z+3)) minecraft:stone"
  c "fill $((X-3)) 120 $((Z-3)) $((X+3)) 123 $((Z+3)) minecraft:air"
  # cela de vidro de 1x1 com a bancada encostada: o aldeao fica a um bloco da bancada
  c "fill $((X-1)) 120 $((Z-1)) $((X+1)) 121 $((Z+1)) minecraft:glass"
  c "fill $((X-1)) 122 $((Z-1)) $((X+1)) 122 $((Z+1)) minecraft:glass"
  c "fill $X 120 $Z $X 121 $Z minecraft:air"
  c "setblock $((X+1)) 120 $Z minecraft:smithing_table"
}

bot Olho "wait 2000; quit"
sleep 8; c "gamemode creative Olho"; c "tp Olho $X.5 126 $((Z+4)).5"; sleep 8
montar
c "time set 13000"
c "summon minecraft:villager $X.5 120 $Z.5 {VillagerData:{profession:\"minecraft:toolsmith\",level:1,type:\"minecraft:plains\"},Xp:5,Offers:{Recipes:[{buy:{id:\"minecraft:coal\",count:15},sell:{id:\"minecraft:emerald\",count:1},uses:12,maxUses:12}]}}"
confere "o aldeao pega a bancada" espera 90 lembra
confere "as trocas comecam gastas" test "$(usos)" = 12

# 1. chunk descarrega de noite e volta
c "tp Olho 4000 150 4000"; sleep 25
LONGE=$(conta "@e[type=minecraft:villager,x=$X,y=120,z=$Z,distance=..20]")
echo "  ($LONGE aldeoes carregados com o bot longe)"
confere "a chunk do aldeao descarregou" test "$LONGE" -eq 0
c "tp Olho $X.5 126 $((Z+4)).5"; sleep 10
confere "depois de recarregar a chunk o aldeao lembra da bancada" espera 20 lembra
c "time add 13000"   # amanhece (2000, hora de trabalhar)
confere "e de manha repoe as trocas" espera 180 repos

# 2. reinicio: ja repos hoje, entao a segunda reposicao so vem 2400 ticks (2 min) depois
# da primeira. Gasta as trocas e reinicia antes disso: o binario antigo volta o tempo de jogo a 0
# e fica esperando o relogio alcancar o LastRestock salvo; o novo continua o tempo de onde parou.
gasta; sleep 5
confere "trocas gastas de novo antes de reiniciar" test "$(usos)" = 12
c "save-all"; sleep 3; echo stop >&3
for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
mv server.log server1.log   # q le o server.log: o do segundo servidor vai nele
"$PUMPKIN_BIN" < console.in > server.log 2>&1 & SP=$!
for _ in $(seq 120); do grep -q "Server is now running" server.log && break; sleep 1; done
bot Olho "wait 600; quit"
sleep 8; c "gamemode creative Olho"; c "tp Olho $X.5 126 $((Z+4)).5"; sleep 10
c "time set 26000"   # hora de trabalhar
confere "depois de reiniciar o aldeao lembra da bancada" espera 20 lembra
confere "depois de reiniciar repoe as trocas" espera 180 repos
fim
