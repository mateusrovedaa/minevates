# Princípios do Minevates

O que o servidor é, o que não é, e como decidimos se uma ideia ou um PR faz sentido.
Vale para quem contribui e para a triagem automática: quando uma issue ou um PR é
questionado, o comentário cita o princípio daqui.

## O que é o Minevates

Um servidor de Minecraft de sobrevivência para os alunos do DATI, com poucos jogadores
ao mesmo tempo. Roda Pumpkin (não o servidor oficial) com patches nossos, então parte do
jogo ainda falta ou funciona diferente. Quem administra e decide é a staff: a administração e os revisores do repositório.

## Princípios de jogo

1. **Sobrevivência.** Ninguém ganha poderes: sem modo criativo, voo ou invencibilidade
   para jogador, nem em evento ou guerra. Comandos de conveniência (`/home`, `/rtp`,
   `/warp`) existem, mas não substituem jogar.
2. **O jogo original primeiro.** O Pumpkin deve se comportar como o Minecraft oficial.
   Correção que aproxima do jogo original é bem-vinda. Mudança que se afasta dele precisa
   de motivo, e fica atrás de uma chave de configuração, desligada por padrão.
3. **Progresso não se compra.** A loja vende construção, estética e conveniência. Nada
   que pule exploração, chefes ou o começo de farms (elytra, shulker, netherite,
   livros fortes). Detalhes em [loja-debate.md](loja-debate.md).
4. **A economia não pode inflar.** Toda nova entrada de pilas (prêmio, venda, recompensa)
   precisa de uma saída equivalente, e de um jeito de medir. Ver [economia.md](economia.md).
5. **Sem lag.** O servidor é pequeno. Desconfie de código que roda a cada tick para
   tudo, que procura em áreas grandes ou que guarda coisas sem limite. Quem diz que algo
   melhora o desempenho mostra a medição, antes e depois.
6. **Poucos jogadores.** Um evento por vez, e nada que só funcione com muita gente on.
   Recurso que divide os jogadores (mais um mundo, mais um modo) precisa de bom motivo.
7. **Seguro para todos.** Terreno, baú e item de um jogador são dele. Nada pode abrir
   brecha para dupe, perda de item ou para um jogador travar o servidor ou bloquear áreas
   de todos (spawn, portais, a ilha principal do End).

## Princípios de contribuição

1. **Ideia antes de código.** Recurso novo começa numa issue de sugestão e só deve
   ser programado depois do rótulo `aprovada`. Correção de bug não precisa de aprovação.
2. **Um assunto por PR.** Correção e recurso vão em PRs separados, para a correção
   não esperar o debate do recurso.
3. **Testado.** Mudança de comportamento no jogo vem com teste com bots que falha
   antes e passa depois (`tests/bots/`). Código de terceiros mudado leva
   `// MINEVATES PATCH: ...`.
4. **Reversível.** Se der problema, precisamos voltar o binário ou o plugin anterior
   sem perder nada. Dado novo salvo no mundo ou no jogador, que a versão anterior não
   entende, precisa de um plano de volta escrito no PR.
5. **Sem dados sensíveis.** Nada de chave, webhook, IP ou dado de jogador no
   repositório, nas issues ou nos PRs.

## O que é decisão da staff

Recebe o rótulo `decisao` e espera:

- preço, prêmio ou qualquer coisa que mexa na entrada e saída de pilas;
- recurso pago ou vantagem que se compra;
- mudança de regra do servidor ou do que é permitido (PvP, terreno, clans);
- mudança que todos sentem no jogo, mesmo com chave de configuração;
- desligar ou afrouxar uma proteção;
- reset, mundo novo, plugin novo.

## Decisões já tomadas

Para não reabrir o mesmo debate. Só a staff acrescenta itens aqui.

- 15/12/2026: Terreno no Nether e no End fica para depois, talvez como recurso pago
  (PR #65).
- 15/12/2026: agrupar itens no chão só entra com medição de lag e testes com bots
  (PR #62).
