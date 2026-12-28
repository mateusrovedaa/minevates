# Guerra de clãs na arena (semanal)

Rascunho de 11/12/2026. É o evento semanal previsto em docs/eventos.md.

## Ideia

Toda sexta-feira os clãs se enfrentam numa arena. Durante a semana, cada clã se inscreve pagando uma taxa tirada do caixa do clã. A soma das taxas vira o prêmio, dividido entre os primeiros colocados. Ninguém perde base nem construção.

## Decidido

- Arena fixa, com PvP ligado só dentro dela.
- Inscrição durante a semana, paga com o caixa do clã.
- Cada clã luta com a própria armadura e os próprios equipamentos. Nada de kit igual: o equipamento faz parte da disputa.
- Quem morre na arena perde os itens, que caem no chão como no jogo normal. Ali não aparece túmulo.
- Uma rodada só, com todos os clãs juntos. Acaba quando só sobrar um clã de pé.
- No máximo 6 membros de cada clã por guerra.
- O prêmio é o total das inscrições, dividido conforme o número de clãs inscritos.
- Inscrição começa em 200 pilas e sobe com o tempo. O valor fica configurável, para os admins ajustarem sem mexer no código.
- Quando há mais de 6 membros online, o líder escolhe quem luta.
- Não há mínimo de lutadores: um clã pode entrar com 2 contra 6, por conta e risco.
- O clã vencedor ganha prêmios extras além das pilas (quais, a definir).
- A arena será construída pela equipe.
- A luta é toda sexta às 22h. As inscrições vão até sexta às 20h e reabrem no sábado para a sexta seguinte.
- No mínimo 2 clãs para a guerra acontecer, sem máximo. Com só 1 inscrito, não há guerra e a taxa volta ao caixa no sábado.

## Proposta (a confirmar)

### Caixa do clã (mudança no plugin `clans`)

- `/clan caixa`: mostra o saldo.
- `/clan caixa depositar <valor>`: qualquer membro deposita.
- `/clan caixa sacar <valor>`: só o líder saca.
- O caixa também recebe os prêmios da guerra.

### Inscrição (módulo novo no `eventos`)

- `/guerra inscrever`: líder ou oficial inscreve o clã. A taxa sai do caixa.
- `/guerra inscritos`: mostra a lista de clãs inscritos.
- `/guerra sair`: desfaz a inscrição até 1 hora antes, com a taxa devolvida ao caixa.
- Avisos no Discord: inscrições abertas, lista de clãs inscritos e chamada no dia.

### Sexta à noite

1. Na hora marcada, até 6 membros online de cada clã inscrito são levados para a arena, cada clã para o seu ponto de início. Se houver mais de 6 online, o líder escolhe quem vai, por exemplo com `/guerra escalar <nick>` antes da hora, até 6 nomes. Sem escala feita, vão os 6 primeiros que estiverem online.
2. Contagem regressiva, depois luta. Morreu, sai da rodada e vai para a arquibancada.
3. Uma rodada só, valendo tudo, com todos os clãs juntos na arena. Acaba quando só restar gente de um clã: esse clã vence. Os outros clãs ficam classificados pela ordem em que caíram: o último a cair é o 2º, o anterior é o 3º.

### Itens na morte

Decidido: quem morre na arena perde tudo, como no Minecraft normal. Os itens caem no chão e podem ser pegos. A diferença é que na arena não aparece túmulo. O plugin `graves` tem a opção `sem-tumulo` com os cantos da arena, a preencher quando ela estiver pronta.

### Prêmio

| Clãs inscritos | 1º | 2º | 3º |
|---|---|---|---|
| 1 | sem guerra, a taxa volta ao caixa | | |
| 2 | 100% | – | – |
| 3 ou 4 | 65% | 35% | – |
| 5 ou mais | 55% | 30% | 15% |

Decidido em 14/12/2026: nada fica com o servidor, o pote todo é rateado entre os clãs. O prêmio vai para o caixa do clã.

### Regras contra abuso

- Só entra quem já era do clã antes das inscrições fecharem, para impedir que um clã traga reforço de última hora.
- Quem sai do jogo durante a luta conta como morto.
- Na arena não funcionam teleporte, `/back`, `/home` nem `/spawn`. O combat tag já bloqueia teleportes depois de golpes.
- Só jogadores no modo sobrevivência. O plugin força o modo e tira voo e god de quem luta.
- Durante a luta, flecha ou tridente de quem não luta não acerta os lutadores, e `/warp arena` fica bloqueado: espectador usa `/warp arquibancada`.

## Em aberto

1. Quais prêmios extras o vencedor ganha. Opções: tag de campeão da semana no nome até a próxima guerra, um item raro para cada lutador, um warp ou bandeira do clã no spawn.
2. Onde fica a arena. Ela precisa de pontos de início para até 6 clãs e de uma arquibancada para quem morre.

## Fases

1. Caixa do clã e inscrições com taxa, mais os avisos no Discord. Já movimenta a economia. **Pronta no código (plugin `clans`), falta subir no próximo reinício.** Enquanto a fase 3 não existe, a luta é conduzida pelos admins na arena, e o resultado é dado com `/guerra resultado <1º> [2º]`, que divide o prêmio nos caixas.

   Comandos:
   - `/clan caixa`, `/clan caixa depositar <valor>` e `/clan caixa sacar <valor>` (só o líder).
   - `/guerra`: data, vagas, inscritos e escalas.
   - `/guerra inscrever` e `/guerra sair`: líder ou oficial.
   - `/guerra escalar <nicks>`: só o líder.
   - `/guerra resultado <1º> [2º]` e `/guerra cancelar`: admin.
   - Semana sem resultado: as taxas voltam sozinhas ao caixa no sábado.
   - Clã desfeito: o caixa vai para o líder.
2. Construção da arena, com PvP só nela.
3. Luta automatizada: teleporte, contagem, eliminação, vencedor e prêmio.

## Luta automática (plugin `clans`, `arena.rs`)

Pronta no código, sobe no próximo reinício. Config em `[arena]` no config.toml do clans (`automatica = false` volta ao modo manual).

1. Sexta 21h55: os escalados online de cada clã inscrito vão para os nichos (sem escala, os membros online, até 6). A posição gira toda semana. Clã sem ninguém online fica de fora; se só um aparecer, vence por W.O.; se nenhum, a guerra é cancelada e as taxas voltam.
2. 22h: as grades abrem. Durante a luta, lutador só usa o chat (/g, /p, /cc, /chats, /msg, /r) e /guerra.
3. Morreu, deslogou ou saiu da arena: está fora. Clã sem ninguém de pé é eliminado.
4. Sobrou um clã (ou deu 30 min: vence quem tem mais gente de pé): resultado e prêmio nos caixas sozinhos, aviso no chat e no Discord. Os vencedores têm 60 s para o saque, depois vão ao spawn; grades fecham e a arena é limpa.
5. Sempre: quem não é admin nem lutador e aparece dentro da arena (tpa, pérola, home) vai para o spawn.

Prêmio além das pilas (14/12/2026): o clan vencedor fica com ★ dourada na tag do chat até a próxima guerra com resultado, e cada lutador dele recebe os itens de `guerra-premio-itens` (ex.: 1 maçã de Notch). Testado de ponta a ponta com bots em `tests/bots/guerra.sh`.

Admin: `/guerra comecar` (chama agora e abre em 30 s, para teste) e `/guerra parar`.
