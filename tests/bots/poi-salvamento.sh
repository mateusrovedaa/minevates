#!/bin/bash
# Portais no salvamento automatico (patches 0012 e 0078, issue #95): o salvamento automatico grava a
# lista de portais, e desde o 0078 quem grava e uma thread propria, para o disco lento do host nao
# parar o tick. O portal aceso tem que estar no disco depois de um salvamento automatico e continuar
# conhecido depois de o servidor ser morto (kill -9) e ligado de novo.
AJUSTE="s/^autosave_ticks = .*/autosave_ticks = 100/"
source "$(dirname "$0")/lib.sh"
servidor
bot Acende "wait 12; use 2 120 0 1; wait 1; use 2 120 5 1; wait 20; quit"
sleep 4
c "tp Acende 2.5 120 2.5"; sleep 2
c "fill 0 119 1 5 119 3 minecraft:stone"
c "fill 1 120 0 4 124 0 minecraft:obsidian"
c "fill 2 121 0 3 123 0 minecraft:air"
c "fill 1 120 5 4 124 5 minecraft:obsidian"
c "fill 2 121 5 3 123 5 minecraft:air"
c "give Acende minecraft:flint_and_steel"
sleep 8
confere "o fogo acendeu os dois portais" bloco "2 121 0" minecraft:nether_portal
confere "(o segundo portal)" bloco "2 121 5" minecraft:nether_portal
sleep 7
confere "o arquivo da regiao esta no disco" test -s world/dimensions/minecraft/overworld/poi/r.0.0.mca
confere "nao sobrou arquivo temporario" nao test -e world/dimensions/minecraft/overworld/poi/r.0.0.mca.tmp
# morto sem desligar: so vale o que o salvamento automatico gravou
kill -9 "$SP"; wait "$SP" 2>/dev/null
exec 3>&-; rm -f console.in && mkfifo console.in && exec 3<>console.in
mv server.log server-1.log
"$PUMPKIN_BIN" < console.in > server.log 2>&1 &
SP=$!
for _ in $(seq 120); do grep -q "Server is now running" server.log && break; sleep 1; done
confere "depois do kill -9 o portal continua conhecido" tem "locate poi minecraft:nether_portal" "nearest minecraft:nether_portal is at \[2, ~, 0\]"
# Disco travado: o arquivo da regiao e o temporario viram FIFOs sem leitor, e quem tenta abrir um
# deles para gravar fica parado ate alguem ler. Quebrar um portal muda a regiao (o outro portal a
# mantem com dados); o salvamento automatico seguinte tenta grava-la. Antes do 0078 era o tick que
# gravava (direto no arquivo), e o tempo do jogo parava; agora so a thread de gravacao espera (no
# temporario). No fim, ler os FIFOs prova que a gravacao estava mesmo presa.
P=world/dimensions/minecraft/overworld/poi/r.0.0.mca
bot Fica "wait 40; quit"
sleep 4
c "tp Fica 2.5 120 2.5"; sleep 3
rm -f "$P" "$P.tmp" && mkfifo "$P" "$P.tmp"
c "setblock 2 121 0 minecraft:air"
confere "o portal quebrou" bloco "2 121 0" minecraft:air
sleep 7
gt() { q "time query gametime" | grep "game time is" | grep -o "[0-9][0-9]*" | tail -1; }
t1=$(gt); sleep 3; t2=$(gt)
confere "com o disco travado o tick continua (gametime $t1 -> $t2)" test "${t2:-0}" -ge $((${t1:-0} + 40))
ler() { cat "$1" > "$2" 2>/dev/null & local r=$!; sleep 3; kill "$r" 2>/dev/null; }
ler "$P.tmp" "$W/lido-tmp" & l1=$!; ler "$P" "$W/lido-final" & l2=$!; wait "$l1" "$l2"
confere "a gravacao da regiao estava presa no disco travado" test -s "$W/lido-tmp" -o -s "$W/lido-final"
fim
