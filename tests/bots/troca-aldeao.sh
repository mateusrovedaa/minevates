#!/bin/bash
# Issue #95: no travamento de 16/12 ~20h (fase "pacotes") um jogador comprava de um aldeao.
# O bot abre a troca e tenta comprar 40 vezes (so a primeira compra passa; a janela abre todas); o /perfil mede a fase "pacotes" e o log de tick lento
# (200 ms). Nao confere nada, e medicao. MUNDO opcional (ex.: copia da base); X Y Z do aldeao.
source "$(dirname "$0")/lib.sh"
X=${X:-0}; Y=${Y:-120}; Z=${Z:-0}
servidor
c "perfil lento 200"
c "gamerule do_mob_spawning false"
c "fill $((X-2)) $((Y-1)) $((Z-2)) $((X+2)) $((Y-1)) $((Z+2)) minecraft:stone"
ROT="wait 4"
for i in $(seq 40); do ROT="$ROT; interact type=143; wait 0.7; trade 0; wait 0.3; click 2 0 1; wait 0.3; closewin; wait 0.4"; done
c "setworldspawn $X $Y $((Z-1))"
bot Troca "$ROT; wait 2; quit"
sleep 2
c "kill @e[type=minecraft:villager]"
c "summon minecraft:villager $X.5 $Y $((Z+1)).5 {NoAI:1b,VillagerData:{profession:\"minecraft:librarian\",level:2,type:\"minecraft:plains\"},Xp:20,Offers:{Recipes:[{buy:{id:\"minecraft:emerald\",count:1},buyB:{id:\"minecraft:book\",count:1},sell:{id:\"minecraft:enchanted_book\",count:1,components:{\"minecraft:stored_enchantments\":{\"minecraft:mending\":1}}},uses:0,maxUses:9999}]}}"
c "tp Troca $X.5 $Y $((Z-1)).5 0 0"; sleep 1
c "give Troca minecraft:emerald 64"; c "give Troca minecraft:book 64"
q "perfil" > /dev/null
sleep 80
R=$(ESPERA=3 q "perfil")
echo "$R" | sed 's/^\[[^]]*\] //' | grep -E "Perfil dos|TOTAL do tick|pacotes  |pior tick" | head -8
grep -c "CLICKED" "$W/Troca.log" | sed 's/^/cliques: /'
q "clear Troca minecraft:enchanted_book 0" | grep -o "Found [0-9]* matching\|[0-9]* items\|No items" | head -2
grep "tick lento" server.log | grep -v "relatório" | head -5
fim
