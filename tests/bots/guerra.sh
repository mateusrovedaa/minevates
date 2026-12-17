#!/bin/bash
# Guerra de clans de ponta a ponta (clans + regions + graves + basics): dois clans se inscrevem
# pagando do caixa, `/guerra comecar` leva cada um ao seu nicho, o PvP da arena so liga quando as
# grades abrem, quem morre na arena nao deixa tumulo, o vencedor recebe o caixa, a maca de cada
# lutador e a estrela de campeao no chat.
source "$(dirname "$0")/lib.sh"
DADOS=$(mktemp -d)
mkdir -p "$DADOS/clans" "$DADOS/regions" "$DADOS/graves"
# arena de teste: caixa de -10..10, nichos a 2 blocos um do outro; abrir/fechar = PvP da regiao
cat > "$DADOS/clans/config.toml" <<'T'
language = "en"
guerra-taxa = 50.0
guerra-premio-itens = ["minecraft:enchanted_golden_apple 1"]
[arena]
automatica = true
mundo = "minecraft:overworld"
min = [-10, 110, -10]
max = [10, 135, 10]
nichos = [[-0.5, 120.0, 0.5], [1.5, 120.0, 0.5]]
abrir = ["rg flag arena pvp allow"]
fechar = ["rg flag arena pvp deny"]
limite-min = 5
saque-seg = 15
T
cat > "$DADOS/regions/regions.json" <<'T'
{"regions":[{"id":"arena","world":"minecraft:overworld","min":[-10,110,-10],"max":[10,135,10],"priority":20,
"flags":{"build":"deny","entry":"allow","pvp":"deny"},"members":{},"owners":{}}]}
T
cat > "$DADOS/graves/config.toml" <<'T'
language = "en"
[[sem-tumulo]]
nome = "arena"
mundo = "minecraft:overworld"
x1 = -10
z1 = -10
x2 = 10
z2 = 10
T
# Os clans ja existem, com os membros desde 0: quem entra no clan depois das 20h nao luta
# (Member::pode_lutar), e o teste nao pode depender da hora em que roda (#108). Chaves = UUID
# offline dos bots ("OfflinePlayer:<nome>").
membro() { printf '{"tag":"%s","name":"%s","members":[{"key":"%s","name":"%s","rank":"leader","desde":0}],"home":null,"friendly_fire":false,"made":0}' "$@"; }
printf '{"clans":[%s,%s]}' "$(membro AAA AAA 657b7dbaffc331858aaa5c4ae1e5b85f Alfa)" "$(membro BBB BBB 1110dc55a244318c9843101d405cbf34 Beta)" > "$DADOS/clans/clans.json"
servidor basics regions graves clans
ATAQUES=$(for i in $(seq 1 80); do printf 'attack type=159; wait 0.5; '; done)
bot Alfa "wait 9; cmd clan caixa depositar 60; wait 1; cmd guerra inscrever; wait 1; cmd guerra; wait 13; $ATAQUES wait 3; cmd g oi; wait 5; quit"
bot Beta "wait 9; cmd clan caixa depositar 60; wait 1; cmd guerra inscrever; wait 95; respawn; wait 5; quit"
for b in Alfa Beta; do c "gamemode survival $b"; done
c "tp Alfa 0.5 120 -5.5"; c "tp Beta 0.5 120 5.5"
c "fill -10 119 -10 10 119 10 minecraft:stone"; c "fill -10 120 -10 10 126 10 minecraft:air"
c "give Alfa minecraft:netherite_sword"; c "give Beta minecraft:dirt 5"
sleep 14
confere "dois clans inscritos" tem "guerra" "BBB"
confere "/guerra mostra o caixa e como depositar" grep -q "Caixa do \\[AAA\\]: .*depositar" "$W/Alfa.log"
# Beta tenta lutar em criativo, voando e com /god: a chamada tira tudo isso
c "gamemode creative Beta"; c "god Beta"; c "fly Beta"
c "guerra comecar"; sleep 3
confere "lutador volta ao sobrevivencia" tem "execute if entity @a[name=Beta,gamemode=survival]" "Test passed"
# grades fechadas (PvP da regiao negado): Alfa bate e Beta continua vivo
sleep 14
confere "antes de abrir, ninguem morre" nao grep -q "Beta.*\(died\|slain\|was\)" server.log
sleep 22
confere "depois de abrir, Alfa derruba Beta" grep -q "venceu a guerra" "$W/Alfa.log"
# a terra do Beta caiu no chao (ou o Alfa, colado nele, ja pegou)
caiu() { tem "execute if entity @e[type=minecraft:item,x=-10,y=110,z=-10,dx=20,dy=25,dz=20]" "Test passed" || tem "clear Alfa minecraft:dirt 0" "Found 5 "; }
confere "sem tumulo na arena: a terra caiu no chao" caiu
confere "Alfa ganhou a maca" tem "clear Alfa minecraft:enchanted_golden_apple 0" "Found 1 "
sleep 20
confere "estrela de campeao no chat" grep -q "AAA★" "$W/Beta.log"
confere "depois do saque, PvP da arena desligado de novo" tem "rg info arena" "pvp.*deny"
rm -rf "$DADOS"
fim
