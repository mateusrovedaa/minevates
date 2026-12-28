#!/bin/bash
# Skin da conta original (issue #120, patch 0090): quem trocou a skin na Mojang entra com a guardada e
# logo depois do /login todos veem a nova, ele tambem, mesmo que tenha saido so para trocar e voltado em
# seguida. Quem nao trocou nao e renascido a toa. O /skin no meio do jogo aparece na hora e nao mexe na
# posicao nem na pocao de quem trocou.
# O bot guarda a skin como o jogo de verdade: vale a primeira ate o jogador sair da lista (SHOWN/UNSHOWN).
# Usa a internet (Mojang). Notch = skin guardada diferente da atual; jeb_ = a mesma de hoje; Dinnerbone =
# saiu, trocou a skin e voltou 20 s depois da ultima busca.
D=$(mktemp -d) || exit 2; mkdir -p "$D/skins"
AGORA=$(date +%s); ANTES=$((AGORA - 3600))
b64() { base64 | tr -d '\r\n'; }
ASSINATURA=$(printf 'assinatura de mentira, so para o teste com bots, que nao confere' | b64)
VELHA=$(printf '{"timestamp":1,"textures":{"SKIN":{"url":"http://textures.minecraft.net/texture/velha"}}}' | b64)
# A skin atual do jeb_, com outra hora dentro, como a Mojang responde a cada busca
ATUAL=$(curl -fsS "https://sessionserver.mojang.com/session/minecraft/profile/853c80ef3c3749fdaa49938b674adae6?unsigned=false" |
  sed -n 's/.*"value" *: *"\([^"]*\)".*/\1/p' | base64 -d | sed 's/"timestamp" *: *[0-9]*/"timestamp" : 1/' | b64)
[ -n "$ATUAL" ] || { echo "sem resposta da Mojang"; exit 2; }
cat > "$D/skins/cache.json" <<FIM
{"name:notch":{"value":"$VELHA","signature":"$ASSINATURA","at":$ANTES},"name:jeb_":{"value":"$ATUAL","signature":"$ASSINATURA","at":$ANTES},
 "name:dinnerbone":{"value":"$VELHA","signature":"$ASSINATURA","at":$((AGORA - 20))},"name:olheiro":{"missing":true,"at":$AGORA},"name:troca":{"missing":true,"at":$AGORA}}
FIM
DADOS=$D
source "$(dirname "$0")/lib.sh"
SENHA="cmd register senha123 senha123"
# skin <quem olha> <de quem>: a que o jogo de quem olha esta mostrando agora
skin() { awk -v n="$2" '$1=="UNSHOWN"&&$2==n{s=""} $1=="SHOWN"&&$2==n{s=$3} END{print s}' "$W/$1.log"; }
nova() { case "$(skin "$1" "$2")" in ""|skin=none|skin=${#VELHA}:*) return 1 ;; esac; }
renasceu() { grep -c "^RESPAWN$" "$W/$1.log"; }
# o jogo desenha o proprio jogador com a skin que tinha ao entrar, e de novo a cada renascimento
se_ve() { awk -v n="$1" -v v="skin=${#VELHA}:" '$1=="SHOWN"&&$2==n{s=$3; if(!d)d=s} $1=="RESPAWN"{d=s} END{exit !(d&&d!="skin=none"&&index(d,v)!=1)}' "$W/$1.log"; }
pocao() { awk '$1=="RESPAWN"{r=1} $1=="EFFECT"{if(r)d=1; else a=1} END{exit !(a&&d)}' "$W/$1.log"; }
espera() { local n=$1; shift; for _ in $(seq "$n"); do "$@" && return; sleep 1; done; return 1; }
# cinco bots no mesmo endereco; o servidor aceita 3 contas por endereco
mkdir -p "$D/login"; sed 's/^max-accounts-per-ip.*/max-accounts-per-ip = 9/' "$RAIZ/server/plugins/data/login/config.toml" > "$D/login/config.toml"
servidor skins login
c "forceload add 0 0"; c "fill 0 149 0 15 149 15 minecraft:stone"
bot Olheiro "wait 2; $SENHA; wait 45; quit"
bot Troca "wait 2; $SENHA; wait 11; cmd skin jeb_; wait 28; quit"
bot jeb_ "wait 3; $SENHA; wait 34; quit"
bot Notch "wait 11; $SENHA; wait 22; quit"
bot Dinnerbone "wait 9; $SENHA; wait 18; quit"
c "tp Troca 5.5 150 5.5"; c "effect give Troca minecraft:speed 28 1"   # menos de 30 s: o servidor reenvia sozinho a cada 30
confere "a skin nova do Notch chega da Mojang" espera 8 nova Olheiro Notch
sleep 2
confere "Notch: nada de renascer antes da senha" test "$(renasceu Notch)" -eq 0
confere "Notch: depois da senha ele mesmo ve a skin nova" espera 14 se_ve Notch
sleep 4   # tempo de um renascimento a mais aparecer
confere "Notch: renasce uma vez so" test "$(renasceu Notch)" -eq 1
confere "Notch: os outros veem a skin nova" nova Olheiro Notch
confere "Dinnerbone: voltou logo e ele mesmo ve a skin nova" se_ve Dinnerbone
confere "Dinnerbone: os outros tambem" nova Olheiro Dinnerbone
confere "jeb_: skin igual, nao renasce" test "$(renasceu jeb_)" -eq 0
confere "jeb_: os outros veem a skin dele" nova Olheiro jeb_
confere "/skin no meio do jogo: ele mesmo ve" se_ve Troca
confere "/skin no meio do jogo: os outros veem" nova Olheiro Troca
confere "/skin no meio do jogo: fica no mesmo lugar" tem "execute positioned 5.5 150 5.5 if entity @a[name=Troca,distance=..1]" "Test passed"
confere "/skin no meio do jogo: a pocao continua na tela" pocao Troca
confere "nenhuma busca falhou" nao grep -q "could not fetch" server.log
confere "nenhum panic no servidor" nao grep -qi "panic" server.log
rm -rf "$D"
fim
