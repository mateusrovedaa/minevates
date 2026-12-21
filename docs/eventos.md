# Eventos do Minevates: desenho

Rascunho do sistema de eventos. Nada aqui está implementado; serve para decidir antes de escrever código.

## Objetivos

- Ter coisa acontecendo no servidor sem depender de um admin online.
- Variedade: o mesmo evento não pode aparecer toda hora.
- Funcionar com poucos jogadores (3 a 10 online é o normal).
- Ser justo e difícil de explorar (sem farm de colocar e quebrar bloco, sem conta alternativa ganhando).
- Avisar no Discord o que é planejado, para trazer gente para o servidor no horário.

## Três tipos de evento

| Tipo | Duração | Aviso | Exemplo |
|---|---|---|---|
| Relâmpago (aleatório) | 3 a 15 min | só no jogo, na hora | corrida do chat, baú perdido |
| Agendado | 30 a 60 min | Discord e jogo, com antecedência | drop em dobro, caça ao tesouro |
| Semanal | 1 a 2 h | Discord com dias de antecedência + evento do Discord | arena, spleef, guerra de clãs |

## Arquitetura

Um plugin nosso, `eventos` (Rust, wasm, como o `oldpvp`). O `scripts` não serve como base: não faz HTTP (sem Discord) e não tem os eventos de pesca, placa e região. A API do Pumpkin 0.2.2 tem tudo o que é preciso: quebra de bloco, pesca, clique, movimento, morte de jogador, morte de entidade (sem dizer quem matou), texto de placa, inventário de baú, boss bar, placar, criação de entidades e `get-top-block-y` para achar o chão.

Partes do plugin:

1. **Agenda**: lê `agenda.toml` com os eventos agendados e semanais (dia da semana, hora, fuso -3) e dispara os avisos e o início.
2. **Sorteador**: escolhe os eventos relâmpago (ver abaixo).
3. **Eventos**: cada tipo é um módulo com o mesmo formato: preparar, começar, reagir aos eventos do jogo, terminar e devolver o resultado (vencedores). Um evento novo é um módulo novo, o resto não muda.
4. **Placar e HUD**: boss bar com o nome do evento e o tempo restante; placar lateral com o top 3 nos eventos de pontuação.
5. **Prêmios**: entrega via comandos de console (`eco give` do basics para pilas, `give` para itens), com tabela por porte do evento.
6. **Avisos**: broadcast e título no jogo; webhook no Discord.
7. **Estado**: evento em andamento, histórico recente e vencedores em `plugins/data/eventos/estado.toml`, para sobreviver a um reinício.
8. **Comandos**: `/evento` (jogador: o que está rolando e a agenda), `/evento entrar|sair` (inscrição), admin `/evento iniciar|parar|pular|testar <tipo>|recarregar`. `testar` roda só para o admin, sem anúncio nem prêmio, para testar no servidor de produção.

Só um evento por vez, para não dividir os poucos jogadores. Um agendado tem prioridade: o sorteador não começa nada a menos de 30 min dele.

## Variedade: como o sorteador evita repetição

- **Saco embaralhado**: os eventos relâmpago ativos vão num "baralho" embaralhado; tira-se um por vez até acabar, aí embaralha de novo. Todo evento aparece antes de algum repetir, e a ordem muda a cada volta. Na virada, o último de uma volta não pode ser o primeiro da próxima.
- **Pesos**: um evento pode valer por 2 cartas no baralho (aparece duas vezes por volta) ou ficar fora do sorteio. Dentro da volta, o mesmo evento só sai duas vezes seguidas se não sobrar outra carta.
- **Condições por evento**: mínimo de jogadores online (corrida do chat com 2, arena com 4), horário (estrela cadente só à noite), lugar (baú perdido precisa de área livre).
- **Intervalo aleatório**: o próximo relâmpago vem entre 40 e 90 min depois do último (configurável), para não dar para prever.
- **Variantes dentro do evento**: cada evento sorteia seus parâmetros: qual minério, qual peixe, qual palavra, qual charada, onde fica o baú. O mesmo evento parece outro.
- **Sem jogadores, sem evento**: abaixo do mínimo, o sorteador espera e não gasta a carta.

## Catálogo

Coluna "Base" diz de que parte da API o evento depende. "A testar" marca o que precisa de prova no servidor antes.

### Relâmpago (aleatórios)

