#!/bin/bash
# Rotulos do repositorio (lista fechada, usada pela triagem: .claude/skills/triagem).
# Idempotente: cria ou atualiza cada rotulo; troca os rotulos padrao do GitHub, em ingles,
# pelos nossos. Uso: tools/rotulos.sh
set -eu
R=mateusrovedaa/minevates
rotulo() { gh label create "$1" -R $R --color "$2" --description "$3" --force >/dev/null && echo "ok $1"; }

# Tipo (um so)
rotulo bug        d73a4a "Algo não funciona como deveria"
rotulo sugestao   0e8a16 "Ideia nova ou melhoria"
rotulo docs       0075ca "Documentação, site, textos"
rotulo testes     5319e7 "Testes com bots ou de unidade"
# Area (um ou mais)
rotulo pumpkin    d93f0b "O servidor em si (patches do Pumpkin)"
rotulo plugin     1d76db "Mudança em plugin"
rotulo economia   fbca04 "Loja, preços, pilas"
rotulo eventos    c5def5 "Eventos, arena, guerra de clans"
rotulo clans      b60205 "Clans e guerra"
rotulo discord    5865f2 "Integração com o Discord"
rotulo site       0e7490 "Site e changelog"
rotulo infra      bfdadc "Painel, deploy, backup, CI, desempenho"
# Status
rotulo precisa-debate      fef2c0 "A ideia precisa de conversa antes de programar"
rotulo aguardando-autor    ededed "Perguntas ou ajustes pedidos ao autor"
rotulo decisao             f9d0c4 "Só o Roveda decide (docs/principios.md)"
rotulo aprovada            0b6623 "Ideia aprovada pelo Roveda: pode programar"
rotulo pronto-para-revisao 2ea44f "Passou na triagem, esperando revisão final"
rotulo duplicada           cfd3d7 "Já existe outra issue ou PR igual"
rotulo boa-primeira-issue  7057ff "Boa para quem está começando"

# Padroes do GitHub: os usados viram o nosso equivalente, e todos saem
migra() {
  for n in $(gh issue list -R $R --state all --label "$1" --limit 500 --json number -q '.[].number'); do
    gh issue edit "$n" -R $R --add-label "$2" --remove-label "$1" >/dev/null && echo "#$n: $1 -> $2"
  done
  gh label delete "$1" -R $R --yes >/dev/null 2>&1 && echo "removido $1" || true
}
migra enhancement sugestao
migra documentation docs
migra duplicate duplicada
migra "good first issue" boa-primeira-issue
for l in "help wanted" invalid question wontfix; do
  gh label delete "$l" -R $R --yes >/dev/null 2>&1 && echo "removido $l" || true
done
