#!/usr/bin/env python3
"""Mural dos Contribuidores no spawn (#208): imprime os comandos do console que montam a estante
com a tela do PC em cima.

    mural.py X Y Z [DIRECAO]     X Y Z = canto de baixo, a esquerda de quem olha; DIRECAO = para onde
                                 a estante olha (south, north, east, west; padrao south)

Entrou alguem: ponha a pessoa no fim de PESSOAS e na lista do site, e rode de novo no mesmo lugar.
A placa so roda comando por ter allow_op_features, que so o console grava. Cada uma mostra o nick; o clique manda o link no chat (o jogo nao abre site direto de uma placa).
No servidor desde 30/12/2026: mural.py -17 71 25 north. O holograma e o "equipe" (/holo text, do basics).
O monitor que ficava ali volta com server/spawn/monitor-equipe.txt.
"""
import json
import math
import sys

# (nick no jogo, nome do link, link): LinkedIn, ou GitHub de quem preferir
PESSOAS = [
    ("zohael", "LinkedIn", "https://www.linkedin.com/in/rafael-miotti"),
    ("CamiloBR", "LinkedIn", "https://www.linkedin.com/in/jo%C3%A3o-camilo-mallmann/"),
    ("Gordui", "LinkedIn", "https://www.linkedin.com/in/guilherme-possebon-4652a625a/"),
    ("zLucaoX", "LinkedIn", "https://www.linkedin.com/in/lucasgweber/"),
    ("Lasanha565", "GitHub", "https://github.com/arthurlansing"),
    ("Guto", "GitHub", "https://github.com/GustavoRizzonKlein"),
    ("Bernardo", "GitHub", "https://github.com/BernardoFonta"),
    ("Vitor", "GitHub", "https://github.com/vitor-correa11"),
]
SEM_NICK = {"Guto", "Bernardo", "Vitor"}  # ainda nao sabemos o nick no jogo: so a placa, sem cabeca
COLUNAS = 5
# vetor "para a direita de quem olha", vetor "para a frente" e rotacao da cabeca no chao (0 olha para o norte, 4 leste, 8 sul)
DIRECOES = {"south": ((1, 0), (0, 1), 8), "north": ((-1, 0), (0, -1), 0),
            "east": ((0, -1), (1, 0), 4), "west": ((0, 1), (-1, 0), 12)}


# teclado RGB: Color da almofada (0 a 15) de cada coluna; a fileira da frente anda uma cor
ARCO_IRIS = [14, 1, 4, 5, 9, 11, 10, 2]


def teclado(pos, dx, dz, fx, fz, x, y, z):
    """"LED" da 26.3: almofada embutida no topo de uma lampada acesa, com menos de 1 pixel para fora."""
    fim = COLUNAS + 1
    saida = ["kill @e[tag=mural]",  # almofadas e teclas: rodar de novo nao empilha
             f"fill {pos(0, 0, 2)} {pos(fim, 0, 3)} minecraft:air",
             f"fill {pos(0, -2, 2)} {pos(fim, -2, 3)} minecraft:redstone_block",  # sempre acesas, sem circuito
             f"fill {pos(0, -1, 2)} {pos(fim, -1, 3)} minecraft:redstone_lamp[lit=true]"]
    for frente in (2, 3):
        for coluna in range(fim + 1):
            cx, cz = x + dx * coluna + fx * frente + 0.5, z + dz * coluna + fz * frente + 0.5
            cor = ARCO_IRIS[(coluna + frente - 2) % len(ARCO_IRIS)]
            saida.append(f"summon minecraft:cushion {cx} {y - 1}.76 {cz} "
                         f'{{Color:{cor}b,Invulnerable:1b,Tags:["mural","tecla{frente}{coluna}"]}}')
    return saida + teclas(dx, dz, fx, fz, x, y, z)


# o Pumpkin guarda o bloco do block_display pelo numero do estado, que muda entre versoes do jogo
CONCRETO_PRETO = 17026
# fileiras do fundo para a frente: (onde comeca, largura, texto), em blocos; a fileira tem meio bloco
TECLAS = [[(i * 0.7 + r * 0.25, 0.7, t) for i, t in enumerate(linha)]
          for r, linha in enumerate(("QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM<"))]
TECLAS.append([(0, 1.3, "Ctrl"), (1.3, 4.2, "MINEVATES"), (5.5, 1.5, "Enter")])


