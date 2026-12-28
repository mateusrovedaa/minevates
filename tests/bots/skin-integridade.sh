#!/bin/bash
# Trocar de skin renasce a pessoa no lugar (issue #120, patch 0090): nada dela pode mudar nem sumir.
# Dono troca com inventario, armadura, XP e vida; Bau troca com um bau aberto e metade dos diamantes presa no
# mouse; Sai pede a skin e sai antes da resposta; Staff troca escondida no /admin (basics). Depois o
# servidor reinicia sem internet para o plugin (Mojang fora do ar): todos entram com a skin guardada.
# Usa a internet so na primeira parte.
D=$(mktemp -d) || exit 2; mkdir -p "$D/skins"
AGORA=$(date +%s)
b64() { base64 | tr -d '\r\n'; }
VELHA=$(printf '{"timestamp":1,"textures":{"SKIN":{"url":"http://textures.minecraft.net/texture/velha"}}}' | b64)
ASSINATURA=$(printf 'assinatura de mentira, so para o teste com bots, que nao confere' | b64)
nada() { printf '"name:%s":{"missing":true,"at":%s},' "$1" "$AGORA"; }
echo "{$(nada dono)$(nada bau)$(nada sai)$(nada staff)\"name:dinnerbone\":{\"value\":\"$VELHA\",\"signature\":\"$ASSINATURA\",\"at\":$((AGORA - 3600))}}" > "$D/skins/cache.json"
DADOS=$D
source "$(dirname "$0")/lib.sh"
renasceu() { grep -c "^RESPAWN$" "$W/$1.log"; }
espera() { local n=$1; shift; for _ in $(seq "$n"); do "$@" && return; sleep 1; done; return 1; }
renasceu_ja() { [ "$(renasceu "$1")" -ge 1 ]; }
# entrou <bot> <tamanho da skin, vazio = qualquer uma>: a skin com que nasceu
entrou() { grep -m1 "^SHOWN $1 " "$W/$1.log" | grep -v "skin=none" | grep -q "skin=${2:-[0-9]*}:"; }
# ficha: o que o servidor guarda do Dono, um campo por linha, na ordem de CAMPOS
CAMPOS="Inventory equipment XpLevel XpP Health foodLevel playerGameType Pos SelectedItemSlot"
ficha() {
  local n; n=$(wc -l < server.log)
  for k in $CAMPOS; do echo "data get entity Dono $k" >&3; sleep 0.1; done; sleep 2
  paste -d' ' <(tr ' ' '\n' <<< "$CAMPOS") <(tail -n +$((n + 1)) server.log | sed -n 's/.*entity data: //p') |
    awk '$1!="Inventory"{print;next} {gsub(/\}, \{Slot/,"}\n{Slot"); gsub(/^Inventory \[|\]$/,""); print | "sort"}'   # os itens saem sem ordem certa
}
diamantes() { grep -o 'minecraft:diamond"[^}]*\|count: [0-9]*[^}]*minecraft:diamond"' | grep -o 'count: [0-9]*' | awk '{s+=$2} END{print s+0}'; }

