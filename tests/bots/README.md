# Testes com bots

Cada teste sobe um servidor Pumpkin local limpo, entra com bots (`mcbot`, em
`plugins/tools/mcbot`) e confere o resultado pelo console. É o jeito de provar
que uma correção funciona no jogo, e de mostrar que o binário antigo falhava.

## Rodar

    cd plugins && cargo build --release -p mcbot && cd ..
    PUMPKIN_BIN=/caminho/do/pumpkin tests/bots/neve.sh     # um teste
    PUMPKIN_BIN=/caminho/do/pumpkin tests/bots/todos.sh    # todos

Variáveis (veja o começo do `lib.sh`):

| Variável | Para quê |
|---|---|
| `PUMPKIN_BIN` | binário do Pumpkin com os nossos patches (obrigatória) |
| `WASM_DIR` | de onde vêm os `.wasm` (padrão: `plugins-patch/`) |
| `PORTA` | porta local (padrão 25599); mude para rodar dois testes ao mesmo tempo |
| `MUNDO` | pasta de mundo copiada antes de ligar (padrão: mundo novo) |
| `CONFIG` | linhas extras na seção `[world]` do `pumpkin.toml` |

Os logs ficam em `$TMPDIR/minevates-bots/<teste>-<porta>/`.

`spawners.sh` ataca mobs pelo número deles no registro do jogo. Se a versão do jogo mudar, passe
os novos em `ZUMBI` e `ESQUELETO`.
Os testes `spawners*.sh` usam `spawners-catalogo.toml`, com os 21 mobs, porque clicam em posições fixas
do menu; o `spawners-admin.sh` usa a config do servidor. `spawners-tick.sh` só mede o tick com um
spawner de cada classe da primeira versão ligado.

## Escrever um teste

```bash
#!/bin/bash
# Neve (patch 0027): camada de neve quebrada com pá dropa bolas de neve.
source "$(dirname "$0")/lib.sh"
servidor                          # ou: servidor basics claims  (plugins a carregar)
bot Neve "wait 12; dig 1 120 0 1; wait 6; quit"
c "tp Neve 0.5 120 0.5"           # c: comando no console
c "setblock 1 120 0 minecraft:snow[layers=3]"
confere "camada de 3 dá 3 bolas" tem "clear Neve minecraft:snowball 0" "Found 3 "
fim                               # desliga e diz quantas conferências passaram
```

Funções do `lib.sh`:

- `servidor [plugin...]`: sobe o servidor com esses plugins e as configs de `server/plugins/data/`.
- `c "<cmd>"`: manda um comando no console.
- `q "<cmd>"`: manda e devolve a resposta.
- `bot <nome> "<roteiro>"`: entra com um bot em segundo plano. O roteiro é separado por `;`
  (`wait`, `cmd`, `chat`, `move`, `dig`, `place`, `useitem`, `click`, `interact`...): a lista
  completa está no começo de `plugins/tools/mcbot/src/main.rs`. O que o bot recebe no chat fica
  em `$W/<nome>.log`.
- `confere "<descrição>" <comando...>`: conta OK se o comando der certo.
- `tem "<cmd>" "<texto>"`: a resposta do console tem o texto.
- `bloco "x y z" minecraft:stone`: o bloco é esse.
- `nao <comando...>`: inverte.
- `fim`: encerra e sai com erro se algo falhou.

Dicas que custaram caro:

- **Chunk sem jogador por perto descarrega**, e aí os blocos aparecem como ar.
  Deixe um bot de "olho" por perto, ou faça o `fill` depois de o bot entrar.
- **Máquina ocupada (compilando) atrasa tudo.** Prefira um laço que espera a
  condição a um `sleep` fixo (veja `bolas` em `neve.sh`).
- **Teste o binário antigo também.** Um bom teste falha sem a correção.
- Mais de 24 mobs no mesmo bloco se esmagam (`maxEntityCramming`).
