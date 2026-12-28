#!/bin/bash
# Comandos antigos (claims): o Tab do /claims nao sugere mais /trust e os outros, mas eles continuam
# funcionando, sozinhos e depois de /claims. O Tab do /claim sugere os novos, o /claim ajuda explica
# todos e o /help nao mostra os antigos.
source "$(dirname "$0")/lib.sh"
servidor claims
bot Alice "wait 8; tab claims; wait 1; tab claim; wait 1; cmd claim criar 11; wait 1; cmd claims trust Bob; wait 1; cmd trust Caio; wait 1; cmd claim amigo Davi bau; wait 1; cmd claim remover Bob; wait 1; cmd claims trustlist; wait 1; cmd claims abandonclaim; wait 1; cmd claim ajuda; wait 1; cmd help claim; wait 1; cmd help trust; wait 1; cmd help 1; wait 1; cmd claim apagar todos; wait 1; cmd claim criar 11; wait 1; cmd claim amigo !!; wait 1; cmd claim apagar todos; wait 1; cmd claim apagar todos confirmar; wait 1; chat fim-do-roteiro; wait 20; quit"
c "op Alice"; c "gamemode creative Alice"; c "tp Alice 0.5 120 0.5"
for _ in $(seq 80); do grep -q "^CHAT .*fim-do-roteiro" "$W/Alice.log" && break; sleep 0.5; done
aba() { grep "^TAB " "$W/Alice.log" | sed -n "$1p"; }
diz() { grep "^CHAT " "$W/Alice.log" | grep -qi -- "$1"; }
lista_limpa() {   # a pagina 1 vai do /a em diante: /abandonclaim e /accesstrust seriam os primeiros
  grep -q "Page 1/" "$W/Alice.log" && ! grep -v "^SENT" "$W/Alice.log" | grep -qE "/(abandon(all)?claim|accesstrust)"
}
ajuda_completa() {
  local r; r=$(awk '$0=="SENT /claim ajuda"{p=1; next} /^SENT /{p=0} p' "$W/Alice.log")   # so a resposta, sem o que o bot mandou
  grep -qi "so voce mexe na sua area" <<<"$r" || return 1
  for x in max criar pa cancelar ver info lista amigo remover explosoes apagar; do grep -q "/claim $x" <<<"$r" || { echo "falta $x"; return 1; }; done
}
confere "o roteiro foi ate o fim" diz fim-do-roteiro
confere "Tab do /claim sugere os novos" eval 'aba 2 | grep -q amigo && aba 2 | grep -q apagar'
confere "Tab do /claims respondeu" eval 'aba 1 | grep -q version'
confere "Tab do /claims nao sugere os antigos" eval '! aba 1 | grep -qE "trust|abandon"'
confere "/claims trust ainda funciona" diz "bob pode construir"
confere "/trust ainda funciona" diz "caio pode construir"
confere "/claim amigo <nome> bau funciona" diz "davi pode abrir baus"
confere "/claim remover funciona" diz "Permissao removida: bob"
confere "/claims abandonclaim ainda funciona" diz "Terreno removido"
confere "/claim ajuda lista os comandos novos" ajuda_completa
confere "/help claim aponta para o /claim ajuda" grep -q "Protege a sua base.*/claim ajuda" "$W/Alice.log"
confere "/help trust: o comando antigo esta escondido" nao grep -q "Help - /trust" "$W/Alice.log"
confere "a lista do /help nao tem nenhum antigo" lista_limpa
confere "nome errado no /claim amigo ensina o comando novo" diz "Uso: /claim amigo"
confere "/claim apagar todos sem terreno avisa" diz "nao tem nenhum terreno"
confere "/claim apagar todos pergunta antes" diz "Apagar todos os seus terrenos (1)"
confere "/claim apagar todos confirmar apaga" diz "Removidos 1"
fim
