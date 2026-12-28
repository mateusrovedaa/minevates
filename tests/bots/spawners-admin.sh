#!/bin/bash
# /spawners admin (issue #47): a staff muda mobs, preços, abates e ritmo pelo jogo; o comando grava o
# config.toml, vale na hora e recusa chefe, mob que não existe e valor ruim sem mexer no arquivo.
source "$(dirname "$0")/lib.sh"
DADOS=$(mktemp -d); mkdir -p "$DADOS/spawners"
cp "$RAIZ/server/plugins/data/spawners/config.toml" "$DADOS/spawners/config.toml"
servidor basics clans claims perms spawners
CFG=$W/plugins/data/spawners/config.toml
arquivo() { grep -q -- "$1" "$CFG"; }

confere "listar mostra os 4 mobs" tem "spawners admin listar" "Vaca (cow)"
confere "adicionar usa o nome do catálogo" tem "spawners admin adicionar zombie comum" "Zumbi (zombie) à venda"
confere "o zumbi foi gravado no arquivo" arquivo 'id = "zombie"'
confere "e vale na hora" tem "spawners admin listar" "Zumbi (zombie)"
confere "chefe é recusado" tem "spawners admin adicionar wither mitico" "Recusado"
confere "mob que não existe é recusado" tem "spawners admin adicionar dragao_rosa comum" "Recusado"
confere "o recusado não foi gravado" nao arquivo 'wither'
confere "preço muda" tem "spawners admin classe raro preco 15 1234" "1234 pilas"
confere "o preço foi gravado" arquivo '1234'
confere "ritmo ruim é recusado" tem "spawners admin classe raro ritmo 30 10 1" "Ritmo inválido"
confere "remover tira da venda" tem "spawners admin remover zombie" "saiu da venda"
confere "o arquivo ficou sem o zumbi" nao arquivo 'id = "zombie"'
confere "recarregar lê o que o admin gravou" tem "spawners recarregar" "4 mobs à venda"

echo "- arquivo com erro"
printf '\n[[mobs]]\nid = "pig"\nclass = "comum"\n' >> "$CFG"   # sem name: entrada com erro
confere "com entrada ruim no arquivo, não grava por cima" tem "spawners admin adicionar zombie comum" "entradas com erro"
confere "e o arquivo continua como estava" arquivo 'id = "pig"'

echo "- jogador comum"
bot Ana "wait 5; cmd spawners admin adicionar zombie comum; wait 2; quit"; sleep 9
confere "jogador sem permissão não usa" grep -q "Use só" "$W/Ana.log"
confere "e nada mudou" nao arquivo 'id = "zombie"'
confere "nenhum panic" nao grep -q "panicked" server.log
fim
