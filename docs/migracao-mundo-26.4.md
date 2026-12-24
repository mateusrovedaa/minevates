# Converter o mundo do 26.3 para o 26.4.1

A master recusa os `.pump` do 26.3 (guardam IDs numéricos de bloco). Ela para com
`Unsupported chunk DataVersion 5023` e não altera nada. A conversão é feita **fora
do servidor**, então não importa se o painel aceita argumentos no binário: baixa-se
o mundo, converte-se e envia-se o resultado.

## Precisa

- o binário 26.3 em produção e o binário 26.4.1 que vai entrar, **com os nossos
  patches** (não a master pura), compilados para a máquina da conversão (o formato
  do mundo não depende do sistema);
- um clone do Pumpkin com o commit do 26.3 (tabelas de IDs para o comparador);
- Python 3.14+ (ou o comando `zstd`);
- espaço livre de 5x o mundo (11 GB para 2 GB). O script confere antes de começar.

## Passos

1. Parar o servidor. Baixar `world/` e guardar uma cópia intocada, junto com o
   binário 26.3, os plugins, os dados dos plugins e o `pumpkin.toml`: é o rollback.
2. Converter (a origem não é alterada):

       PUMPKIN_263=/caminho/pumpkin-263 PUMPKIN_264=/caminho/pumpkin-264 \
       FONTE_PUMPKIN=/caminho/Pumpkin \
       tools/converter_mundo.sh /caminho/world /caminho/pasta-nova

   O script roda, numa cópia:

       pumpkin-263 --convert-world anvil      # pump v1 -> anvil
       python3 tools/preparar_luz.py world    # ver "Luz" abaixo
       pumpkin-264 --force-upgrade            # datafix; ao subir, anvil -> pump v4; "stop"
       python3 tools/comparar_mundo.py ORIGEM pasta-nova/world --fonte263 Pumpkin

   Ele só sai com 0 se a comparação não achou nada inesperado, e então grava
   `pasta-nova/manifesto.sha256`. Com qualquer outra saída, não envie o mundo.
   Se o script falhou no meio, apagar a pasta nova inteira e recomeçar do zero.
3. Ler `pasta-nova/3-comparacao.txt`: cada diferença esperada vem com o motivo
   (datafix, ou o que o servidor muda só por ter ligado e desligado).
   A linha `chunk | status terrain | Heightmaps sumiu` (e o ATENÇÃO no fim do
   script) conta os chunks que a master deixaria com luz do céu 15 nas cavernas:
   o datafix apaga os heightmaps e ela não os recalcula abaixo de `Carvers`. Só
   envie o mundo se o binário tiver o patch; o script não confere isso.
4. Procurar nos arquivos de jogador itens com componentes que a master renomeou ou
   mudou de formato: a master **não aplica datafix a `players/data`**.

       python3 -c 'import gzip,sys; [print(p) for p in sys.argv[1:] if any(k in gzip.open(p).read() for k in (b"minecraft:equippable", b"minecraft:consumable"))]' pasta-nova/world/players/data/*.dat

   Não deve listar nada. Se listar, parar e olhar o item antes de enviar.
5. Com o servidor parado, **apagar** (ou renomear) o `world/` do painel e enviar o
   novo inteiro. Não copiar por cima: não pode sobrar arquivo antigo. Trocar o
   binário na mesma parada. Não enviar o `pumpkin.toml` da conversão.
6. **Antes de ligar**, conferir o que chegou: baixar o `world/` enviado (ou conferir
   no próprio servidor) e rodar, de dentro dele,

       shasum -a 256 -c /caminho/pasta-nova/manifesto.sha256    # ou sha256sum -c

   Tudo `OK`. O `shasum -c` não acusa arquivo que sobrou do mundo antigo: conferir
   também que os dois números são iguais,

       find . -type f ! -name session.lock | wc -l
       wc -l < /caminho/pasta-nova/manifesto.sha256

   Um arquivo cortado no envio não pode chegar ao servidor ligado: um
   chunk ilegível por erro que não seja de versão é **gerado de novo por cima**
   pela master (`chunk_system/worker_logic.rs`), sem parar.
7. Ligar, ler o log, entrar no Overworld, no Nether e no End.

Voltar atrás: repor tudo o que foi guardado no passo 1 (binário 26.3, `world/`,
plugins, dados dos plugins e `pumpkin.toml`). O 26.3 não lê pump v4.

## Luz

Chunk ainda não iluminado (`isLightOn` falso) pode não ter array de SkyLight em
seções com bloco; o 26.3 as lia como escuras. A master trata toda seção sem array
acima da última com array como céu aberto, e a luz 15 dentro da pedra continuava
depois de o chunk ser carregado. `preparar_luz.py` grava zeros nessas seções antes
da conversão, até a mais alta com bloco; acima, onde só há ar, o céu fica aberto.

## Cuidados

- Nunca rodar `--convert-world` no mundo original: o conversor apaga cada região de
  origem depois de gravar o destino.
- O conversor do 26.3 só avisa (`has an invalid entry`) e pula uma entrada de
  índice inválida num `.pump`, e depois apaga o arquivo. O script para nesse aviso,
  e o comparador também acusa (lê o original).
- Sem `--force-upgrade` (só `--convert-world pump`), um chunk de terreno que a
  master não consegue ler é copiado cru, sem erro, e as entidades ficam na
  DataVersion antiga. Por isso o roteiro usa `--force-upgrade`, que aborta.

## Medido no ensaio (backup de 20/12, Mac de 10 núcleos)

645 mil chunks (368 mil de terreno e 277 mil de entidades).

| | |
|---|---|
| mundo antes / depois | 2,1 GB / 1,8 GB |
| depois do passo anvil | 5,0 GB |
| pico (dentro do `--force-upgrade`, que dobra as regiões anvil) | 9,9 GB |
| 26.3 para anvil | 34 s, 610 MB de RAM |
| 26.4.1 (`--force-upgrade` e volta para pump) | cerca de 75 s, 1,2 GB de RAM |
| comparação do mundo inteiro | 3 min, 5 processos |
| o script inteiro, com a máquina ocupada por outras tarefas | 9 min 24 s, 1,1 GB no maior processo |

No servidor com pouco disco não cabe (10 GB além do backup): converter fora.
