#!/usr/bin/env python3
"""O comparador e o converter_mundo.sh têm de acusar perda. `python3 tools/test_comparar_mundo.py`

Os mundos são mínimos e escritos aqui: "antes" em anvil, "depois" em pump v4.
"""

import gzip
import json
import os
import shutil
import struct
import subprocess
import tempfile
import unittest
import zlib
from pathlib import Path

import comparar_mundo as c

TOOLS = Path(__file__).resolve().parent
DIM = "dimensions/minecraft/overworld"
UUID = "0f0f0f0f-0000-0000-0000-000000000001"
ESCURO = bytes(2048)


# ---------------------------------------------------------------- escrita

def texto(s):
    return struct.pack(">H", len(s.encode())) + s.encode()


def tag(v):
    """(id, bytes). int vira Int; ("b", n) Byte; bytes ByteArray; lista de int LongArray."""
    if isinstance(v, tuple):
        return 1, struct.pack(">b", v[1])
    if isinstance(v, int):
        return 3, struct.pack(">i", v)
    if isinstance(v, str):
        return 8, texto(v)
    if isinstance(v, bytes):
        return 7, struct.pack(">i", len(v)) + v
    if isinstance(v, dict):
        corpo = b"".join(bytes([tag(x)[0]]) + texto(k) + tag(x)[1] for k, x in v.items())
        return 10, corpo + b"\0"
    if v and isinstance(v[0], int):
        return 12, struct.pack(f">i{len(v)}q", len(v), *v)
    sub = tag(v[0])[0] if v else 0
    return 9, struct.pack(">bi", sub, len(v)) + b"".join(tag(x)[1] for x in v)


def raiz(v):
    return b"\x0a\0\0" + tag(v)[1]


