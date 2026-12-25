#!/usr/bin/env python3
"""Junta as linhas RESULTADO do tests/bots/claims-carga.sh numa tabela e, com matplotlib, num grafico.

    python tools/claims_carga.py antes=saidas/antes-*.txt depois=saidas/depois-*.txt [grafico.png]

Cada argumento rotulo=arquivos e uma versao do plugin; cada arquivo e a saida de uma rodada.
"""
import glob
import re
import sys

CAMPOS = ["media_ms", "pior_ms", "colunas_por_s", "enviados_por_s", "memoria_apagada", "prazo_estourado"]
NOMES = {
    "media_ms": "desenho médio (ms)",
    "pior_ms": "pior desenho (ms)",
    "colunas_por_s": "colunas olhadas por s",
    "enviados_por_s": "blocos enviados por s",
    "memoria_apagada": "memória apagada",
    "prazo_estourado": "prazo estourado",
}


def ler(padrao):
    rodadas = {}
    for arquivo in sorted(glob.glob(padrao)):
        for linha in open(arquivo, encoding="utf-8", errors="replace"):
            if linha.startswith("RESULTADO "):
                v = dict(re.findall(r"(\w+)=([\d.]+)", linha))
                if "media_ms" in v:
                    rodadas[int(v["bots"])] = {k: float(v.get(k, 0)) for k in CAMPOS}
    return rodadas


def numero(v):
    return f"{v:.2f}".replace(".", ",") if v != int(v) else f"{int(v):,}".replace(",", ".")


def main():
    series, saida = {}, None
    for arg in sys.argv[1:]:
        if "=" in arg:
            rotulo, padrao = arg.split("=", 1)
            series[rotulo] = ler(padrao)
        else:
            saida = arg
    bots = sorted({b for r in series.values() for b in r})
    print("| Bots | Versão | " + " | ".join(NOMES[c] for c in CAMPOS) + " |")
    print("|---|---|" + "---|" * len(CAMPOS))
    for b in bots:
        for rotulo, r in series.items():
            if b in r:
                print(f"| {b} | {rotulo} | " + " | ".join(numero(r[b][c]) for c in CAMPOS) + " |")
    if not saida:
        return
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    estilos = [("#E24B4A", "-", "o"), ("#1D9E75", "--", "s"), ("#378ADD", ":", "^")]
    fig, eixos = plt.subplots(1, 3, figsize=(13, 4.2), dpi=140)
    for eixo, campo in zip(eixos, ["media_ms", "pior_ms", "colunas_por_s"]):
        for ordem, ((rotulo, r), (cor, traco, marca)) in enumerate(zip(series.items(), estilos)):
            xs = [b for b in bots if b in r]
            eixo.plot(xs, [r[b][campo] for b in xs], color=cor, linestyle=traco, marker=marca, linewidth=2, markersize=7, label=rotulo)
            for b in xs:
                eixo.annotate(numero(r[b][campo]), (b, r[b][campo]), textcoords="offset points", xytext=(0, 7) if ordem == 0 else (0, -15), ha="center", fontsize=8, color=cor)
        eixo.set_title(NOMES[campo][0].upper() + NOMES[campo][1:], fontsize=11, loc="left")
        eixo.set_xlabel("Jogadores com a linha ligada")
        eixo.set_xticks(bots)
        topo = eixo.get_ylim()[1]
        eixo.set_ylim(-0.09 * topo, topo)
        eixo.grid(axis="y", color="#e7e7e7", linewidth=1)
        eixo.spines[["top", "right"]].set_visible(False)
    eixos[0].legend(frameon=False)
    fig.suptitle("Custo do desenho das linhas dos terrenos (tests/bots/claims-carga.sh)", fontsize=12, x=0.01, ha="left")
    fig.tight_layout()
    fig.savefig(saida)
    print("gráfico em", saida, file=sys.stderr)


if __name__ == "__main__":
    main()
