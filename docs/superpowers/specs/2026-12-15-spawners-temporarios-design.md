# Spawners temporários na loja (issue #47)

Status: aprovado pelo Rafael em 15/12/2026. Falta combinar com o Mateus, porque muda uma decisão do `docs/loja-debate.md`.

## Por quê

Dar um destino recorrente aos pilas e incentivar farms e clans, sem spawners permanentes.

## Objetivos

- Comprar um spawner de 15, 30, 45 ou 60 minutos, com preço por classe e duração.
- Só quem já matou o mob o bastante pode comprar, e **toda compra é paga em pilas**.
- Administração ajusta mobs, preços, abates, ritmo e limites em um arquivo de config.

## Fora do escopo

- Spawner permanente, pausa, reinício do tempo, prorrogação e reembolso por desistência.
- Bosses (Wither, Dragão, Warden, Elder Guardian).
- Mudança no que o `/sell` compra ou nos limites diários.

## O que seria fracasso

- Spawner que fica no mundo depois do tempo, ou item duplicado.
- Jogador que paga e fica sem o spawner por reinício, queda ou explosão.
- Farm que inunda o servidor de totens, cascos ou ferro, ou que pesa no tick.

## Abordagens consideradas

- **A. Plugin novo com o bloco de spawner do jogo (escolhida pelo Rafael).** Usa as regras do jogo e pode ser desligado sem afetar a loja. Risco: algum mob pode não nascer bem.
- **B. Plugin novo que cria os mobs sozinho.** Mais controle, mas refaz regras que o jogo já tem.
- **C. Dentro do `basics`.** Mais integrado, mas aumenta o risco de um plugin de que tudo depende.

## Como funciona para o jogador

1. Abre `/spawners`, ou o botão na `/shop`. O menu mostra classe, preço e, se bloqueado, `abates: 12/50`.
2. Escolhe o mob e a duração. O preço é debitado e o item vai para o inventário. Sem espaço ou sem saldo, nada é cobrado.
3. O tempo começa quando coloca o bloco. O texto acima mostra mob, dono e tempo restante.
4. Com 1 minuto restante, o dono recebe um aviso. No fim, o bloco e o texto somem. Os mobs que já nasceram ficam.

Abates feitos antes desta mudança contam: vêm da estatística do jogo, que já é guardada por jogador e por mob.

## Regras

- O item é pessoal: só quem comprou coloca. Sem isso, um jogador desbloqueado compraria para os outros. Qualquer um pode usar a farm.
- Limite: 1 spawner ativo por jogador e 3 por clan.
- Valem as proteções de terrenos e regiões: se o jogador não pode construir ali, não coloca e não perde o item.
- O tempo corre com o dono offline ou longe, mas não com o servidor desligado. Como no jogo, só nascem mobs com alguém a até 16 blocos.
- Só o dono quebra o spawner, e precisa repetir em 10 segundos para confirmar. Não há reembolso, XP nem item de volta.
- Se uma explosão destruir o bloco (o próprio spawner de creeper causa isso), o plugin o recoloca enquanto houver tempo.
- Cada item tem um código único que só pode ser usado uma vez, para impedir cópias.

## Valores iniciais (todos na config)

O mais barato custa 500 pilas, por decisão do Rafael; os demais seguem a mesma proporção. Referência: cerca de 240 pilas por dia só jogando, e até uns 800 vendendo também o limite diário de diamante e ouro.

| Classe | Mobs | Abates | 15 min | 30 min | 45 min | 60 min | Ritmo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Comum | Zombie, Skeleton, Spider, Cow, Pig, Chicken | 50 | 500 | 950 | 1350 | 1700 | 4 mobs a cada 10 a 40 s (o do jogo) |
| Raro | Enderman, Guardian, Magma Cube, Phantom | 40 | 1000 | 1900 | 2700 | 3400 | 3 a cada 15 a 45 s |
| Épico | Creeper, Blaze, Ghast, Witch, Slime | 30 | 1750 | 3325 | 4725 | 5950 | 2 a cada 15 a 45 s |
| Mítico | Iron Golem, Breeze, Drowned | 20 | 2500 | 4750 | 6750 | 8500 | 1 a cada 20 a 40 s |
| Lendário | Shulker, Evoker, Wither Skeleton | 10 | 4000 | 7600 | 10800 | 13600 | 1 a cada 30 a 60 s |

