#!/usr/bin/env python3
"""Guarda o escuro que o 26.3 tinha nos chunks ainda não iluminados. `preparar_luz.py world`

Roda no anvil, antes da master. Ela trata toda seção sem SkyLight acima da última com
array como céu aberto (restore_open_sky), mesmo com bloco dentro; num chunk com
isLightOn falso isso deixava luz 15 dentro da pedra, e ela ficava depois de o chunk
ser carregado. Aqui essas seções, até a mais alta com bloco, ganham um array de zeros,
que é o que o 26.3 lia. Só mexe em cópia: reescreve o .mca.
"""

import struct
import sys
import zlib
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from comparar_mundo import _payload, ler_regiao, nbt

SKY_ZERADO = b"\x07\x00\x08SkyLight" + struct.pack(">i", 2048) + bytes(2048)


def fins_das_secoes(buf):
    """Posição do byte END de cada compound da lista `sections`."""
    pos = 3 if buf[1:3] == b"\0\0" else 1
    while buf[pos]:
        tipo = buf[pos]
        nome, pos = _payload(buf, pos + 1, 8)
        if nome != "sections":
            _, pos = _payload(buf, pos, tipo)
            continue
        sub, n = struct.unpack_from(">bi", buf, pos)
        assert sub == 10, "sections não é lista de compounds"
        pos, fins = pos + 5, []
        for _ in range(n):
            _, pos = _payload(buf, pos, 10)
            fins.append(pos - 1)
        return fins
    return []


def escurecer(buf):
    """O chunk com os arrays de zeros, ou None se não precisa."""
    raiz = nbt(buf)
    if raiz.get("isLightOn", (1, 0))[1]:
        return None
    secoes = [(s["Y"][1], s) for s in raiz.get("sections", [])]
    com_ceu = [y for y, s in secoes if "SkyLight" in s]
    com_bloco = [y for y, s in secoes if any(
        e["Name"] != "minecraft:air" for e in s.get("block_states", {}).get("palette", []))]
    if not com_ceu or not com_bloco:
        return None
    faltam = [i for i, (y, s) in enumerate(secoes) if max(com_ceu) < y <= max(com_bloco)]
    if not faltam:
        return None
    fins = fins_das_secoes(buf)
    out = bytearray(buf)
    for i in reversed(faltam):
        out[fins[i]:fins[i]] = SKY_ZERADO
    return bytes(out)


def regiao(caminho):
    """Acrescenta no fim do arquivo os chunks mudados e aponta o cabeçalho para eles."""
    novos = {i: n for i, buf in ler_regiao(caminho).items() if (n := escurecer(buf)) is not None}
    if not novos:
        return 0
    dados = bytearray(caminho.read_bytes())
    for i, buf in novos.items():
        corpo = zlib.compress(buf)
        registro = struct.pack(">IB", len(corpo) + 1, 2) + corpo
        setores = -(-len(registro) // 4096)
        assert setores < 256, "chunk grande demais para o .mca"
        dados += bytes(-len(dados) % 4096)
        struct.pack_into(">I", dados, i * 4, (len(dados) // 4096) << 8 | setores)
        dados += registro.ljust(setores * 4096, b"\0")
    caminho.write_bytes(dados)
    return len(novos)


def preparar(mundo, processos=4):
    with ProcessPoolExecutor(processos) as pool:
        return sum(pool.map(regiao, sorted(Path(mundo).rglob("region/r.*.mca")), chunksize=1))


if __name__ == "__main__":
    print(f"luz: {preparar(sys.argv[1])} chunk(s) sem iluminação mantidos escuros")
