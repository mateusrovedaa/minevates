#!/bin/bash
# Corda no bote (patch 0091, issue #156): clicar com a corda prende o bote ou a jangada, e quem
# segura puxa o bote com o aldeao dentro, em terra e na agua. Passou da distancia maxima, a corda
# solta e cai; quebrar o bote devolve a corda; os outros jogadores veem a corda (LINK), e ela
# continua presa na cerca depois de reiniciar. Sem o patch, o clique so faz o jogador entrar.
# De mao vazia o clique continua embarcando, tambem no bote que flutua com corda; e o bote com corda
# passa pelo portal do Nether com quem esta dentro, e a corda cai na troca de mundo.
#
# Cada parte usa um tipo de bote numa pista propria, para rodarem juntas:
#   z 0: bote com aldeao, em terra (90)      z 20: jangada na agua (9)
#   z 40: bote com bau que e quebrado (91)   z 60: bote preso na cerca (34)
#   z 80: bote com porco no portal (128)     z 100: bote sem corda, para embarcar (12)
source "$(dirname "$0")/lib.sh"
servidor
# espera <s> <comando...>: tenta ate dar certo
espera() { local n=$1; shift; for _ in $(seq "$n"); do "$@" > /dev/null 2>&1 && return; sleep 1; done; return 1; }
um() { echo "@e[type=minecraft:$1,limit=1]"; }
x() { q "data get entity $(um "$1") Pos" | grep -o '\[[^]]*\]' | tail -1 | tr -d '[]d ' | cut -d, -f1; }
passou() { awk -v a="$(x "$1")" -v d="$2" 'BEGIN { exit !(a != "" && a > d) }'; }
# id <tipo>: numero da entidade desse tipo no log do bot que olha
id() { grep -o "^ENTITY [0-9]* type=$1 " "$W/Olho.log" | tail -1 | cut -d' ' -f2; }
# dentro <bote> <tipo> [bot]: alguem desse tipo esta na lista de passageiros do bote, no log do bot
# que olha, depois da ultima troca de mundo dele. Sem os dois numeros nao ha o que conferir, e a
# resposta e nao.
dentro() {
  local log=$W/dentro.log b p
  awk '/^RESPAWN/ { n = 0 } { l[n++] = $0 } END { for (i = 0; i < n; i++) print l[i] }' "$W/${3:-Olho}.log" > "$log"
  b=$(grep -o "^ENTITY [0-9]* type=$1 " "$log" | tail -1 | cut -d' ' -f2)
  [ -n "$b" ] || return 1
  for p in $(grep "^PASSENGERS $b " "$log" | tail -1 | cut -d' ' -f3 | tr -d '[]' | tr ',' ' '); do
    grep -q "^ENTITY $p type=$2 " "$log" && return
  done
  return 1
}
# juntos: o aldeao esta no bote e na mesma posicao que ele (um comando so: o bote pode estar andando)
juntos() { dentro 90 143 && tem "execute at $(um oak_boat) run data get entity @e[type=minecraft:villager,distance=..1.5,limit=1] Pos" "has the following"; }
ve_corda() { grep -qE "^LINK $(id "$1") [0-9]+$" "$W/Olho.log"; }
ve_soltar() { grep -qE "^LINK $(id "$1") -1$" "$W/Olho.log"; }
presa() { tem "data get entity $(um "$1") leash" "has the following"; }
no_chao() { tem "execute at $(um "$1") run data get entity @e[type=minecraft:item,distance=..3,limit=1] Item" "minecraft:lead"; }
cordas() { tem "clear $1 minecraft:lead 0" "Found $2 "; }
# manda varios comandos de uma vez, um por linha
varios() { cat >&3; sleep 1; }
MCBOT_META=1 bot Olho "wait 200; quit"
varios <<'FIM'
gamerule spawn_mobs false
time set 1000
gamemode spectator Olho
tp Olho 10 128 30
FIM
sleep 4
for z in 0 20 40 60 80 100; do
  echo "fill -6 119 $((z - 3)) 40 119 $((z + 3)) minecraft:stone"; echo "fill -6 120 $((z - 3)) 40 125 $((z + 3)) minecraft:air"