servidor basics skins
c "forceload add 0 0"; c "gamerule minecraft:natural_health_regeneration false"
c "fill 0 149 0 15 149 15 minecraft:stone"
c 'setblock 8 150 8 minecraft:chest{Items:[{Slot:0b,id:"minecraft:diamond",count:64}]}'
bot Dono "wait 17; cmd skin jeb_; wait 14; quit"
bot Bau "wait 9; use 8 150 8; wait 2; click 0 1; wait 1; cmd skin jeb_; wait 6; closewin; wait 14; quit"
bot Sai "wait 3; cmd skin Notch; wait 0.2; quit"
bot Staff "wait 5; cmd admin; wait 5; cmd skin jeb_; wait 28; quit"; c "op Staff"
c "gamemode survival @a"; c "clear @a"; c "tp Dono 2.5 150 2.5 90 0"; c "tp Bau 7.5 150 6.5 0 30"
c "give Dono minecraft:diamond 40"; c 'give Dono minecraft:diamond_sword[minecraft:custom_name="Espada",minecraft:enchantments={"minecraft:sharpness":5}] 1'
c "item replace entity Dono armor.chest with minecraft:elytra[minecraft:damage=100]"; c "item replace entity Dono weapon.offhand with minecraft:shield"
c "xp set Dono 7 levels"; c "xp set Dono 5 points"; c "damage Dono 6"
sleep 1; ANTES=$(ficha)
echo "$ANTES" | cut -c1-150 | sed 's/^/    /'
confere "controle: a ficha do Dono foi lida inteira" grep -q "^SelectedItemSlot [0-9]" <<< "$ANTES"
confere "controle: o Sai pediu a skin antes de sair" grep -q '"sai"' plugins/data/skins/players.json
confere "Dono: a skin nova aparece" espera 15 renasceu_ja Dono
sleep 2; DEPOIS=$(ficha)
confere "Dono: itens, armadura, XP, vida, fome, lugar e modo iguais" test "$ANTES" = "$DEPOIS"
[ "$ANTES" = "$DEPOIS" ] || diff <(echo "$ANTES") <(echo "$DEPOIS")
confere "Bau: trocou com o bau aberto" awk '/^WINDOW /{w=1} /^WINDOWCLOSED/{w=0} /^RESPAWN$/{if(w)ok=1} END{exit !ok}' "$W/Bau.log"
sleep 3
NO_BAU=$(q "data get block 8 150 8 Items" | diamantes); COM_ELE=$(q "data get entity Bau Inventory" | diamantes); NO_CHAO=$(q "execute as @e[type=item] run data get entity @s Item" | diamantes)
echo "  diamantes: $NO_BAU no bau, $COM_ELE com ele, $NO_CHAO no chao"
confere "Bau: nenhum diamante sumiu nem dobrou" test $((NO_BAU + COM_ELE + NO_CHAO)) -eq 64
confere "Bau: os do mouse ficaram com ele" test "$COM_ELE" -eq 32
confere "Staff escondida: troca e continua fora do TAB" awk '/^UNSHOWN Staff/{u=1} u&&/^SHOWN Staff/{v=1;ok=0} v&&/^LISTED false Staff/{ok=1} v&&/^LISTED true/{ok=0} END{exit !ok}' "$W/Bau.log"
confere "Staff escondida: continua invisivel" tem "data get entity Staff active_effects" "minecraft:invisibility"
bot Sai "wait 4; quit"
confere "Sai: a skin que chegou depois de ele sair vale na volta" espera 4 entrou Sai
confere "nenhum panic no servidor" nao grep -qi "panic" server.log

# reinicia com a internet negada so ao plugin
sleep 3; c "save-all"; sleep 1; echo stop >&3
for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
mv server.log server1.log
awk '/^\[/{s=($0=="[plugins.overrides.skins]")} s&&/^allowed_permissions/{$0="allowed_permissions = [\"fs.read.data\", \"fs.write.data\"]"} s&&/^blocked_permissions/{$0="blocked_permissions = [\"http.outbound\", \"network.dns\"]"} 1' pumpkin.toml > p.tmp && mv p.tmp pumpkin.toml
"$PUMPKIN_BIN" < console.in > server.log 2>&1 & SP=$!   # religa
for _ in $(seq 120); do grep -q "Server is now running" server.log && break; sleep 1; done
bot Dono "wait 16; quit"
bot Dinnerbone "wait 4; cmd skin Grumm; wait 9; quit"
confere "sem Mojang: Dono entra com a skin que escolheu antes de reiniciar" espera 5 entrou Dono
confere "sem Mojang: Dinnerbone entra com a guardada" espera 5 entrou Dinnerbone "${#VELHA}"
VOLTOU=$(ficha)
confere "Dono: a ficha continua igual depois de reiniciar" test "$ANTES" = "$VOLTOU"
[ "$ANTES" = "$VOLTOU" ] || diff <(echo "$ANTES") <(echo "$VOLTOU")
confere "sem Mojang: o /skin avisa que nao deu" espera 8 grep -q "CHAT.*Nao foi possivel buscar" "$W/Dinnerbone.log"
confere "sem Mojang: ninguem e expulso" nao grep -q "^KICK" "$W/Dono.log" "$W/Dinnerbone.log"
confere "sem Mojang: a skin guardada nao se perde" grep -q "$VELHA" plugins/data/skins/cache.json
confere "nenhum panic depois de reiniciar" nao grep -qi "panic" server.log
rm -rf "$D"
fim
