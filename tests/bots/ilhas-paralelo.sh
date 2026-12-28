#!/bin/bash
# Quatro grupos densos de mobs longe um do outro (como fazendas em bases diferentes), sem papagaio:
# o tick das entidades deve rodar em ilhas paralelas (patch 0082, issue #95). Mostra no /perfil o
# tempo das entidades, o tempo do plano de ilhas e em que passo o plano desiste, quando desiste.
# N=350 bash ilhas-paralelo.sh muda quantos mobs cada grupo tem (padrao 150, ate 441).
source "$(dirname "$0")/lib.sh"
servidor
N=${N:-150}
G=("-400 0" "400 0" "0 -400" "0 400")
for b in 0 1 2 3; do bot "B$b" "wait 260; quit"; done
sleep 5
for b in 0 1 2 3; do   # cada bot primeiro, para os chunks da fazenda carregarem antes do fill
  read -r x z <<< "${G[$b]}"
  c "gamemode creative B$b"
  c "tp B$b $x.5 110 $z.5"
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
  c "tp B$b $x.5 103 $z.5"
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
sleep 15
q "perfil" > /dev/null
sleep 30
R=$(ESPERA=2 q "perfil ver")
# so o overworld: do cabecalho dele ate o proximo mundo
O=$(sed -n '/^== minecraft:overworld/,/^== minecraft:the_nether/p' <<< "$R")
grep -E "^  (TOTAL do mundo|entidades|entidades: plano de ilhas) " <<< "$O"
grep -o "% serie: [^,]*([^)]*)\|% ticks entidades em paralelo [0-9]* ([^)]*)\|% entidades na maior ilha [0-9]* ([^)]*)\|ilhas no plano [0-9]* ([^)]*)\|entidades ativas [0-9]* ([^)]*)" <<< "$O" | sed 's/^/  /'
par=$(grep -o "% ticks entidades em paralelo [0-9]*" <<< "$O" | head -1 | grep -o "[0-9]*$")
confere "grupos longe um do outro rodam em paralelo" test "${par:-0}" -gt 0
fim
