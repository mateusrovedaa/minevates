#!/usr/bin/env python3
"""O comparador tem de acusar bloco, item, bioma e chunk alterados. `python3 tools/test_comparar_mundo.py`"""

import struct
import tempfile
import unittest
import zlib
from collections import Counter
from pathlib import Path

from comparar_mundo import Relatorio, comparar_chunk, comparar_mundos


def texto(s):
    return struct.pack(">H", len(s.encode())) + s.encode()


def tag(v):
    """(id, bytes). int vira Int; ("b", n) vira Byte; lista de int vira LongArray."""
    if isinstance(v, tuple):
        return 1, struct.pack(">b", v[1])
    if isinstance(v, int):
        return 3, struct.pack(">i", v)
    if isinstance(v, str):
        return 8, texto(v)
    if isinstance(v, dict):
        corpo = b"".join(bytes([tag(x)[0]]) + texto(k) + tag(x)[1] for k, x in v.items())
        return 10, corpo + b"\0"
    if v and isinstance(v[0], int):
        return 12, struct.pack(f">i{len(v)}q", len(v), *v)
    sub = tag(v[0])[0] if v else 0
    return 9, struct.pack(">bi", sub, len(v)) + b"".join(tag(x)[1] for x in v)


def mundo(pasta, bloco="minecraft:stone", item="minecraft:diamond", bioma="minecraft:plains", chunks=(0,), dv=5023):
    chunk = {
        "DataVersion": dv, "xPos": 0, "zPos": 0, "yPos": 0, "Status": "minecraft:full",
        "sections": [{"Y": ("b", 0),
                      # índice 0 = ar, 1 = `bloco`; só a primeira posição é `bloco`
                      "block_states": {"palette": [{"Name": "minecraft:air"}, {"Name": bloco}],
                                       "data": [1] + [0] * 255},
                      "biomes": {"palette": [bioma]}}],
        "block_entities": [{"id": "minecraft:chest", "x": 0, "y": 0, "z": 0,
                            "Items": [{"Slot": ("b", 0), "id": item, "count": 1}]}],
    }
    registro = zlib.compress(b"\x0a\0\0" + tag(chunk)[1])
    cabecalho = bytearray(8192)
    corpo = b""
    for i in chunks:
        struct.pack_into(">I", cabecalho, i * 4, ((2 + len(corpo) // 4096) << 8) | 1)
        dados = struct.pack(">IB", len(registro) + 1, 2) + registro
        corpo += dados.ljust(4096, b"\0")
    p = Path(pasta) / "dimensions/minecraft/overworld/region"
    p.mkdir(parents=True)
    (p / "r.0.0.mca").write_bytes(bytes(cabecalho) + corpo)
    return pasta


class Comparador(unittest.TestCase):
    def comparar(self, **mudanca):
        with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
            return comparar_mundos(mundo(a), mundo(b, **mudanca), processos=1).inesperadas()

    def test_igual(self):
        self.assertEqual(self.comparar(), {})

    def test_so_a_data_version_e_esperada(self):
        self.assertEqual(self.comparar(dv=5141), {})

    def test_bloco_alterado(self):
        self.assertEqual(self.comparar(bloco="minecraft:dirt"), {"bloco | minecraft:stone -> minecraft:dirt": 1})

    def test_item_alterado(self):
        self.assertEqual(self.comparar(item="minecraft:dirt"),
                         {"block entity minecraft:chest | Items[].id | valor mudou": 1})

    def test_bioma_alterado(self):
        self.assertEqual(self.comparar(bioma="minecraft:desert"),
                         {"bioma | minecraft:plains -> minecraft:desert": 64})

    def test_chunk_sumido(self):
        self.assertIn("dimensions/minecraft/overworld/region | chunk | sumiu", self.comparar(chunks=()))

    def test_ticks_de_fluido_renomeado(self):
        a = {(0, 0, 0, 1, 0, "minecraft:flowing_water"): 1, (0, 0, 0, 1, 0, "minecraft:water"): 1}
        chunk = {"pos": (0, 0), "DataVersion": 1, "status": "full", "InhabitedTime": 0, "isLightOn": True,
                 "secoes": {}, "block_ticks": Counter(), "be": {}, "PumpkinCustomData": {}, "extra": {},
                 "Heightmaps": {}}
        for depois, ruim in (({(0, 0, 0, 1, 0, "minecraft:water"): 1}, False), ({}, True)):
            rel = Relatorio()
            comparar_chunk(chunk | {"fluid_ticks": Counter(a)}, chunk | {"fluid_ticks": Counter(depois)}, "", rel)
            self.assertEqual(bool(rel.inesperadas()), ruim, rel.difs)


if __name__ == "__main__":
    unittest.main()
