#!/usr/bin/env python3
"""Mural dos Contribuidores no spawn (#208): imprime os comandos do console que montam a estante.

    mural.py X Y Z [DIRECAO]     X Y Z = canto de baixo, a esquerda de quem olha; DIRECAO = para onde
                                 a estante olha (south, north, east, west; padrao south)

Entrou alguem: ponha a pessoa no fim de PESSOAS e na lista do site, e rode de novo no mesmo lugar.
A placa so roda comando por ter allow_op_features, que so o console grava. Cada uma mostra o nick; o clique manda o link no chat (o jogo nao abre site direto de uma placa).
No servidor desde 30/12/2026: mural.py -17 71 25 north. O holograma e o "equipe" (/holo text, do basics).
O monitor que ficava ali volta com server/spawn/monitor-equipe.txt.
"""
import json
import sys

# (nick no jogo, nome do link, link): LinkedIn, ou GitHub de quem preferir
PESSOAS = [
    ("zohael", "LinkedIn", "https://www.linkedin.com/in/rafael-miotti"),
    ("CamiloBR", "LinkedIn", "https://www.linkedin.com/in/jo%C3%A3o-camilo-mallmann/"),
    ("Gordui", "LinkedIn", "https://www.linkedin.com/in/guilherme-possebon-4652a625a/"),
    ("zLucaoX", "LinkedIn", "https://www.linkedin.com/in/lucasgweber/"),
]
COLUNAS = 5
# vetor "para a direita de quem olha", vetor "para a frente" e rotacao da cabeca no chao (0 olha para o norte, 4 leste, 8 sul)
DIRECOES = {"south": ((1, 0), (0, 1), 8), "north": ((-1, 0), (0, -1), 0),
            "east": ((0, -1), (1, 0), 4), "west": ((0, 1), (-1, 0), 12)}


def placa(nick, nome, link):
    aviso = [{"text": f"{nick}: ", "color": "aqua"},
             {"text": f"abrir o {nome}", "color": "yellow", "underlined": True,
              "click_event": {"action": "open_url", "url": link}}]
    comando = "tellraw @s " + json.dumps(aviso, ensure_ascii=False)
    linhas = [{"text": nick, "bold": True, "click_event": {"action": "run_command", "command": comando}},
              "", "Clique:", nome]
    return "{is_waxed:1b,allow_op_features:1b,front_text:{messages:" + json.dumps(linhas, ensure_ascii=False) + "}}"


def comandos(x, y, z, direcao="south"):
    (dx, dz), (fx, fz), giro = DIRECOES[direcao]
    pos = lambda coluna, altura, frente=0: f"{x + dx * coluna + fx * frente} {y + altura} {z + dz * coluna + fz * frente}"
    saida = []
    for altura in range(5):
        for coluna in range(COLUNAS + 2):
            if altura == 4 or coluna in (0, COLUNAS + 1):
                saida.append(f"setblock {pos(coluna, altura)} minecraft:dark_oak_planks")
            elif altura in (0, 2):
                saida.append(f"setblock {pos(coluna, altura)} minecraft:bookshelf")
    for i, (nick, nome, link) in enumerate(PESSOAS):
        coluna, altura = i % COLUNAS + 1, 2 - 2 * (i // COLUNAS)  # primeiro a fileira de cima
        # ar antes: no Pumpkin, uma placa posta sobre outra de madeira diferente perde o texto
        saida += [f"setblock {pos(coluna, altura, 1)} minecraft:air", f"setblock {pos(coluna, altura + 1)} minecraft:air"]
        saida.append(f'setblock {pos(coluna, altura + 1)} minecraft:player_head[rotation={giro}]{{profile:{{name:"{nick}"}}}}')
        saida.append(f"setblock {pos(coluna, altura, 1)} minecraft:birch_wall_sign[facing={direcao}]{placa(nick, nome, link)}")
    return saida


assert len(PESSOAS) <= 2 * COLUNAS, "estante cheia: aumente COLUNAS"
assert all(link.startswith("https://") for _, _, link in PESSOAS)

if __name__ == "__main__":
    if len(sys.argv) not in (4, 5):
        sys.exit(__doc__)
    print("\n".join(comandos(*map(int, sys.argv[1:4]), *sys.argv[4:])))
