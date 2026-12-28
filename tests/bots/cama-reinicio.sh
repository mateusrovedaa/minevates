#!/bin/bash
# Patches 0047 e 0048: aldeão que dorme quando o servidor desliga volta dormindo, acorda de
# manhã e libera a cama (antes a cama ficava ocupada para sempre e a farm de ferro parava).
# O tempo de jogo (Time no level.dat) continua depois de reiniciar, em vez de voltar a 0.
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 200; quit"; sleep 4
c "gamemode spectator Olho"; c "tp Olho 0 125 0"
c "fill -10 119 -10 10 130 10 minecraft:air"; c "fill -10 119 -10 10 119 10 minecraft:stone"
c "gamerule do_daylight_cycle false"; c "time set 13000"
c "setblock 0 120 0 minecraft:red_bed[facing=north,part=foot]"; c "setblock 0 120 -1 minecraft:red_bed[facing=north,part=head]"
c "fill -1 120 -2 1 122 1 minecraft:glass hollow"; c "setblock 0 120 0 minecraft:red_bed[facing=north,part=foot]"; c "setblock 0 120 -1 minecraft:red_bed[facing=north,part=head]"
c "summon minecraft:villager 0.5 120.5625 -0.5"
sleep 40
confere "aldeao dorme e ocupa a cama" bloco "0 120 -1" "minecraft:red_bed[occupied=true]"
T1=$(q "time query gametime" | grep -oE "game time is [0-9]+" | grep -oE "[0-9]+" | tail -1)

# desliga e liga na mesma pasta
echo stop >&3; for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
"$PUMPKIN_BIN" < console.in > server2.log 2>&1 &
SP=$!
for _ in $(seq 120); do grep -q "Server is now running" server2.log && break; sleep 1; done
mv server.log server1.log && ln -s server2.log server.log
bot Olho2 "wait 90; quit"; sleep 4
c "gamemode spectator Olho2"; c "tp Olho2 0 125 0"; sleep 8
T2=$(q "time query gametime" | grep -oE "game time is [0-9]+" | grep -oE "[0-9]+" | tail -1)
confere "tempo de jogo continua depois de reiniciar ($T1 -> $T2)" test "${T2:-0}" -ge "${T1:-1}"
confere "aldeao volta dormindo" tem "execute positioned 0 120 0 run data get entity @e[type=minecraft:villager,limit=1,sort=nearest] sleeping_pos" "has the following"
c "time set 1000"; sleep 15
confere "de manha ele acorda e a cama fica livre" bloco "0 120 -1" "minecraft:red_bed[occupied=false]"
fim
