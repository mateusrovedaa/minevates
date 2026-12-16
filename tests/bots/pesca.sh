#!/bin/bash
# Pesca (#91): a boia boia na superficie da agua em vez de afundar, o peixe morde e, puxando na
# hora, vem o item. O bot lanca, espera a mordida (a boia avisa "mordendo") e puxa, duas vezes.
source "$(dirname "$0")/lib.sh"
servidor
c "gamerule spawn_mobs false"; c "time set day"; c "weather clear"
bot Pescador "wait 8; fish 2 50 0 -10; wait 3; quit"
c "tp Pescador 1000.5 121 1001.5 0 0"; c "give Pescador minecraft:fishing_rod"
sleep 3   # o fill so vale com o chunk carregado, depois que o bot chega
c "fill 995 116 995 1010 116 1015 minecraft:stone"
c "fill 995 117 1002 1010 119 1015 minecraft:water"
c "fill 995 117 995 1010 120 1001 minecraft:stone"
c "fill 995 121 995 1010 126 1015 minecraft:air"
c "tp Pescador 1000.5 121 1001.5 0 0"
sleep 10
y=$(q "execute as @e[type=minecraft:fishing_bobber] run data get entity @s Pos[1]" | grep -oE "[0-9]+(\.[0-9]+)?d" | head -1 | tr -d d)
echo "  (altura da boia: ${y:-nenhuma})"
boia() { [ -n "$y" ] && awk -v y="$y" 'BEGIN{exit !(y > 119.3 && y < 120.6)}'; }
for _ in $(seq 120); do grep -qE "^(FISHED|NOBITE)" "$W/Pescador.log" && [ "$(grep -cE "^(FISHED|NOBITE)" "$W/Pescador.log")" -ge 2 ] && break; grep -q "^NOBITE" "$W/Pescador.log" && break; sleep 1; done
sleep 3
itens=$(q "data get entity Pescador Inventory" | grep -o 'id: "minecraft:[a-z_]*"' | grep -vc fishing_rod)
confere "a boia fica na superficie da agua" boia
confere "o peixe morde duas vezes" test "$(grep -c "^FISHED" "$W/Pescador.log")" -eq 2
confere "puxar na hora traz itens" test "${itens:-0}" -ge 1
confere "nenhum panic no servidor" nao grep -qi "panic" server.log
fim