def mca(chunks):
    """{índice: NBT}"""
    cabecalho, corpo = bytearray(8192), b""
    for i, dados in chunks.items():
        registro = zlib.compress(dados)
        struct.pack_into(">I", cabecalho, i * 4, ((2 + len(corpo) // 4096) << 8) | 1)
        corpo += (struct.pack(">IB", len(registro) + 1, 2) + registro).ljust(4096, b"\0")
    return bytes(cabecalho) + corpo


def comprimir(dados):
    try:
        from compression import zstd
        return zstd.compress(dados)
    except ImportError:
        return subprocess.run(["zstd", "-c"], input=dados, capture_output=True, check=True).stdout


def pump(chunks):
    """{índice: payload}"""
    cabecalho, corpo = bytearray(33 * 256), b""
    cabecalho[:8] = b"PUMP\0\0\0\1"
    for i, dados in chunks.items():
        registro = struct.pack(">IQ", len(dados), 0) + comprimir(dados)
        struct.pack_into(">II", cabecalho, 256 + i * 8, 33 + len(corpo) // 256, len(registro))
        corpo += registro.ljust(-(-len(registro) // 256) * 256, b"\0")
    return bytes(cabecalho) + corpo


def pchk(secoes, bes, dv=5141, iluminado=False, versao=4, status="full"):
    """secoes: [(bloco da posição 0, bioma, céu ou None)]; o resto do cubo é ar. v1 usa IDs."""
    out = b"PCHK" + struct.pack(">BiiiiBBQ", versao, dv, 0, 0, 0, c.STATUS.index(status), int(iluminado), 0)
    nomes = ["minecraft:air"] + sorted({b for b, _, _ in secoes} - {"minecraft:air"})
    biomas = sorted({b for _, b, _ in secoes})
    if versao == 4:
        out += b"\0" + struct.pack(">H", len(nomes)) + b"".join(texto(n) + b"\0" for n in nomes)
        out += struct.pack(">H", len(biomas)) + b"".join(map(texto, biomas)) + struct.pack(">HH", 0, 0)
    out += struct.pack(">H", len(secoes))
    for bloco, bioma, ceu in secoes:
        ids = [0, nomes.index(bloco)]
        indices = b"\1" + bytes(4095)
        if versao == 4:
            out += struct.pack(">BHHH", 1, 2, *ids) + indices + struct.pack(">BH", 0, biomas.index(bioma))
        else:
            out += struct.pack(">BHHHHH", 1, 2, ids[0], 4095, ids[1], 1) + indices + struct.pack(">BB", 0, 7)
        out += bytes([2 if ceu else 0]) + (ceu or b"")
    out += struct.pack(">II", 0, 0) + struct.pack(">I", len(bes))
    for be in bes:
        out += struct.pack(">I", len(raiz(be))) + raiz(be)
    return out


def bau(item):
    return {"id": "minecraft:chest", "x": 0, "y": 0, "z": 0,
            "Items": [{"Slot": ("b", 0), "id": item, "count": 1}]}


def chunk_nbt(secoes, bes, dv=5023, iluminado=False, status="full"):
    out = []
    for y, (bloco, bioma, ceu) in enumerate(secoes):
        s = {"Y": ("b", y), "biomes": {"palette": [bioma]},
             "block_states": {"palette": [{"Name": "minecraft:air"}, {"Name": bloco}], "data": [1] + [0] * 255}}
        if ceu:
            s["SkyLight"] = ceu
        out.append(s)
    return {"DataVersion": dv, "xPos": 0, "zPos": 0, "yPos": 0, "Status": f"minecraft:{status}",
            "isLightOn": ("b", int(iluminado)), "sections": out, "block_entities": bes}


def mundo(pasta, convertido=False, bloco="minecraft:stone", item="minecraft:diamond", bioma="minecraft:plains",
          chunks=(0,), entidades=("minecraft:apple",), dv_entidades=None, jogador=None, secoes=None,
          iluminado=False, status="full"):
    dv = 5141 if convertido else 5023
    pasta = Path(pasta)
    (pasta / DIM / "region").mkdir(parents=True)
    (pasta / DIM / "entities").mkdir()
    (pasta / "players/data").mkdir(parents=True)
    secoes = secoes or [(bloco, bioma, None)]
    if convertido:
        dados = pchk(secoes, [bau(item)], dv, iluminado, status=status)
        (pasta / DIM / "region/r.0.0.pump").write_bytes(pump({i: dados for i in chunks}))
    else:
        nbt = chunk_nbt(secoes, [bau(item)], dv, iluminado, status)
        if status == "terrain":
            nbt["Heightmaps"] = {"WORLD_SURFACE": [0]}
        dados = raiz(nbt)
        (pasta / DIM / "region/r.0.0.mca").write_bytes(mca({i: dados for i in chunks}))
    ents = [{"id": "minecraft:item", "UUID": bytes(16), "Item": {"id": e, "count": 1}} for e in entidades]
    payload = raiz({"DataVersion": dv_entidades or dv, "Position": [], "Entities": ents})
    ext, escrever = (".pump", pump) if convertido else (".mca", mca)
    (pasta / DIM / f"entities/r.0.0{ext}").write_bytes(escrever({0: payload}))
    (pasta / "level.dat").write_bytes(gzip.compress(raiz({"Data": {"DataVersion": dv}})))
    jogador = jogador or {"DataVersion": 5023, "Inventory": [{"id": "minecraft:apple"}]}
    (pasta / f"players/data/{UUID}.dat").write_bytes(gzip.compress(raiz(jogador)))
    return pasta


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp()).resolve()
        self.addCleanup(shutil.rmtree, self.tmp)


# ---------------------------------------------------------------- comparador

class Comparador(Base):
    def ruins(self, a=None, **mudanca):
        a = a or mundo(self.tmp / "antes")
        b = mundo(self.tmp / "depois", convertido=True, **mudanca)
        return c.comparar_mundos(a, b, processos=1).inesperadas()

    def test_igual(self):
        self.assertEqual(self.ruins(), {})

    def test_bloco_item_bioma(self):
        self.assertEqual(self.ruins(bloco="minecraft:dirt", item="minecraft:dirt", bioma="minecraft:desert"), {
            "bloco | minecraft:stone -> minecraft:dirt": 1,
            "block entity minecraft:chest | Items[].id | valor mudou": 1,
            "bioma | minecraft:plains -> minecraft:desert": 64})

    def test_chunk_sumido(self):
        self.assertIn(f"{DIM}/region | chunk | sumiu", self.ruins(chunks=()))

    def test_entidade_alterada(self):
        self.assertEqual(self.ruins(entidades=("minecraft:dirt",)),
                         {"entidade minecraft:item | Item.id | valor mudou": 1})

    def test_entidade_sumida_e_sem_upgrade(self):
        ruins = self.ruins(entidades=(), dv_entidades=5023)
        self.assertIn("entidade | minecraft:item | sumiu", ruins)
        self.assertIn("entidades | DataVersion do depois diferente da do level.dat", ruins)

    def test_jogador(self):
        ruins = self.ruins(jogador={"Inventory": [{"id": "minecraft:dirt"}]})
        self.assertEqual(sorted(ruins), [f"players/data/<uuid>.dat | {k}" for k in
                                         ("DataVersion | sumiu", "Inventory[].id | valor mudou")])

    def test_conquista_com_versao_velha(self):
        a, b = mundo(self.tmp / "a"), mundo(self.tmp / "b", convertido=True)
        for w in (a, b):
            (w / "players/advancements").mkdir()
            (w / f"players/advancements/{UUID}.json").write_text(json.dumps({"DataVersion": 5023}))
        self.assertIn("players/advancements | DataVersion diferente da do level.dat: o servidor recusa o arquivo",
                      c.comparar_mundos(a, b, processos=1).inesperadas())

    def test_depois_nao_convertido(self):
        a, b = mundo(self.tmp / "a"), mundo(self.tmp / "b")
        ruins = c.comparar_mundos(a, b, processos=1).inesperadas()
        self.assertIn("chunk | depois não é PCHK v4", ruins)
        self.assertIn("chunk | nenhum mudou de DataVersion: o depois não foi convertido", ruins)

    def test_mesmo_diretorio(self):
        a = mundo(self.tmp / "a", convertido=True)
        os.symlink(a, self.tmp / "link")
        with self.assertRaises(SystemExit):
            c.comparar_mundos(a, self.tmp / "link", processos=1)

    def test_entrada_invalida_no_pump(self):
        a = mundo(self.tmp / "antes", convertido=True)
        p = a / DIM / "region/r.0.0.pump"
        dados = bytearray(p.read_bytes())
        struct.pack_into(">II", dados, 256 + 8, 9999, 10)
        p.write_bytes(dados)
        self.assertTrue(any(k.startswith("ERRO ao ler") for k in self.ruins(a)))

    def test_ceu_so_e_esperado_no_escuro_e_no_ar(self):
        ar, pedra, bioma = "minecraft:air", "minecraft:stone", "minecraft:plains"

        def ruins(nome, de_cima, iluminado):
            antes = [(pedra, bioma, ESCURO), (de_cima, bioma, None)]
            depois = [antes[0], (de_cima, bioma, b"\xff" * 2048)]
            a = mundo(self.tmp / f"{nome}a", secoes=antes, iluminado=iluminado)
            b = mundo(self.tmp / f"{nome}b", convertido=True, secoes=depois, iluminado=iluminado)
            return c.comparar_mundos(a, b, processos=1).inesperadas()

        self.assertEqual(ruins("ar", ar, False), {})
        self.assertIn("luz | SkyLight virou 15 em seção com bloco nela ou acima", ruins("pedra", pedra, False))
        self.assertTrue(ruins("aceso", ar, True))

    def test_terrain_sem_heightmaps_tem_categoria_propria(self):
        a = mundo(self.tmp / "a", status="terrain")
        rel = c.comparar_mundos(a, mundo(self.tmp / "b", convertido=True, status="terrain"), processos=1)
        self.assertEqual(rel.difs["chunk | status terrain | Heightmaps sumiu"], 1)
        self.assertNotIn("chunk | Heightmaps.WORLD_SURFACE | sumiu", rel.difs)
        self.assertEqual(rel.inesperadas(), {})

    def test_tempo_do_mundo_so_anda_para_a_frente(self):
        for nome, depois, ruim in (("andou", 102, False), ("voltou", 0, True), ("saltou", 10**7, True)):
            a, b = mundo(self.tmp / f"{nome}a"), mundo(self.tmp / f"{nome}b", convertido=True)
            for w, dv, t in ((a, 5023, 100), (b, 5141, depois)):
                (w / "level.dat").write_bytes(gzip.compress(raiz({"Data": {"DataVersion": dv, "Time": t}})))
            ruins = c.comparar_mundos(a, b, processos=1).inesperadas()
            self.assertEqual("level.dat | Data.Time | valor mudou" in ruins, ruim, (nome, ruins))

    def test_mcc_no_depois(self):
        a, b = mundo(self.tmp / "a"), mundo(self.tmp / "b", convertido=True)
        (b / DIM / "region/c.0.0.mcc").write_bytes(b"x")
        self.assertIn(f"{DIM}/region | arquivo .mcc no depois",
                      c.comparar_mundos(a, b, processos=1).inesperadas())

    def test_indices_truncados(self):
        with self.assertRaises(AssertionError):
            c.cubo({"palette": ["a", "b"], "data": (12, bytes(8))}, str, 4, 4096)

    def test_ticks_de_fluido_renomeado(self):
        a = {(0, 0, 0, 1, 0, "minecraft:flowing_water"): 1, (0, 0, 0, 1, 0, "minecraft:water"): 1}
        chunk = {"pos": (0, 0), "DataVersion": 1, "status": "full", "InhabitedTime": 0, "isLightOn": True,
                 "secoes": {}, "block_ticks": c.collections.Counter(), "be": {}, "PumpkinCustomData": {},
                 "extra": {}, "Heightmaps": {}}
        for depois, ruim in (({(0, 0, 0, 1, 0, "minecraft:water"): 1}, False), ({}, True)):
            rel = c.Relatorio()
            c.comparar_chunk(chunk | {"fluid_ticks": c.collections.Counter(a)},
                             chunk | {"fluid_ticks": c.collections.Counter(depois)}, "", rel)
            self.assertEqual(bool(rel.inesperadas()), ruim, rel.difs)


class Leitor(unittest.TestCase):
    def test_pchk_v4(self):
        ch = c.chunk_pump(pchk([("minecraft:stone", "minecraft:plains", ESCURO)], [bau("minecraft:apple")]), None)
        (pal, idx), bioma, _, ceu = ch["secoes"][0]
        self.assertEqual((pal[idx[0]], pal[idx[1]], bioma[0][0], ceu),
                         ("minecraft:stone", "minecraft:air", "minecraft:plains", ESCURO))
        self.assertEqual(ch["be"][(0, 0, 0)]["Items"][0]["id"], "minecraft:apple")

    def test_pchk_v1_usa_as_tabelas(self):
        estados = {0: "minecraft:air", 1: "minecraft:stone"}
        dados = pchk([("minecraft:stone", "x", None)], [], dv=5023, versao=1)
        ch = c.chunk_pump(dados, lambda: (estados, {}, {}, {7: "minecraft:plains"}))
        (pal, idx), bioma, _, _ = ch["secoes"][0]
        self.assertEqual((pal[idx[0]], bioma[0][0], ch["DataVersion"]), ("minecraft:stone", "minecraft:plains", 5023))


class Esperadas(unittest.TestCase):
    def test_classificacao(self):
        esperadas = [
            "chunk | DataVersion | valor mudou", "entidades | DataVersion | valor mudou",
            "level.dat | Data.DataVersion | valor mudou", "level.dat_old | Data.Version.Name | valor mudou",
            "level.dat | Data.LastPlayed | valor mudou", "data/minecraft/weather.dat | DataVersion | valor mudou",
            "data/minecraft/world_clocks.dat | data.minecraft:overworld.total_ticks | valor mudou",
            "dimensions/minecraft/the_end/data/minecraft/raids.dat | data.tick | valor mudou",
            "data/minecraft/wandering_trader.dat | data.spawn_delay | valor mudou",
            "data/minecraft/maps/last_id.dat | arquivo novo",
            "dimensions/minecraft/the_end/data/minecraft/ender_dragon_fight.dat | arquivo novo"]
        inesperadas = [
            "players/advancements | DataVersion diferente da do level.dat: o servidor recusa o arquivo",
            "players/data/<uuid>.dat | DataVersion | sumiu", "players/data/<uuid>.dat | DataVersion | valor mudou",
            "chunk | DataVersion do depois diferente da do level.dat", "level.dat | Data.DataVersion | sumiu",
            "data/minecraft/scoreboard.dat | data.DataVersion | sumiu", "chunk | Heightmaps.X | novo",
            "data/minecraft/maps/0.dat | arquivo sumiu", "data/minecraft/scoreboard.dat | arquivo novo",
            "block entity minecraft:chest | DataVersion | valor mudou", "level.dat | Data.SpawnX | valor mudou"]
        rel = c.Relatorio()
        for k in esperadas + inesperadas:
            rel.dif(k, "")
        self.assertEqual(sorted(rel.inesperadas()), sorted(inesperadas))


class Luz(Base):
    def test_secao_escura_com_bloco_ganha_zeros(self):
        import preparar_luz
        pedra, bioma = "minecraft:stone", "minecraft:plains"
        secoes = [(pedra, bioma, ESCURO), (pedra, bioma, None), ("minecraft:air", bioma, None)]
        for nome, iluminado, mudados in (("escuro", False, 1), ("aceso", True, 0)):
            w = mundo(self.tmp / nome, secoes=secoes, iluminado=iluminado)
            self.assertEqual(preparar_luz.preparar(w, 1), mudados)
            lido = c.chunk_anvil(c.nbt(c.ler_regiao(w / DIM / "region/r.0.0.mca")[0]))["secoes"]
            self.assertEqual(lido[1][3], None if iluminado else (7, ESCURO)[1])
            self.assertIsNone(lido[2][3])  # só ar: a master pode abrir o céu
            self.assertEqual(lido[1][0][0], ("minecraft:air", pedra))


# ---------------------------------------------------------------- converter_mundo.sh

class Script(Base):
    """Binários falsos: o "26.3" mexe em world/ e o "26.4.1" troca pelo mundo pronto."""

    def setUp(self):
        super().setUp()
        self.orig = mundo(self.tmp / "orig")
        (self.orig / "marca").write_text("original")
        self.pronto = mundo(self.tmp / "pronto", convertido=True)
        (self.pronto / "marca").write_text("original")
        self.bin("p263", 'echo "Converted 1 region(s) (1 chunk(s)) to anvil format"; echo mexido > world/marca')
        self.p264(self.pronto)

    def bin(self, nome, corpo):
        p = self.tmp / nome
        p.write_text(f"#!/bin/sh\n{corpo}\n")
        p.chmod(0o755)

    def p264(self, pronto):
        self.bin("p264", f'rm -rf world; cp -R "{pronto}" world; echo "Started server"; read linha')

    def converter(self, origem, destino="novo", **env):
        env = {**os.environ, "PUMPKIN_263": "p263", "PUMPKIN_264": "p264", "FONTE_PUMPKIN": ".", **env}
        # caminhos relativos de propósito: o script muda de pasta
        return subprocess.run([TOOLS / "converter_mundo.sh", origem, destino], cwd=self.tmp, env=env,
                              capture_output=True, text=True, timeout=120)

    def test_conversao_boa_sai_zero_com_manifesto(self):
        r = self.converter("orig")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        r = subprocess.run(["shasum", "-a", "256", "-c", "../manifesto.sha256"], cwd=self.tmp / "novo/world",
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)

    def test_avisa_chunks_terrain(self):
        self.assertNotIn("ATENÇÃO", self.converter("orig", "limpo").stderr)
        origem = mundo(self.tmp / "t", status="terrain")
        self.p264(mundo(self.tmp / "tp", convertido=True, status="terrain"))
        (origem / "marca").write_text("original")
        (self.tmp / "tp/marca").write_text("original")
        r = self.converter("t")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("ATENÇÃO: 1 chunk(s) em status terrain", r.stderr)

    def test_perda_sai_diferente_de_zero(self):
        self.p264(mundo(self.tmp / "ruim", convertido=True, item="minecraft:dirt"))
        r = self.converter("orig")
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
        self.assertFalse((self.tmp / "novo/manifesto.sha256").exists())

    def test_origem_que_e_link_nao_e_alterada(self):
        os.symlink(self.orig, self.tmp / "world")
        r = self.converter("world")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual((self.orig / "marca").read_text(), "original")
        self.assertFalse((self.tmp / "novo/world").is_symlink())

    def test_link_dentro_do_mundo(self):
        os.symlink(self.pronto, self.orig / "fora")
        r = self.converter("orig")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("link simbólico", r.stderr)

    def test_destino_dentro_da_origem(self):
        r = self.converter("orig", "orig/novo")
        self.assertIn("dentro do mundo", r.stderr)
        self.assertFalse((self.orig / "novo").exists())

    def test_pouco_disco(self):
        r = self.converter("orig", LIVRE_KB="1")
        self.assertIn("pouco disco", r.stderr)
        self.assertFalse((self.tmp / "novo").exists())

    def test_entrada_invalida_no_26_3(self):
        self.bin("p263", 'echo "Pump region x has an invalid entry at index 1"; '
                         'echo "Converted 1 region(s) to anvil format"')
        self.assertNotEqual(self.converter("orig").returncode, 0)

    def test_sobrou_anvil_nas_entidades(self):
        shutil.copy(self.orig / DIM / "entities/r.0.0.mca", self.pronto / DIM / "entities/r.1.0.mca")
        r = self.converter("orig")
        self.assertIn("sobrou região anvil", r.stderr)

    def test_master_que_nao_sobe(self):
        self.bin("p264", "exec sleep 30")
        r = self.converter("orig", ESPERA="2")
        self.assertIn("não subiu", r.stderr)


if __name__ == "__main__":
    unittest.main()
