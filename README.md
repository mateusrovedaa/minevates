<div align="center">

<img src="docs/img/banner.png" alt="Minevates: o servidor de Minecraft que os alunos programam" width="100%">

<br><br>

[![CI](https://github.com/mateusrovedaa/minevates/actions/workflows/ci.yml/badge.svg)](https://github.com/mateusrovedaa/minevates/actions/workflows/ci.yml)
[![Deploy](https://github.com/mateusrovedaa/minevates/actions/workflows/deploy.yml/badge.svg)](https://github.com/mateusrovedaa/minevates/actions/workflows/deploy.yml)
![Minecraft Java 26.3](https://img.shields.io/badge/Minecraft_Java-26.3-2F6BFF?labelColor=05070F)
![Pumpkin](https://img.shields.io/badge/Pumpkin-0.2.2_+_90_patches-6F9BFF?labelColor=05070F)
![Plugins](https://img.shields.io/badge/plugins-Rust_→_WebAssembly-1B3F9E?labelColor=05070F)
[![Boas primeiras issues](https://img.shields.io/github/issues/mateusrovedaa/minevates/boa-primeira-issue?label=boa%20primeira%20issue&color=FFB21F&labelColor=05070F)](https://github.com/mateusrovedaa/minevates/issues?q=is%3Aissue+is%3Aopen+label%3Aboa-primeira-issue)

**[Guia do servidor](https://dati.dev.br/minevates)** ·
**[Como contribuir](CONTRIBUTING.md)** ·
**[Issues](https://github.com/mateusrovedaa/minevates/issues)** ·
**[Princípios](docs/principios.md)** ·
**[Testes com bots](tests/bots/README.md)**

</div>

---

O Minevates é o servidor de Minecraft de sobrevivência do DATI, o Diretório Acadêmico
de Tecnologia da Informação. Ele roda o [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin),
um servidor de Minecraft escrito em Rust que ainda está em desenvolvimento: muita coisa
do jogo falta ou funciona diferente. Foi isso que levou o projeto para além do jogo.
Quem encontra um bug abre uma issue aqui, e quem quiser escreve a correção.

Este repositório guarda tudo o que dá para abrir: os patches do Pumpkin, o código dos
plugins, a configuração do servidor, os testes e os scripts de deploy. O servidor em si
roda no painel da [End Hosting](https://endhosting.com.br), que apoia o projeto.

## Objetivos

- **Um servidor divertido para a turma.** Sobrevivência no difícil, com terrenos,
  clans, economia e eventos, para poucos jogadores ao mesmo tempo.
- **Um laboratório de engenharia de software.** O fluxo é o de um projeto profissional:
  issue, discussão, pull request, revisão, integração contínua, teste automatizado e
  deploy. Os alunos aprendem jogando e corrigindo o que usam.
- **O jogo original primeiro.** Correção que aproxima o Pumpkin do Minecraft oficial é
  bem-vinda. O que se afasta dele precisa de motivo e fica desligado por padrão.
- **Decisões por escrito.** As sugestões são discutidas com base nos
  [princípios](docs/principios.md): progresso não se compra, a economia não infla e
  nada pode causar lag.

## Em números

<div align="center">

| 90 | 117 | 14 | 108 |
|:---:|:---:|:---:|:---:|
| correções no Pumpkin | testes com bots | pull requests de alunos incorporados | issues de jogadores e da equipe |

<sub>Contagem de 30/12/2026, três semanas depois da abertura do servidor.</sub>

</div>

## O que tem no servidor

| | |
|---|---|
| 🏡 **Terrenos** | `/claim max` mostra no chão o maior terreno que cabe e quanto custa. Dentro dele só o dono constrói, abre baú e mexe nos animais. |
| ⚔️ **Clans e guerra** | Grupos de até 20 jogadores, com tag no chat, base em comum e uma [guerra de clans](docs/guerra-de-clas.md) na arena, com prêmio em pilas para quem vence. |
| 💰 **Economia** | A moeda são as pilas: recompensa diária, tempo de jogo, loja, venda de minérios com limite diário, mercado entre jogadores e spawners temporários. Ver [economia](docs/economia.md). |
| ⚡ **Eventos** | O servidor puxa eventos sozinho durante o dia: corrida do chat, febre do minério, drop em dobro. Ver [eventos](docs/eventos.md). |
| 🪦 **Túmulo** | Ao morrer, itens e armadura ficam num túmulo que só o dono abre, e cada item volta para o lugar em que estava. |
| 🛡️ **Proteção** | Spawn seguro, registro de cada bloco colocado ou quebrado, login com senha e backup diário. |
| 🧱 **Mural dos Contribuidores** | Quem contribui com o repositório ganha a própria cabeça numa estante no spawn, com um link para o LinkedIn ou o GitHub. |

<div align="center">
<img src="docs/img/mural.jpg" alt="Mural dos Contribuidores no spawn: estante com as cabeças dos jogadores que contribuíram" width="80%">
<br><sub>O Mural dos Contribuidores, no spawn.</sub>
</div>

## Como uma ideia vira código

```mermaid
flowchart LR
    A[Bug ou ideia<br>no jogo] --> B[Issue]
    B --> C{Triagem}
    C -->|bug| E[Pull request]
    C -->|sugestão| D[Debate e votação]
    D -->|aprovada| E
    E --> F[CI e teste<br>com bots]
    F --> G[Revisão<br>da staff]
    G --> H[Deploy<br>terça e quinta]
    H --> I[Changelog no<br>site e no Discord]
```

Uma triagem com IA faz a primeira leitura de cada issue e PR: põe rótulos, procura
duplicatas e aponta o que não bate com os princípios. O CodeRabbit comenta o código
linha a linha. Quem decide e faz o merge é a staff.

Toda correção de comportamento vem com um teste em `tests/bots/`. O teste sobe um
servidor Pumpkin de verdade, conecta bots e confere o resultado pelo console. Ele
precisa falhar sem a correção e passar com ela.

## Como funciona por dentro

```mermaid
flowchart TB
    subgraph repo[Este repositório]
        P[pumpkin-patch/<br>90 patches]
        S[plugins/<br>Rust]
        C[server/<br>configuração]
        T[tests/bots/<br>testes com bots]
    end
    U[Pumpkin oficial] --> B[Binário do servidor]
    P --> B
    S -->|wasm32-wasip2| W[plugins .wasm]
    B --> D[Deploy automático<br>GitHub Actions]
    W --> D
    C --> D
    T -.->|confere| B
    D -->|reinicia às 6h e<br>desfaz se não voltar| H[(Painel da End Hosting)]
```

O deploy roda às terças e quintas. Ele compila o Pumpkin com os patches, faz um teste
de fumaça, avisa no jogo, reinicia às 6h e desfaz sozinho se o servidor não voltar.
Depois posta o changelog no Discord.

## Comece por aqui

Precisa de [Rust](https://rustup.rs) stable e do alvo WebAssembly:

```bash
rustup target add wasm32-wasip2
git clone https://github.com/mateusrovedaa/minevates && cd minevates

# compilar um plugin
cd plugins && cargo build --release --target wasm32-wasip2 -p basics

# rodar um teste com bots (precisa do binário do Pumpkin com os patches)
cargo build --release -p mcbot && cd ..
PUMPKIN_BIN=/caminho/do/pumpkin tests/bots/neve.sh
```

Como gerar o binário do Pumpkin está em [pumpkin-patch/README.md](pumpkin-patch/README.md).
O passo a passo completo, da branch ao PR, está no [CONTRIBUTING.md](CONTRIBUTING.md).
As issues com o rótulo
[`boa-primeira-issue`](https://github.com/mateusrovedaa/minevates/issues?q=is%3Aissue+is%3Aopen+label%3Aboa-primeira-issue)
são as melhores para começar.

## Estrutura

| Pasta | O que é |
|---|---|
| [`pumpkin-patch/`](pumpkin-patch/) | Os patches que aplicamos no Pumpkin (correções de bugs do servidor) e como gerar o binário. |
| [`plugins/`](plugins/) | Código dos plugins em Rust: a coleção pumpkin-plugins 0.10.1 (MIT) com as nossas mudanças, mais os nossos `eventos`, `oldpvp` e `spawners`. |
| [`plugins-patch/`](plugins-patch/) | Os `.wasm` que estão no servidor e o [`LEIA-ANTES-DE-ATUALIZAR.md`](plugins-patch/LEIA-ANTES-DE-ATUALIZAR.md). |
| [`server/`](server/) | Cópia da configuração do servidor, nos mesmos caminhos do painel. `server/plugins/PLUGINS.txt` lista os plugins e seus sha256. |
| [`tests/bots/`](tests/bots/) | Testes com um servidor local e bots ([como usar](tests/bots/README.md)). |
| [`site/`](site/) | O guia do servidor, publicado em [dati.dev.br/minevates](https://dati.dev.br/minevates). Mudou algo para quem joga? Atualize aqui, na seção Novidades. |
| [`docs/`](docs/) | Princípios e planejamento: economia, loja, eventos, arena, guerra de clans, Discord. |
| [`tools/`](tools/) | Scripts da administração (deploy pelo painel, backup, mural). |
| [`logo/`](logo/) | Logo e ícone. |

## Contribuidores

Alunos que já mandaram pull request ou abriram issue:

<table>
<tr>
<td align="center"><a href="https://github.com/LucasGWbr"><img src="https://github.com/LucasGWbr.png?size=120" width="64" alt=""><br><sub>LucasGWbr</sub></a></td>
<td align="center"><a href="https://github.com/guilherme-possebon"><img src="https://github.com/guilherme-possebon.png?size=120" width="64" alt=""><br><sub>guilherme-possebon</sub></a></td>
<td align="center"><a href="https://github.com/Joao-Camilo-Mallmann"><img src="https://github.com/Joao-Camilo-Mallmann.png?size=120" width="64" alt=""><br><sub>Joao-Camilo-Mallmann</sub></a></td>
<td align="center"><a href="https://github.com/rafael-miotti"><img src="https://github.com/rafael-miotti.png?size=120" width="64" alt=""><br><sub>rafael-miotti</sub></a></td>
</tr>
<tr>
<td align="center"><a href="https://github.com/GustavoRizzonKlein"><img src="https://github.com/GustavoRizzonKlein.png?size=120" width="64" alt=""><br><sub>GustavoRizzonKlein</sub></a></td>
<td align="center"><a href="https://github.com/BernardoFonta"><img src="https://github.com/BernardoFonta.png?size=120" width="64" alt=""><br><sub>BernardoFonta</sub></a></td>
<td align="center"><a href="https://github.com/arthurlansing"><img src="https://github.com/arthurlansing.png?size=120" width="64" alt=""><br><sub>arthurlansing</sub></a></td>
<td align="center"><a href="https://github.com/vitor-correa11"><img src="https://github.com/vitor-correa11.png?size=120" width="64" alt=""><br><sub>vitor-correa11</sub></a></td>
</tr>
</table>

Quer entrar na lista e no mural do spawn? Conte um bug, dê uma ideia ou mande um PR.

## O que não está aqui

Mundo, logs, contas de login (`accounts.json`, com hashes de senha), dados de
jogadores, terrenos, clans, túmulos, registro de blocos, `data/` do Pumpkin
(chave de identidade, ops, cache de usuários) e o binário `pumpkin`. Isso é
estado do jogo ou segredo, e a cópia fica nos backups diários do painel. O endereço
do servidor é passado no grupo do WhatsApp do DATI.

A configuração que vale é a do painel. Depois de mudar algo lá, traga de novo os
arquivos de `server/` e faça commit.

## Agradecimentos

- [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin), o servidor em Rust que está por baixo de tudo.
- [pumpkin-plugins](https://github.com/artmasster/pumpkin-plugins), a coleção de plugins que adaptamos.
- [End Hosting](https://endhosting.com.br), que hospeda o servidor.

---

<div align="center">
<sub>O Minevates é um projeto do <a href="https://dati.dev.br">DATI</a>, feito por diversão e sem ligação oficial com a universidade.<br>
O professor Mateus Roveda ajuda na configuração e manutenção do servidor.</sub>
</div>
