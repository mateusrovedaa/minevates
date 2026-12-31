#!/bin/bash
# Pistao comum (patch 0095, issue #200): com a chave vanilla_piston_block_events ligada ou
# desligada, o pistao normal e o grudento fazem o mesmo de sempre: estendem, empurram, recolhem
# e o grudento puxa o bloco de volta. A chave so muda a ordem dos eventos de pistao no tick.
source "$(dirname "$0")/lib.sh"
for chave in false true; do
  # a chave ja esta no pumpkin.toml do repo: troca o valor (CONFIG repetiria a chave, e o
  # Pumpkin descarta chave repetida e usa o padrao)
  AJUSTE="s/^vanilla_piston_block_events = .*/vanilla_piston_block_events = $chave/" servidor
  confere "[$chave] chave no pumpkin.toml" grep -qx "vanilla_piston_block_events = $chave" pumpkin.toml
  confere "[$chave] config sem erro" nao grep -q "Invalid setting" server.log
  # o servidor avisa no log quando a chave esta ligada: prova que este binario a leu
  if [ "$chave" = true ]; then
    confere "[true] servidor diz que a chave esta ligada" grep -q "vanilla_piston_block_events is on" server.log
  else
    confere "[false] servidor nao diz que a chave esta ligada" nao grep -q "vanilla_piston_block_events is on" server.log
  fi
  bot Olho "wait 25; quit"
  sleep 3
  c "tp Olho 0.5 122 -3.5"
  c "fill -4 119 -6 8 119 8 minecraft:stone"; c "fill -4 120 -6 8 123 8 minecraft:air"
  c "setblock 0 120 0 minecraft:piston[facing=east]"; c "setblock 1 120 0 minecraft:stone"
  c "setblock 0 120 2 minecraft:sticky_piston[facing=east]"; c "setblock 1 120 2 minecraft:stone"
  c "setblock -1 120 0 minecraft:redstone_block"; c "setblock -1 120 2 minecraft:redstone_block"
  sleep 2
  confere "[$chave] pistao empurra a pedra" bloco "2 120 0" minecraft:stone
  confere "[$chave] pistao fica estendido" bloco "1 120 0" minecraft:piston_head
  confere "[$chave] grudento empurra a pedra" bloco "2 120 2" minecraft:stone
  c "setblock -1 120 0 minecraft:air"; c "setblock -1 120 2 minecraft:air"
  sleep 2
  confere "[$chave] pistao recolhe e a pedra fica" bloco "2 120 0" minecraft:stone
  confere "[$chave] frente do pistao vazia" bloco "1 120 0" minecraft:air
  confere "[$chave] pistao inteiro" bloco "0 120 0" "minecraft:piston[extended=false]"
  confere "[$chave] grudento puxa a pedra" bloco "1 120 2" minecraft:stone
  confere "[$chave] grudento inteiro" bloco "0 120 2" "minecraft:sticky_piston[extended=false]"
  echo stop >&3
  for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
  kill -9 "$SP" 2>/dev/null; wait "$SP" 2>/dev/null   # a proxima rodada apaga a pasta e usa a porta
done
echo "$NOME: $OKS ok, $FALHAS falha(s)  (logs em $W)"
[ "$FALHAS" -eq 0 ]
