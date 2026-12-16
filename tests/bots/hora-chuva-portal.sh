#!/bin/bash
# Hora e chuva depois de trocar de mundo (patch 0053; relato de 16/12/2026): quem voltava do
# Nether via o overworld de dia com o servidor de noite, ou sem a chuva que os outros viam. O
# jogo oficial manda o relogio e o clima do mundo a cada troca de mundo e a cada renascimento.
source "$(dirname "$0")/lib.sh"
servidor
bot Viajante "wait 30; quit"
sleep 3
c "fill -2 119 -2 2 119 2 minecraft:stone"; c "tp Viajante 0.5 120 0.5"
c "weather rain"; sleep 2
c "execute in minecraft:the_nether run fill -2 119 -2 2 119 2 minecraft:netherrack"
c "execute in minecraft:the_nether run tp Viajante 0.5 120 0.5"; sleep 3
# a noite chega no overworld enquanto ele esta no Nether: so quem esta la recebe
c "time set 18000"; sleep 1
c "tp Viajante 0.5 120 0.5"; sleep 4
# o que chegou depois da ultima troca de mundo
awk '/^RESPAWN/ { n = NR } { l[NR] = $0 } END { for (i = n; i <= NR; i++) print l[i] }' "$W/Viajante.log" > "$W/depois.log"
confere "voltou ao overworld (RESPAWN)" grep -q "^RESPAWN" "$W/Viajante.log"
confere "recebeu o relogio do dia ao voltar" grep -qE "^TIME clocks=[1-9]" "$W/depois.log"
confere "recebeu a chuva ao voltar" grep -q "^GAMEEVENT 1 " "$W/depois.log"
fim
