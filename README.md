# Minevates

Servidor de Minecraft for fun do DATI (dati.dev.br), com apoio da End Hosting.
Roda Pumpkin 0.2.2 com patches nossos (Minecraft Java 26.3) no painel da End Hosting, não neste
repositório: aqui ficam a configuração e o código dos plugins, para versionar e
reconstruir.

- `server/`: cópia da configuração do servidor, nos mesmos caminhos do painel.
  `server/plugins/PLUGINS.txt` lista os plugins instalados e seus sha256.
- `plugins/`: código-fonte da coleção de plugins (pumpkin-plugins 0.10.1, MIT)
  com as nossas alterações e o nosso `oldpvp`. Compile um plugin com
  `cd plugins && cargo build --release --target wasm32-wasip3 -p <plugin>`.
- `plugins-patch/`: os `.wasm` compilados que estão no servidor e o aviso
  `LEIA-ANTES-DE-ATUALIZAR.md` (o que mudamos e como atualizar).
- `logo/`: logo e ícone, gerados por `logo/gen.py`.
- `site/`: o guia do servidor publicado em dati.dev.br/minevates. Mudou algo para os jogadores? Atualize aqui também (texto e a seção Novidades); o Jefferson espelha no site do DATI.
- `pumpkin-patch/`: os patches que aplicamos no Pumpkin (correções de bugs do
  servidor) e como gerar o binário.
- `tests/bots/`: testes de laboratório com um servidor local e bots
  ([como usar](tests/bots/README.md)).
- `docs/`: planejamento (economia, loja, eventos, arena, guerra de clãs, Discord).
- `tools/`: scripts da administração (deploy pelo painel, backup).

## Contribuir

Quer ajudar? Leia o [CONTRIBUTING.md](CONTRIBUTING.md) e escolha uma
[issue](https://github.com/mateusrovedaa/minevates/issues). Ideias e bugs novos
também viram issue. Toda mudança entra por pull request revisado, e só a
administração sobe as coisas no servidor.

## O que não está aqui

Mundo, logs, contas de login (`accounts.json`, com hashes de senha), dados de
jogadores, terrenos, clans, túmulos, registro de blocos, `data/` do Pumpkin
(chave de identidade, ops, cache de usuários) e o binário `pumpkin`. Isso é
estado do jogo ou segredo; a cópia fica nos backups diários do painel.

## Atualizar esta cópia

A configuração vale a do painel. Depois de mudar algo lá, traga de novo os
arquivos de `server/` e faça commit.