O ritmo diminui nas classes altas de propósito. No ritmo do jogo, um spawner faz até uns 570 mobs por hora, o que daria centenas de totens ou cascos. No ritmo Lendário são até uns 80 por hora. O **Evoker** tem ritmo próprio, 1 a cada 2 a 4 minutos (até uns 20 por hora), porque sempre dropa um totem.

## Construção

- Plugin `plugins/spawners`. Regras puras e testadas em `lib.rs` e módulos; ligação com o Pumpkin em `plugin.rs`.
- Dinheiro: mensagem `withdraw` ao `basics`. Se a entrega falhar, `deposit` devolve. Clan: mensagem ao `clans`.
- Bloco: depois de colocado, um comando do console define mob e ritmo. **Primeiro passo da construção: provar isso com bots, nas três dimensões, e testar cada mob.** Mob que não nascer bem sai da lista inicial. Se o comando não servir, parar e voltar a esta decisão antes de criar um patch no Pumpkin.
- Estado em `plugins/data/spawners/`: spawners ativos, tempo restante e códigos usados, gravados nas mudanças e periodicamente. Depois de uma queda, o tempo volta ao último valor gravado.
- Chunk descarregado no fim do tempo: a remoção fica pendente até ele carregar.
- Sem `basics`, a compra é recusada. Nada de `unwrap` em dados de jogador ou config.
- `/shop`: um item em `shop.toml` com `command`, como os da categoria Vantagens. O clique roda um comando do plugin pelo console, que abre o menu para `{player}`. O `basics` não muda.

## Testes

- Unidade: preço, desbloqueio, limites, tempo, confirmação de quebra, código repetido, config inválida.
- Bots: compra e cobrança; recusa sem abates e sem saldo; mob certo nascendo; fim do tempo; reinício no meio; explosão; terreno alheio; quebra por outro jogador.

## Entrega

`.wasm` em `plugins-patch/`, sha256 em `PLUGINS.txt` e no `LEIA-ANTES-DE-ATUALIZAR.md`, permissões em `server/pumpkin.toml`, config comentada em `server/plugins/data/spawners/`, `docs/loja-debate.md` atualizado e guia com Novidades em `site/index.html`.

## Fica com quem constrói

Estrutura interna, desenho exato do menu, textos das mensagens e intervalo de gravação.

## Decidido durante a implementação

- O menu tem um botão que entrega de novo os spawners pagos e não usados (espera de 30 s). O código de cada item só vale uma vez.
- Depois que o bloco sai, o lugar fica vigiado por 15 minutos, e todos são conferidos de novo quando o servidor liga: uma queda podia trazer o spawner de volta do disco, para sempre.
- A compra é gravada antes da cobrança, e o uso do item antes de o bloco aparecer. Se o servidor cair no meio, a compra interrompida espera a administração, que confere o saldo e decide com `/spawners compra <código> <vale|cancela>`: o saldo sozinho não prova nada, porque pode ter mudado por outro motivo. O estado tem uma cópia, sempre do último estado confirmado.
- O plugin cancela o pistão que moveria um spawner, pelas regras do servidor: um slime sem ligação com ele não conta, e ao recolher só o pistão grudento puxa.
- Os botões do menu ficam na última linha, que nunca tem mobs: um clique repetido no mob não compra sem querer.
- O clan é identificado pela tag, sem a estrela do campeão, porque dois clans podem ter o mesmo nome.
- O plugin confere se o bloco recebeu o mob e o ritmo exatos antes de avisar "Spawner ligado". Se falhar 10 vezes seguidas, avisa o dono e o log e passa a tentar uma vez por minuto. Com o dono fora do jogo, o aviso espera ele voltar. Os avisos ficam no arquivo do estado e atravessam um reinício; o de falha vale mesmo depois do fim do tempo.
- Limite conhecido: o `basics` confirma a cobrança mesmo quando não consegue gravar o saldo. Vale para toda a loja e não muda aqui.
- Para quebrar, o dono solta o botão, espera 4 segundos e quebra de novo.
- O limite do clan usa o clan atual de cada dono, conferido a cada colocação. Quem sai do clan, coloca e volta ainda passa do limite.
- O menu e o item dizem o que o mob precisa para nascer (escuro, grama e luz, água).
