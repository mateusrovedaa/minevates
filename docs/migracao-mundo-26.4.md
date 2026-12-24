# Converter o mundo do 26.3 para o 26.4.1

A master recusa os `.pump` do 26.3 (guardam IDs numéricos de bloco). Ela para com
`Unsupported chunk DataVersion 5023` e não altera nada. A conversão é feita **fora
do servidor**, então não importa se o painel aceita argumentos no binário: baixa-se
o mundo, converte-se e envia-se o resultado.

## Precisa

- o binário 26.3 em produção e o binário 26.4.1 que vai entrar, compilados para a
  máquina da conversão (o formato do mundo não depende do sistema);
- um clone do Pumpkin com o commit do 26.3 (tabelas de IDs para o comparador);
- Python 3.14+ (ou o comando `zstd`);
- cerca de **12 GB livres** para um mundo de 2 GB (veja os números abaixo).

## Passos

1. Parar o servidor. Baixar `world/` e guardar uma cópia intocada: ela e o binário
   26.3 são o rollback.
2. Converter (a origem não é alterada):

       PUMPKIN_263=/caminho/pumpkin-263 PUMPKIN_264=/caminho/pumpkin-264 \
       FONTE_PUMPKIN=/caminho/Pumpkin \
       tools/converter_mundo.sh /caminho/world /caminho/pasta-nova

   O script roda, numa cópia:

       pumpkin-263 --convert-world anvil      # pump v1 -> anvil
       pumpkin-264 --force-upgrade            # datafix; ao subir, anvil -> pump v4; "stop"
       python3 tools/comparar_mundo.py ORIGEM pasta-nova/world --fonte263 Pumpkin

3. Ler `pasta-nova/3-comparacao.txt`. Ele sempre lista o que o servidor novo muda
   por ter ligado: `level.dat` (`LastPlayed`, `Version`), o relógio, o `tick` das
   raids, o `spawn_delay` do vendedor ambulante e dois arquivos novos
   (`maps/last_id.dat` e `ender_dragon_fight.dat`). Qualquer outra linha em
   INESPERADAS: não envie o mundo.
4. Com o servidor parado, **apagar** (ou renomear) o `world/` do painel e enviar o
   novo inteiro. Não copiar por cima: não pode sobrar arquivo antigo. Trocar o
   binário na mesma parada. Não enviar o `pumpkin.toml` da conversão.
5. Ligar, ler o log, entrar no Overworld, no Nether e no End.

Voltar atrás: binário 26.3 e o `world/` guardado no passo 1 (o 26.3 não lê pump v4).

## Cuidados

- Nunca rodar `--convert-world` no mundo original: o conversor apaga cada região de
  origem depois de gravar o destino.
- O conversor do 26.3 só avisa (`has an invalid entry`) e pula uma entrada de
  índice inválida num `.pump`, e depois apaga o arquivo. O comparador para nesse
  caso (lê o original).
- Sem `--force-upgrade` (só `--convert-world pump`), um chunk de terreno que a
  master não consegue ler é copiado cru, sem erro, e as entidades ficam na
  DataVersion antiga. Por isso o roteiro usa `--force-upgrade`, que aborta.

## Medido no ensaio (backup de 20/12, Mac de 10 núcleos)

645 mil chunks (368 mil de terreno e 277 mil de entidades).

| | |
|---|---|
| mundo antes / depois | 2,0 GB / 1,8 GB |
| depois do passo anvil | 5,0 GB |
| pico (dentro do `--force-upgrade`, que dobra as regiões anvil) | 9,9 GB |
| 26.3 para anvil | 34 s, 610 MB de RAM |
| 26.4.1 (`--force-upgrade` e volta para pump) | cerca de 75 s, 1,2 GB de RAM |
| comparação do mundo inteiro | 3 min, 5 processos |

No servidor com pouco disco não cabe (10 GB além do backup): converter fora.