done | varios
varios <<'FIM'
fill -6 118 20 40 118 24 minecraft:stone
fill -5 119 21 39 119 23 minecraft:water
fill -6 119 24 40 119 24 minecraft:stone
setblock 4 120 60 minecraft:oak_fence
kill @e[type=!minecraft:player]
summon minecraft:oak_boat 0.5 120 0.5
summon minecraft:villager 0.5 120 0.5 {NoAI:1b}
summon minecraft:bamboo_raft 0.5 119.6 22.0
summon minecraft:oak_chest_boat 0.5 120 40.5
summon minecraft:dark_oak_boat 0.5 120 60.5
setblock 1 120 83 minecraft:oak_fence
summon minecraft:spruce_boat 1.0 120 80.5 {leash:[I;1,120,83]}
summon minecraft:pig 1.0 120 80.5 {NoAI:1b}
summon minecraft:birch_boat 0.5 120 100.5
FIM
# o cenario esta pronto: entram os bots, e cada um so clica 12 s depois, ja com a corda na mao
ANDA=$(for _ in $(seq 60); do printf 'move 0.25 0 0; wait 0.1; '; done)
bot Terra "wait 12; interact type=90; wait 9; ${ANDA} wait 60; quit"
bot Agua "wait 12; interact type=9; wait 9; ${ANDA} wait 60; quit"
bot Quebra "wait 12; interact type=91; wait 9; slot 1; wait 1; attack type=91; wait 60; quit"
bot Passageiro "wait 12; interact type=12; wait 150; quit"
bot Remador "wait 12; $(for _ in $(seq 60); do printf 'interact type=9; wait 2; '; done)quit"   # de longe, o clique nao vale
MCBOT_META=1 bot Nether "wait 150; quit"
bot Cerca "wait 12; interact type=34; wait 9; place 4 120 60; wait 60; quit"
varios <<'FIM'
tp Terra 3.5 120 0.5
tp Agua 2.5 120 20.0
tp Quebra 3.5 120 40.5
tp Cerca 2.5 120 61.5
tp Passageiro 2.5 120 100.5
give Terra minecraft:lead 1
give Agua minecraft:lead 1
give Quebra minecraft:lead 1
give Quebra minecraft:netherite_axe 1
give Cerca minecraft:lead 2
FIM
confere "os bots estao com a corda na mao" cordas Terra 1

confere "clicar com a corda prende o bote" espera 12 presa oak_boat
confere "outro jogador ve a corda no bote" espera 3 ve_corda 90
confere "a corda sai da mao" nao cordas Terra 1
confere "o aldeao esta no bote" dentro 90 143
confere "a jangada tambem prende" espera 5 presa bamboo_raft
confere "o bote com bau tambem prende, e outro jogador ve" espera 3 ve_corda 91

confere "quem segura puxa o bote em terra" espera 25 passou oak_boat 8
confere "o aldeao vai junto" juntos
confere "quem segura puxa a jangada na agua" espera 5 passou bamboo_raft 8
confere "a corda aguenta o passeio" presa oak_boat

confere "de mao vazia, o clique embarca no bote" espera 5 dentro 12 159
c "tp Remador $(um bamboo_raft)"
confere "e tambem no que flutua com corda" espera 8 dentro 9 159

c "tp Terra 39.5 120 0.5"; sleep 2
confere "passou da distancia maxima, a corda solta" nao presa oak_boat
confere "e o outro jogador ve a corda soltar" ve_soltar 90
confere "e a corda cai no chao, junto do bote" no_chao oak_boat
confere "sem voltar para a mao de quem puxava" nao cordas Terra 1
c "tp Terra $(um oak_boat)"
confere "quem chega perto pega a corda" espera 5 cordas Terra 1

confere "o bote com bau quebrou" espera 5 nao tem "data get entity $(um oak_chest_boat) Pos" "has the following"
c "tp Quebra 0.5 120 40.5"
confere "quebrar o bote devolve a corda" espera 5 cordas Quebra 1

# o portal se acende em volta do bote preso na cerca
no_nether() { tem "execute in minecraft:the_nether positioned 0 100 10 run data get entity @e[type=minecraft:$1,distance=..200,limit=1] Pos" "has the following"; }
c "gamemode spectator Nether"; c "execute in minecraft:the_nether run tp Nether 0 100 10"
confere "o porco esta no bote do portal" dentro 128 101
varios <<'FIM'
fill -1 119 80 2 123 80 minecraft:obsidian
fill 0 120 80 1 122 80 minecraft:nether_portal[axis=x]
FIM
confere "o bote com corda passa pelo portal" espera 15 no_nether spruce_boat
confere "e o porco vai dentro dele" espera 5 dentro 128 101 Nether
confere "e a corda cai na troca de mundo" nao presa spruce_boat
# a corda cai onde o bote estava, dentro do portal, e pode atravessar atras dele
corda_do_portal() {
  tem "execute positioned 1 120 81 run data get entity @e[type=minecraft:item,distance=..6,limit=1] Item" "minecraft:lead" ||
    tem "execute in minecraft:the_nether positioned 0 100 10 run data get entity @e[type=minecraft:item,distance=..200,limit=1] Item" "minecraft:lead"
}
confere "e nao se perde: vira item no chao" espera 5 corda_do_portal

na_cerca() { q "data get entity $(um dark_oak_boat) leash" | grep -q "\[I; *4, *120, *60\]"; }
confere "a corda passa do jogador para a cerca" espera 5 na_cerca

# desliga e liga na mesma pasta
echo stop >&3; for _ in $(seq 40); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
kill -0 "$SP" 2>/dev/null && { echo "o servidor nao desligou (veja $W/server.log)"; exit 1; }
mv Olho.log Olho1.log
"$PUMPKIN_BIN" < console.in > server2.log 2>&1 &
SP=$!
for _ in $(seq 120); do grep -q "Server is now running" server2.log && break; sleep 1; done
grep -q "Server is now running" server2.log || { echo "o servidor nao religou (veja $W/server2.log)"; exit 1; }
mv server.log server1.log && ln -s server2.log server.log
MCBOT_META=1 bot Olho "wait 60; quit"; sleep 3
c "gamemode spectator Olho"; c "tp Olho 10 128 30"
confere "a corda continua na cerca depois de reiniciar" espera 8 na_cerca
confere "quem entra depois ve a corda" espera 4 ve_corda 34
fim
