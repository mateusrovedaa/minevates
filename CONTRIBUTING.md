# Como contribuir com o Minevates

Valeu por querer ajudar! Aqui está o que você precisa para mexer no servidor sem
quebrar nada.

## Como o trabalho anda

1. **Escolha uma issue.** As ideias, bugs e melhorias estão nas
   [issues](https://github.com/mateusrovedaa/minevates/issues). As marcadas com
   `boa-primeira-issue` são as melhores para começar. Comente na issue que vai
   pegá-la, para ninguém fazer o mesmo trabalho.
2. **Abra uma branch** a partir da `main`: `git switch -c fix/cama-ocupada`.
3. **Faça a mudança e teste** (veja abaixo). Mudança de comportamento no jogo
   pede um teste com bots.
4. **Abra um pull request** para a `main`, explicando o que muda para quem joga
   e como você testou. Ligue à issue com `Closes #123`.
5. **Revisão.** A `main` é protegida: nada entra sem PR aprovado.
6. **Deploy.** É automático: toda terça e quinta, às 6h, o que entrou na `main`
   vai para o servidor (`.github/workflows/deploy.yml`). O servidor avisa no jogo
   10, 5 e 1 minuto antes, reinicia e, se não voltar, desfaz sozinho. Você não
   precisa de acesso ao painel.
7. **Changelog.** Mudou algo para quem joga? No `site/index.html`, em Novidades,
   ponha um item no bloco `<summary>Próxima atualização ...` (crie o bloco se não
   houver), escrito para o jogador, com o número da issue e o seu nome. No deploy,
   esse bloco vira o da data e é postado no canal #changelog do Discord.

**Agradecimento.** No seu primeiro PR aceito, você ganha no jogo uma cabeça com a sua
skin, que não está à venda na loja. É uma por pessoa, entregue pela staff: diga o seu
nick no PR.

Não tem issue para o que você quer fazer? Abra uma antes, com o modelo de
sugestão ou de bug. Recurso novo só deve ser programado depois que a issue
ganhar o rótulo `aprovada`; correção de bug não precisa esperar. Assim você não
perde trabalho. O que faz sentido para o servidor está em
[docs/principios.md](docs/principios.md).

Issues e PRs novos passam por uma triagem assistida por IA, que põe os rótulos
e questiona o que precisar. Os rótulos de status dizem em que pé cada um está:
`precisa-debate` (a ideia precisa de conversa), `aguardando-autor` (há perguntas
ou ajustes para você), `decisao` (só a administração decide) e
`pronto-para-revisao`. O CI também confere se o PR está ligado a uma issue
(`Closes #N` ou `Refs #N`) e se os `.sh` estão com quebra de linha LF.

Quando o PR é aberto (ou sai de rascunho), o CodeRabbit comenta o código linha a linha, em português.
Responda a ele no próprio comentário (`@coderabbitai` + sua pergunta) ou explique por
que o ponto não vale; quem decide o que precisa mudar é a staff. Ele não revisa de novo
a cada push: depois de ajustar, comente `@coderabbitai review` no PR.

## O que tem em cada pasta

| Pasta | O que é |
|---|---|
| `plugins/` | Código dos plugins (Rust → WebAssembly). Coleção pumpkin-plugins 0.10.1 da MCSV (MIT) com as nossas mudanças, mais os nossos `eventos` e `oldpvp`. |
| `plugins-patch/` | Os `.wasm` que estão no servidor e o `LEIA-ANTES-DE-ATUALIZAR.md` (o que mudamos em cada plugin). |
| `pumpkin-patch/` | Patches que aplicamos no Pumpkin (o servidor em si) e como gerar o binário. |
| `server/` | Cópia da configuração do servidor, nos mesmos caminhos do painel. |
| `tests/bots/` | Testes de laboratório: um servidor local de verdade com bots ([README](tests/bots/README.md)). |
| `docs/` | Planejamento: economia, eventos, arena, guerra de clãs, Discord, loja. |
| `tools/` | Scripts da administração (painel, backup). Precisam da chave do painel, que não fica no repositório. |

## Preparar a máquina

Precisa de [Rust](https://rustup.rs) (stable) e do alvo WebAssembly:

    rustup target add wasm32-wasip2

### Compilar e testar um plugin

    cd plugins
    cargo test -p basics                                    # testes de unidade
    cargo build --release --target wasm32-wasip2 -p basics  # gera target/wasm32-wasip2/release/basics.wasm

O CI roda `cargo test --workspace` em todo PR.

### Servidor local para testar no jogo ou com bots

Os testes com bots precisam de um binário do Pumpkin para a sua máquina, com os
nossos patches:

    git clone https://github.com/Pumpkin-MC/Pumpkin && cd Pumpkin
    git checkout -b minevates 5a392a8e4
    git am ../minevates/pumpkin-patch/*.patch
    cargo build --release -p pumpkin        # target/release/pumpkin (demora uns 20 min na primeira vez)

Depois:

    cd minevates/plugins && cargo build --release -p mcbot
    PUMPKIN_BIN=/caminho/para/Pumpkin/target/release/pumpkin tests/bots/neve.sh

Para entrar com o seu cliente no servidor de laboratório, copie `server/pumpkin.toml`
para uma pasta vazia, troque `online_mode` para `false`, ponha os `.wasm` em
`plugins/` e rode o binário ali. Versão do cliente: **Minecraft Java 26.3**.

## Regras do código

- **Marque toda mudança em código de terceiros** (plugins da coleção, patches do
  Pumpkin) com um comentário `// MINEVATES PATCH: <por quê>`. Assim dá para
  atualizar a coleção sem perder nada. Em correção de bug do Pumpkin, diga qual
  método do jogo oficial você seguiu.
- **Mudou um plugin? Diga no `plugins-patch/LEIA-ANTES-DE-ATUALIZAR.md`** o que
  mudou e por quê.
- **Mensagens para os jogadores em português**, no estilo das que já existem
  (códigos de cor `&a`, `&c`...).
- **Opção nova vai para a configuração** com um valor padrão que não muda nada
  para quem já usa, e é documentada no arquivo de config do `server/`.
- **Mudança pequena.** Um PR por assunto. Não reformate arquivos inteiros.
- **Commits** no estilo do histórico: `feat(loja): ...`, `fix(servidor): ...`,
  `docs: ...`, `chore: ...`, em português.

## Nunca coloque no repositório

- Chaves e tokens (chave da API do painel, webhooks do Discord, tokens de bot).
  O `.gitignore` já barra os nomes comuns; confira o `git diff` antes do commit.
- Dados de jogadores: IP, senhas, `accounts.json`, `players/*.json`, mundo,
  logs.
- Binários grandes, fora os `.wasm` de `plugins-patch/` que estão no servidor.

## Bugs do Pumpkin

Se o bug é do Pumpkin e não dos plugins, o patch vai em `pumpkin-patch/`
(`git format-patch`), com teste com bots mostrando o antes e o depois. Correções
que servem para qualquer servidor podem virar PR no Pumpkin oficial; combine
isso na issue antes.

## Dúvidas

Pergunte na issue ou no Discord do servidor.
