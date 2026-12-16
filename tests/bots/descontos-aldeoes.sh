#!/bin/bash
# Descontos dos aldeoes iguais para todos (patch 0038). O aldeao gosta muito do Curador (fofoca
# major_positive 20 = reputacao 100, como depois de curar um zumbi-aldeao) e o Outro, que nunca
# fez nada, abre as trocas. A troca custa 20 esmeraldas com priceMultiplier 0.05, entao o desconto
# de reputacao 100 e de 5. Com world.shared_villager_discounts = true o Outro paga 15; com false
# (o padrao, igual ao jogo oficial) paga 20.
source "$(dirname "$0")/lib.sh"

# Target da fofoca: o UUID offline do jogador (MD5 versao 3 de "OfflinePlayer:<nome>"), como
# quatro ints do NBT.
uuid_offline() {
  local h b i out=
  h=$(printf %s "OfflinePlayer:$1" | { md5sum 2>/dev/null || md5; } | cut -c1-32)
  b=$(printf %02x $(( (16#${h:12:2} & 0x0f) | 0x30 ))); h=${h:0:12}$b${h:14}
  b=$(printf %02x $(( (16#${h:16:2} & 0x3f) | 0x80 ))); h=${h:0:16}$b${h:18}
  for i in 0 8 16 24; do
    b=$((16#${h:$i:8})); [ "$b" -gt 2147483647 ] && b=$((b - 4294967296))
    out=$out${out:+,}$b
  done
  echo "$out"
}
ALDEAO="{NoAI:1b,VillagerData:{profession:\"minecraft:farmer\",level:1,type:\"minecraft:plains\"},\
Offers:{Recipes:[{buy:{id:\"minecraft:emerald\",count:20},sell:{id:\"minecraft:bread\",count:1},maxUses:12,priceMultiplier:0.05f}]},\
Gossips:[{Type:\"major_positive\",Target:[I;$(uuid_offline Curador)],Value:20}]}"

# preco <true|false>: liga o servidor com a opcao, o Outro abre as trocas; o que ele paga vai em PAGA.
preco() {
  CONFIG="shared_villager_discounts = $1" servidor
  bot Outro "wait 5; interact type=143; wait 3; quit"   # 143 = aldeao no 26.3
  c "tp Outro 0.5 120 0.5"; c "fill -3 119 -3 3 119 3 minecraft:stone"; c "fill -3 120 -3 3 122 3 minecraft:air"
  c "summon minecraft:villager 1.5 120 0.5 $ALDEAO"
  sleep 8
  PAGA=$(grep -m1 '^TRADE 0 ' "$W/Outro.log" | sed 's/.*pays=\([0-9]*\).*/\1/')
  echo stop >&3
  for _ in $(seq 30); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
}
preco true; LIGADO=$PAGA; preco false; DESLIGADO=$PAGA
echo "  o Outro paga: $LIGADO esmeraldas com a opcao, $DESLIGADO sem"
confere "com a opcao o Outro tem o desconto do Curador (15)" test "$LIGADO" = 15
confere "sem a opcao o Outro paga o preco cheio (20)" test "$DESLIGADO" = 20
fim
