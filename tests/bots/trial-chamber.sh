#!/bin/bash
# Trial chamber (patches 0060 e 0062). Barril: os barris das trial chambers vem com loot, como no
# jogo oficial; o barril do Pumpkin descartava o LootTable e saia vazio (o bau ja funcionava, fica
# de controle). Cofre (vault): acende quando chega perto um jogador que ainda nao abriu, aceita a
# chave, abre e solta a recompensa um item por segundo, e nao abre de novo para o mesmo jogador.
# Antes o cofre nunca acendia (nao tinha tick) e recusava toda chave.
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 12; use 0 121 3; wait 2; closewin; wait 1; use 1 121 -3; wait 2; closewin; wait 3; use 3 120 0 4; wait 20; use 3 120 0 4; wait 60; quit"
bot Olho "wait 200; quit"   # fica longe do cofre e segura o chunk carregado
c "gamemode survival Zed"; c "tp Olho -3.5 120 -5.5"
c "fill -4 119 -6 8 119 8 minecraft:stone"; c "fill -4 120 -6 8 124 8 minecraft:air"
c "tp Zed 0.5 120 0.5"
c "place template minecraft:trial_chambers/decor/barrel 0 120 3"
c "place template minecraft:trial_chambers/chests/supply 0 120 -4"
c "setblock 3 120 0 minecraft:vault[facing=west]"
c "give Zed minecraft:trial_key 2"
espera() { for _ in $(seq 40); do "$@" && return 0; sleep 0.5; done; return 1; }
usos() { [ "$(grep -c '^USED 3 120 0' "$W/Zed.log")" -ge "$1" ]; }
confere "cofre acende com o jogador perto" espera bloco "3 120 0" "minecraft:vault[vault_state=active]"
confere "barril da trial chamber abre com loot" espera tem "data get block 0 121 3" "Items: \\[{"
confere "controle: bau de suprimentos abre com loot" espera tem "data get block 1 121 -3" "Items: \\[{"
espera usos 1
confere "a chave abre o cofre e solta a recompensa" espera bloco "3 120 0" "minecraft:vault[vault_state=ejecting]"
confere "gastou uma chave" tem "clear Zed minecraft:trial_key 0" "Found 1 "
confere "depois de soltar tudo, apaga para quem ja abriu" espera bloco "3 120 0" "minecraft:vault[vault_state=inactive]"
c "tp Zed 2.0 120 0.5"
espera usos 2; sleep 2
confere "segunda chave do mesmo jogador e recusada" tem "clear Zed minecraft:trial_key 0" "Found 1 "
c "clear Zed minecraft:trial_key"
confere "a recompensa veio para o Zed" tem "clear Zed" "Removed"
fim
