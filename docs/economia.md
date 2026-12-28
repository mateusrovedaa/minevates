# Economia do Minevates: onde os jogadores gastam pilas

Situação em 11/12/2026:

- Entrada de dinheiro:
  - saldo inicial de 100;
  - /daily, cerca de 300 por semana;
  - 10 pilas a cada 30 min de jogo e 50 na primeira hora;
  - /sell e a venda na /shop.
- Saída de dinheiro: só a compra na /shop.
- Venda para o servidor: diamante e ouro têm limite por dia (8 diamantes e 16 ouros). O preço de venda fica em cerca de 1/5 do de compra, de propósito.
- Ferramentas:
  - /preco muda preços e limites pelo jogo;
  - /eco corrige saldos.

## Próximos passos, do mais barato ao mais trabalhoso

### 1. Só configuração, sem reiniciar

- Criar clã pago: `create-cost` em `plugins/data/clans/config.toml`, hoje 0. Sugestão: 300 a 500.
- Warps pagos: `[warp-cost]` em `plugins/data/basics/config.toml`. Serve para warps de conveniência, como arena e área de eventos. O spawn continua grátis.
- Itens novos na /shop, com /preco: itens úteis e difíceis de conseguir que não quebrem a progressão. Exemplos: etiqueta de nome, sela, discos e blocos decorativos raros. Ficam de fora elytra e equipamento pronto.

### 2. Mercado dos jogadores (`market`, issue #16)

- Mercado entre jogadores, decidido em 23/12. Cobre as "lojas individuais" prometidas no grupo.
- Sem taxa e sem imposto sobre a venda: quem vende recebe tudo. As pilas saem da economia pelas **licenças** de 30 dias (5, 10 ou 15 anúncios no ar ao mesmo tempo; sem licença, 2), vendidas no `/shop`.
- Preço por unidade, com faixa por item (`[prices]` em `plugins/data/market/config.toml`) para ir regulando. Ponto de partida: o mínimo é o que o `/shop` paga pelo item e o máximo, o que ele cobra.
- Lotes de loja no spawn, mais VIP: issue #151, em debate.

### 3. Código novo, mais adiante

- Taxa de inscrição na arena semanal, com o prêmio vindo das inscrições. Entra na fase dos eventos semanais (docs/eventos.md).
- Tags e cor no nick compradas: um script que cobra e dá o rank. O `ranks.toml` já tem um grupo VIP.
- Comprar blocos de terreno: não agora. O claims dá 500 blocos por hora, até 50 mil.

## Medir

Uma vez por semana, somar os saldos de todos os jogadores, que ficam em `plugins/data/basics/players/*.json` no campo `balance`. Se o total só sobe, as saídas de dinheiro não estão dando conta.

Ordem sugerida: clã pago e market primeiro.