| Evento | Como funciona | Base |
|---|---|---|
| Corrida do chat | Aparece uma palavra embaralhada, uma conta ou uma pergunta (sobre o servidor, o DATI, informática). O primeiro a acertar no chat ganha | chat |
| Pescaria relâmpago | 5 min: quem pescar mais peixes ganha; variante: o primeiro a pescar o peixe sorteado | pesca |
| Febre do minério | Sorteia um minério; quem quebrar mais em 10 min ganha | quebra de bloco |
| Drop em dobro relâmpago | 10 min de minério dando +1 | quebra de bloco |
| Baú perdido | Um baú aparece em ponto aleatório do chão, dentro de um raio do spawn e fora de claims. As pistas apertam com o tempo: quadrante, coordenada aproximada, coordenada exata. Quem abrir primeiro fica com o conteúdo | `get-top-block-y`, baú |
| Primeiro a chegar | Anuncia uma coordenada; o primeiro a pisar lá ganha | movimento |
| Encomenda | Sorteia um pedido (ex.: 16 abóboras, 1 bolo). O primeiro a fazer `/evento entregar` com o item na mão ganha (o item é consumido) | inventário |
| Estrela cadente | À noite, partículas e som num ponto; cai um pequeno "meteorito" de blocos com minérios dentro. Quem chegar minera | blocos, partículas |
| Capivara fugitiva | Uma capivara (mob nomeado) aparece num lugar; quem achar e clicar nela ganha | criação de entidade, clique em entidade; a testar |

### Agendados

| Evento | Como funciona | Base |
|---|---|---|
| Drop em dobro | 1 h de minério dando +1 | quebra de bloco |
| Caça ao tesouro com charada | Um baú escondido num ponto sorteado de uma lista curada; placas espalhadas com uma charada em etapas (cada placa leva à próxima). O primeiro a abrir ganha; no fim o plugin limpa baú e placas | texto de placa, baú |
| Campeonato de pesca ou mineração | 30 min com placar ao vivo; top 3 premiado | pesca, quebra |
| Corrida (parkour) | Pista construída com pontos de controle; tempo de cada um; melhor tempo ganha | movimento |
| Concurso de construção | Cada inscrito recebe um lote (região); no fim, voto com `/evento votar` (não vale votar em si) | regiões; a testar |

### Semanais

| Evento | Como funciona | Base |
|---|---|---|
| Arena PvP | Inscrição, contagem, teleporte para os pontos de início, kit igual para todos, morte elimina, último vivo ganha. Variantes: todos contra todos, 1x1 eliminatório | morte de jogador, teleporte, `oldpvp` |
| Spleef | Piso de neve sobre lava ou água; quem cair sai. A arena se refaz sozinha (`clone` de uma cópia guardada) | quebra de bloco, movimento |
| Guerra de clãs | Arena por equipes usando os clãs do plugin `clans` | clans; a testar |
| Chefe | Um chefe do plugin `mobs` no spawn; prêmio para todos na região quando ele morre (o Pumpkin não diz quem acertou o golpe) | `mobs` (a instalar) |

A arena e o spleef pedem uma construção própria, numa região com PvP ligado só ali e com o `graves` desligado nela (o kit some, ninguém perde equipamento).

## Prêmios

- Por porte: relâmpago pequeno (ex.: 20 a 50 pilas), agendado médio, semanal grande (pilas + item ou título).
- Prêmio de participação pequeno nos agendados e semanais, para valer a pena ir mesmo sem ganhar.
- Itens sorteados de uma lista por porte, para o prêmio também variar.
- Valores calibrados com a economia atual (50 pilas na primeira hora, 10 a cada 30 min).

## Discord

- Webhook num canal `#eventos`. A URL é segredo: fica só em `plugins/data/eventos/config.toml` no painel, nunca no repositório.
- Agendados e semanais: aviso 24 h antes, 1 h antes, 10 min antes, no começo e no fim com os vencedores.
- Toda segunda (configurável): a agenda da semana numa mensagem.
- Relâmpago: opcional, só "começou" e "terminou" (para quem está fora ver que o servidor está ativo).
- Para os semanais, criar também um evento agendado nativo do Discord (manual), que notifica quem marcou "interessado".

## Regras contra abuso

- Drop em dobro e febre do minério: só minérios e sem toque de seda (um minério colocado só existe se foi minerado com toque de seda).
- Contas alternativas (o servidor é offline-mode, criar conta é fácil): a ideia é contar o mesmo IP como um jogador só nos prêmios, mas a API do Pumpkin não dá o IP do jogador. A testar: ver se o plugin `login` guarda o IP de cada conta.
- Jogador AFK não pontua.
- Limite de vitórias em relâmpago por pessoa por dia (ex.: 3), para dividir os prêmios.
- Admin participa, mas não recebe prêmio (configurável).

## Configuração (esboço)

```toml
# plugins/data/eventos/config.toml
discord-webhook = ""          # segredo, preencher no painel
relampago-intervalo-min = [40, 90]
relampago-sem-antes-de-agendado-min = 30
vitorias-relampago-por-dia = 3

[relampago.corrida-chat]
peso = 2
min-jogadores = 2

[relampago.bau-perdido]
peso = 1
min-jogadores = 3
raio = 300
```

