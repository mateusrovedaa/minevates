#!/bin/bash
# Pistao que estava se movendo quando o chunk foi salvo continua la depois de reiniciar (patch 0100, issue #222).
# Com o tick congelado, o evento do pistao roda e o bloco em movimento fica parado no meio do
# caminho; o servidor salva, desliga e liga de novo, e o movimento termina ao carregar.
# Sem o patch, o bloco em movimento era salvo sem o bloco que carregava e virava ar, e os dados
# dele iam para o cliente, que desenhava ar no lugar da animacao.
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 60; quit"
c "tp Zed 0.5 120 -3.5"; c "gamemode creative Zed"; sleep 2
c "fill -3 119 -6 8 119 8 minecraft:stone"; c "fill -3 120 -6 8 123 8 minecraft:air"
# A: pistao esticado que vai recolher. B: pistao recolhido que vai empurrar uma pedra.
c "setblock 2 120 0 minecraft:piston[facing=east]"; c "setblock 1 120 0 minecraft:redstone_block"
c "setblock 2 120 4 minecraft:piston[facing=east]"; c "setblock 3 120 4 minecraft:cobblestone"
sleep 3
confere "A esticou" bloco "3 120 0" "minecraft:piston_head"
# O jogo oficial nao manda os dados do bloco em movimento: o cliente faz o dele e anima (#217)
confere "o cliente nao recebe os dados do pistao em movimento" nao grep -q "^BEDATA [23] 120 0 " "$W/Zed.log"
c "tick freeze"; sleep 1
c "setblock 1 120 0 minecraft:air"; c "setblock 1 120 4 minecraft:redstone_block"; sleep 2
confere "A: o pistao que recolhe esta em movimento" bloco "2 120 0" "minecraft:moving_piston"
confere "B: a pedra empurrada esta em movimento" bloco "4 120 4" "minecraft:moving_piston"
c "save-all"; sleep 3; echo stop >&3
for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
"$PUMPKIN_BIN" < console.in > server2.log 2>&1 & SP=$!
for _ in $(seq 120); do grep -q "Server is now running" server2.log && break; sleep 1; done
bot Zed "wait 20; quit"; c "tp Zed 0.5 120 -3.5"; sleep 2
c "tick unfreeze"; sleep 3
q2() { local n; n=$(wc -l < server2.log); echo "$*" >&3; sleep 1; tail -n +$((n + 1)) server2.log; }
bloco2() { q2 "execute if block $1 $2" | grep -q "Test passed"; }
confere "A: depois de reiniciar o pistao continua la" bloco2 "2 120 0" "minecraft:piston"
confere "B: a pedra empurrada continua la" bloco2 "4 120 4" "minecraft:cobblestone"
confere "B: a cabeca do pistao continua la" bloco2 "3 120 4" "minecraft:piston_head"
fim
