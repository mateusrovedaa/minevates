#!/bin/bash
# Quatro fazendas densas longe uma da outra, com os 14 plugins e endermans pegando e pondo blocos:
# o BlockLog escuta EntityChangeBlockEvent e o tick das entidades tem de continuar em ilhas
# paralelas, com o registro feito e sem estourar o prazo dos plugins (issue #95).
# N=350 muda quantos mobs cada fazenda tem (padrao 150).
source "$(dirname "$0")/lib.sh"
# quatro bots do mesmo endereco: sem o limite de contas por IP do login
DADOS=$(mktemp -d); mkdir -p "$DADOS/login"
sed 's/^\( *max-accounts-per-ip *=\).*/\1 0/' "$RAIZ/server/plugins/data/login/config.toml" > "$DADOS/login/config.toml"
servidor basics blocklog claims clans eventos graves login market oldpvp perms regions rewards scripts skins
confere "os 14 plugins carregam" test "$(grep -c "Loaded [a-z]* (0" server.log)" -eq 14
N=${N:-150}
G=("-400 0" "400 0" "0 -400" "0 400")
for b in 0 1 2 3; do bot "Bot$b" "wait 4; cmd register senha123 senha123; wait 300; quit"; sleep 6; done
sleep 5
for b in 0 1 2 3; do   # cada bot primeiro, para os chunks da fazenda carregarem antes do fill
  read -r x z <<< "${G[$b]}"
  c "gamemode creative Bot$b"
  c "tp Bot$b $x.5 110 $z.5"
done
# espera (no maximo 60 s) os quatro cantos da fazenda carregarem; sem isso o fill responde "not loaded"
carregou() {
  local x=$1 z=$2 dx dz
  for _ in $(seq 30); do
    for dx in -13 13; do for dz in -13 13; do
      tem "execute if loaded $((x + dx)) 100 $((z + dz))" "Test passed" || continue 3
    done; done
    return 0
  done
  return 1
}
# cada fill conferido num ponto dele: piso (centro e cantos), as quatro paredes e o ar de dentro
recinto() {
  local x=$1 z=$2 p
  for p in "$x 99 $z" "$((x - 12)) 99 $((z - 12))" "$((x + 12)) 99 $((z + 12))" \
    "$x 101 $((z - 13))" "$x 101 $((z + 13))" "$((x - 13)) 101 $z" "$((x + 13)) 101 $z"; do
    bloco "$p" minecraft:stone || return 1
  done
  bloco "$((x + 12)) 104 $((z - 12))" minecraft:air
}
for b in 0 1 2 3; do
  read -r x z <<< "${G[$b]}"
  confere "area da fazenda $b carregada" carregou "$x" "$z"
  c "fill $((x - 12)) 99 $((z - 12)) $((x + 12)) 99 $((z + 12)) minecraft:stone"
  c "fill $((x - 12)) 100 $((z - 12)) $((x + 12)) 104 $((z + 12)) minecraft:air"
  c "fill $((x - 13)) 100 $((z - 13)) $((x + 13)) 101 $((z - 13)) minecraft:stone"
  c "fill $((x - 13)) 100 $((z + 13)) $((x + 13)) 101 $((z + 13)) minecraft:stone"
  c "fill $((x - 13)) 100 $((z - 13)) $((x - 13)) 101 $((z + 13)) minecraft:stone"
  c "fill $((x + 13)) 100 $((z - 13)) $((x + 13)) 101 $((z + 13)) minecraft:stone"
  c "tp Bot$b $x.5 103 $z.5"
  confere "piso, paredes e ar da fazenda $b" recinto "$x" "$z"
done
TIPOS=(villager zombie skeleton villager)
for b in 0 1 2 3; do
  read -r x z <<< "${G[$b]}"
  for i in $(seq 0 $((N - 1))); do
    echo "summon minecraft:${TIPOS[$((i % 4))]} $((x - 10 + i % 21)) 100 $((z - 10 + i / 21))" >&3
    sleep 0.03
  done
done
# noite sem chuva (enderman foge de sol e agua), e blocos que ele pega espalhados em cada fazenda
c "time set midnight"; c "weather clear"
for b in 0 1 2 3; do
  read -r x z <<< "${G[$b]}"
  for dx in -10 -6 -2 2 6 10; do c "fill $((x + dx)) 100 $((z - 10)) $((x + dx)) 100 $((z + 10)) minecraft:dirt"; done
  for i in $(seq 0 11); do echo "summon minecraft:enderman $((x - 11 + i * 2)) 101 $z" >&3; sleep 0.05; done
done
sleep 15
q "perfil" > /dev/null
sleep 30
R=$(ESPERA=2 q "perfil ver")
# so o overworld: do cabecalho dele ate o proximo mundo
O=$(sed -n '/^== minecraft:overworld/,/^== minecraft:the_nether/p' <<< "$R")
grep -E "^  (TOTAL do mundo|entidades|entidades: plano de ilhas) " <<< "$O"
grep -o "% serie: [^,]*([^)]*)\|% ticks entidades em paralelo [0-9]* ([^)]*)\|% entidades na maior ilha [0-9]* ([^)]*)\|ilhas no plano [0-9]* ([^)]*)\|entidades ativas [0-9]* ([^)]*)" <<< "$O" | sed 's/^/  /'
par=$(grep -o "% ticks entidades em paralelo [0-9]*" <<< "$O" | head -1 | grep -o "[0-9]*$")
confere "com o blocklog carregado, as fazendas rodam em paralelo" test "${par:-0}" -gt 0
L=$(ESPERA=5 q "co lookup u:#enderman t:1h r:#global")
echo "$L" | head -15
confere "o blocklog registrou bloco pego por enderman" grep -q "#enderman" <<< "$L"
grep "prazo de evento estourado" server.log | cut -c1-200   # outros eventos (fluido no inicio) so aparecem
confere "nenhum prazo estourado no evento de bloco trocado por entidade" nao grep -q "prazo de evento estourado: EntityChangeBlockEvent" server.log
confere "nenhum panic no servidor" nao grep -qi "panic" server.log
confere "o servidor ainda responde" tem "list" "Bot0"
fim