def teclas(dx, dz, fx, fz, x, y, z):
    """Teclas escuras em miniatura com letras, por cima das almofadas: a cor aparece nas frestas."""
    # canto do teclado: no fundo, a esquerda de quem olha
    cx, cz = x + 0.5 + fx * 1.5 - dx * 0.5, z + 0.5 + fz * 1.5 - dz * 0.5
    # deita o texto (-90 graus em X) e gira em Y ate "para cima" apontar para longe de quem olha
    meio = math.atan2(fx, fz) / 2
    s, c = math.sin(meio) * math.sqrt(0.5), math.cos(meio) * math.sqrt(0.5)
    giro = ",".join(f"{v:.4f}f" for v in (-c, s, s, c))
    saida = []
    for fileira, linha in enumerate(TECLAS):
        for n, (inicio, largura, texto) in enumerate(linha):
            u, v = inicio + largura / 2, fileira * 0.5 + 0.25
            px, pz = f"{cx + dx * u + fx * v:.3f}", f"{cz + dz * u + fz * v:.3f}"
            lado, fundo = largura - 0.08, 0.42
            sx, sz = (lado, fundo) if dx else (fundo, lado)
            tag = f'Tags:["mural","cap{fileira}{n}"]'
            saida.append(f"summon minecraft:block_display {px} {y}.03 {pz} {{{tag},block_state:{CONCRETO_PRETO},transformation:"
                         f"{{left_rotation:[0f,0f,0f,1f],right_rotation:[0f,0f,0f,1f],translation:[{-sx / 2:.3f}f,0f,{-sz / 2:.3f}f],"
                         f"scale:[{sx:.3f}f,0.1f,{sz:.3f}f]}}}}")
            letra = json.dumps({"text": texto, "color": "white", "bold": True})
            saida.append(f"summon minecraft:text_display {px} {y}.135 {pz} {{{tag.replace('cap', 'letra')},text:'{letra}',background:0,"
                         f"brightness:{{sky:15,block:15}},transformation:{{left_rotation:[{giro}],right_rotation:[0f,0f,0f,1f],"
                         f"translation:[{fx * 0.17:.3f}f,0f,{fz * 0.17:.3f}f],scale:[1.3f,1.3f,1.3f]}}}}")
    return saida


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
    fim = COLUNAS + 1  # as pontas da estante sao as colunas 0 e fim
    enche = lambda a, b, bloco: f"fill {pos(*a)} {pos(*b)} minecraft:{bloco}"
    ao_lado = {(1, 0): "east", (-1, 0): "west", (0, 1): "south", (0, -1): "north"}
    saida = [
        # estante, com o fundo claro atras das cabecas
        enche((0, 0), (0, 4), "spruce_planks"), enche((fim, 0), (fim, 4), "spruce_planks"),
        enche((1, 4), (COLUNAS, 4), "spruce_planks"), enche((1, 0, -1), (COLUNAS, 3, -1), "birch_planks"),
        enche((1, 0), (COLUNAS, 0), "bookshelf"), enche((1, 2), (COLUNAS, 2), "bookshelf"),
        # tela do PC em cima, com o >_ aceso
        enche((0, 5), (fim, 9), "black_concrete"), enche((1, 6), (COLUNAS, 8), "blue_concrete"),
        *(f"setblock {pos(*p)} minecraft:verdant_froglight" for p in ((1, 8), (2, 7), (1, 6), (4, 6), (5, 6))),
        # um poste com lanterna em cada ponta
        f"setblock {pos(-1, 0)} minecraft:spruce_fence[{ao_lado[dx, dz]}=true]",
        f"setblock {pos(fim + 1, 0)} minecraft:spruce_fence[{ao_lado[-dx, -dz]}=true]",
        f"setblock {pos(-1, 1)} minecraft:lantern", f"setblock {pos(fim + 1, 1)} minecraft:lantern",
    ]
    saida += teclado(pos, dx, dz, fx, fz, x, y, z)
    meio = pos((COLUNAS + 1) // 2, 4, 1)
    aviso = json.dumps(["Estas pessoas", "contribuíram", "com o servidor.", "Obrigado!"], ensure_ascii=False)
    saida += [f"setblock {meio} minecraft:air",
              f"setblock {meio} minecraft:birch_wall_sign[facing={direcao}]{{is_waxed:1b,front_text:{{messages:{aviso}}}}}"]
    for i, (nick, nome, link) in enumerate(PESSOAS):
        coluna, altura = i % COLUNAS + 1, 2 - 2 * (i // COLUNAS)  # primeiro a fileira de cima
        # ar antes: no Pumpkin, uma placa posta sobre outra de madeira diferente perde o texto
        saida += [f"setblock {pos(coluna, altura, 1)} minecraft:air", f"setblock {pos(coluna, altura + 1)} minecraft:air"]
        if nick not in SEM_NICK:
            saida.append(f'setblock {pos(coluna, altura + 1)} minecraft:player_head[rotation={giro}]{{profile:{{name:"{nick}"}}}}')
        saida.append(f"setblock {pos(coluna, altura, 1)} minecraft:birch_wall_sign[facing={direcao}]{placa(nick, nome, link)}")
    return saida


assert len(PESSOAS) <= 2 * COLUNAS, "estante cheia: aumente COLUNAS"
assert all(link.startswith("https://") for _, _, link in PESSOAS)

if __name__ == "__main__":
    if len(sys.argv) not in (4, 5):
        sys.exit(__doc__)
    print("\n".join(comandos(*map(int, sys.argv[1:4]), *sys.argv[4:])))