```toml
# plugins/data/eventos/agenda.toml
[[evento]]
tipo = "drop-duplo"
dia = "sexta"
hora = "20:00"
duracao-min = 60

[[evento]]
tipo = "arena"
dia = "sabado"
hora = "19:00"
```

## Temporada de Natal e Ano Novo

Liga sozinha entre `inicio` e `fim` (`[natal]` no `config.toml`, padrão de 23/12 a 1/1) e
desliga sozinha depois, tirando tudo do spawn. É um Natal de verão: tempo aberto (sem
chuva) e, para lembrar o Natal do hemisfério norte, neve só em alguns cantinhos.

- Pinheiros enfeitados, presentes (caixas coloridas) e neve no chão, só onde havia ar: o
  plugin nunca cobre o que alguém construiu, e guarda o que pôs (`natal.json`) para tirar no
  fim só o que ainda é dele. Monta e desmonta com alguém a menos de 64 blocos do spawn há 5 s,
  para os chunks estarem carregados.
- Cada presente dá um item com nome daqui (Panetone, Peru da ceia, Rabanada, Uvas da virada...)
  uma vez para cada jogador. Só itens, nada de pilas (princípio 4). A caixa não abre nem
  quebra. `/evento natal` mostra quantos você achou e o placar.
- Bonecos de neve parados, com nome, invulneráveis. A cada 5 minutos o plugin põe de volta o que
  faltar (um boneco invocado antes de o chunk carregar se perde).
- Neve caindo (partículas) nos cantinhos, só com alguém a até 40 blocos.
- Pisca-pisca: velas coloridas a cada 2 blocos nos trechos de `pisca` (em cima do muro),
  em pares da mesma cor que trocam a acesa a cada 2 s. A troca vai pela API, sem linha no log;
  medido no spawn com 116 velas, o tick não mudou.
- Papai Noel (`noel`): um aldeão parado, invulnerável. Clicando, cada jogador ganha um item de
  `presente-itens` por dia; a tela de troca não abre.
- Corrida do chat com palavras e perguntas de Natal (`palavras` e `perguntas` de `[natal]`; as
  contas continuam), e o Baú perdido vira "Presente perdido", numa caixa vermelha.
- Sete ondas: nos primeiros `ondas-min` minutos de 1/1 (padrão 10), quem entrar na água 7
  vezes ganha a `sorte` (um pé de coelho com nome), uma vez por jogador.
- Virada: contagem de 10 s na tela em 31/12 e, no primeiro minuto de 25/12 e de 1/1, título,
  aviso no chat e no Discord e um minuto de fogos sobre a fonte do spawn.
- Admin: `/evento natal montar|desmontar|fogos|ondas|mapa [raio]` (`fogos` e `ondas` testam
  por 10 s e 60 s) e `/evento natal marcar
  <arvore|presente|golem|noel|neve [raio]|fogos>` / `desmarcar` no lugar onde está (grava o
  `config.toml` e remonta). `mapa` grava em `natal-mapa.txt` o bloco do topo de cada coluna em
  volta do spawn, para escolher os lugares.

## Testes

- Testes de unidade (cargo test) para o que é lógica pura: sorteador, agenda e fuso, cálculo de vencedores, charadas.
- `/evento testar <tipo>` no servidor, só para o admin, antes de ligar cada evento novo.
- Cada evento entra desligado e é ligado na config depois de testado.

## Fases

1. Base: agenda, sorteador, avisos (jogo + Discord), HUD, prêmios, comandos, e três eventos simples para validar: corrida do chat, febre do minério, drop em dobro.
2. Mais relâmpagos: pescaria, baú perdido, encomenda, primeiro a chegar, estrela cadente. Feita em 12/12/2026: os cinco instalados fora do sorteio (`sorteio = false`) até serem testados no servidor com `/evento testar`. Primeiro a chegar, encomenda, baú perdido e estrela cadente testados com bot; a pescaria não (bot não pesca). A estrela cadente desenha, a cada 4 s, um rastro no céu de cada jogador apontando para ela (partícula só chega a 512 blocos); a variante da pescaria "primeiro a pescar o peixe sorteado" ficou para depois.
3. Caça ao tesouro com charada (curadoria dos pontos e das charadas).
4. Arena e spleef: construção, depois automação.
5. Extras: concurso de construção, guerra de clãs, chefe, capivara fugitiva.

## Em aberto

- Horários em que o pessoal está online (define a agenda e a janela dos relâmpagos).
- Valores dos prêmios.
- Quais perguntas e charadas (dá para pedir ajuda ao pessoal do DATI).
- Onde construir a arena e o spleef.
- Raio do baú perdido e da estrela cadente.
