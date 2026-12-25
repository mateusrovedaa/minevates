#!/usr/bin/env python3
"""Compara dois mundos do Pumpkin (antes e depois de converter). Só leitura.

    python3 tools/comparar_mundo.py ANTES DEPOIS --fonte263 /caminho/do/Pumpkin

Lê direto .pump (PCHK v1 a v4) e .mca, sem passar pelo conversor do Pumpkin.
--fonte263 é um clone do Pumpkin: os .pump antigos guardam IDs numéricos, e as
tabelas vêm de `git show REV:...`. Precisa de Python 3.14+ ou do comando zstd.

Saída 0 só quando não há diferença inesperada. A saída tem contagens e nomes de
tags; --exemplos N mostra onde (dado de jogador: não publique).
"""

import argparse
import collections
import gzip
import json
import re
import struct
import subprocess
import sys
import zlib
from concurrent.futures import ProcessPoolExecutor
from functools import lru_cache
from pathlib import Path

try:
    from compression import zstd

    unzstd = zstd.decompress
except ImportError:

    def unzstd(data):
        return subprocess.run(["zstd", "-dc"], input=data, capture_output=True, check=True).stdout


REV_263 = "5a392a8e4"
STATUS = ["empty", "structure_starts", "structure_references", "biomes", "terrain", "features",
          "initialize_light", "light", "spawn", "full", "noise_biomes"]
FLUIDOS_RENOMEADOS = {"minecraft:flowing_water": "minecraft:water", "minecraft:flowing_lava": "minecraft:lava"}

# (regex sobre a categoria inteira, motivo). Ancoradas: o que não casar exatamente é inesperado.
ARQUIVOS_DV = r"(level\.dat(_old)?|data/minecraft/\w+\.dat|dimensions/minecraft/\w+/data/minecraft/\w+\.dat)"
ESPERADAS = [
    # datafix
    (r"^(chunk|entidades) \| DataVersion \| valor mudou$", "datafix atualiza a DataVersion"),
    (rf"^{ARQUIVOS_DV} \| ([Dd]ata\.)?DataVersion \| valor mudou$", "datafix atualiza a DataVersion"),
    (r"^chunk \| Heightmaps\.\w+ \| sumiu$", "datafix v5138 apaga os heightmaps; o servidor recalcula"),
    (r"^chunk \| status terrain \| Heightmaps sumiu$",
     "a master não recalcula abaixo de Carvers (céu 15 nas cavernas): EXIGE o binário 26.4.1 com o patch"),
    (r"^chunk \| extra\.retrogen \| novo$", "datafix v5116"),
    (r"^chunk \| status \| biomes -> noise_biomes$", "datafix v5116 renomeia o status"),
    (r"^tick \| fluid_ticks \| flowing e parado no mesmo bloco viraram um$",
     "datafix v5123: dois agendamentos do mesmo fluido no mesmo bloco"),
    (r"^luz \| SkyLight sem array, só ar na seção e acima, virou céu aberto$",
     "restore_open_sky (chunk/format/mod.rs), como o vanilla lê"),
    # o que o servidor muda só por ter ligado e desligado
    (r"^level\.dat(_old)? \| Data\.LastPlayed \| valor mudou$", "o servidor ligou"),
    (r"^level\.dat(_old)? \| Data\.Time \| andou$", "o servidor tickou entre ligar e parar"),
    (r"^level\.dat(_old)? \| Data\.Version\.(Name|Id) \| valor mudou$", "versão do servidor que gravou"),
    (r"^data/minecraft/world_clocks\.dat \| data\.minecraft:overworld\.total_ticks \| valor mudou$",
     "o relógio andou"),
    (r"^dimensions/minecraft/\w+/data/minecraft/raids\.dat \| data\.tick \| valor mudou$", "o tick das raids andou"),
    (r"^data/minecraft/wandering_trader\.dat \| data\.spawn_delay \| valor mudou$",
     "o contador do vendedor ambulante andou"),
    (r"^data/minecraft/maps/last_id\.dat \| arquivo novo$", "a master passa a gravar o último id de mapa"),
    (r"^dimensions/minecraft/the_end/data/minecraft/ender_dragon_fight\.dat \| arquivo novo$",
     "a master passa a gravar o estado do dragão (o 26.3 recriava a cada boot)"),
]


# ---------------------------------------------------------------- NBT

_FMT = {1: ">b", 2: ">h", 3: ">i", 4: ">q", 5: ">f", 6: ">d"}
_ARRAY = {7: 1, 11: 4, 12: 8}


def _payload(buf, pos, tipo):
    """Devolve (valor, nova posição). Escalares viram (tipo, valor): Byte 1 != Int 1."""
    if tipo in _FMT:
        fmt = _FMT[tipo]
        return (tipo, struct.unpack_from(fmt, buf, pos)[0]), pos + struct.calcsize(fmt)
    if tipo == 8:
        n = struct.unpack_from(">H", buf, pos)[0]
        return buf[pos + 2:pos + 2 + n].decode("utf-8", "surrogatepass"), pos + 2 + n
    if tipo in _ARRAY:
        n = struct.unpack_from(">i", buf, pos)[0] * _ARRAY[tipo]
        return (tipo, bytes(buf[pos + 4:pos + 4 + n])), pos + 4 + n
    if tipo == 9:
        sub, n = struct.unpack_from(">bi", buf, pos)
        pos += 5
        out = []
        for _ in range(max(n, 0)):
            v, pos = _payload(buf, pos, sub)
            out.append(v)
        return out, pos
    if tipo == 10:
        out = {}
        while True:
            sub = buf[pos]
            pos += 1
            if sub == 0:
                return out, pos
            nome, pos = _payload(buf, pos, 8)
            out[nome], pos = _payload(buf, pos, sub)
    raise ValueError(f"tag NBT desconhecida {tipo}")


def nbt(buf, com_nome=None):
    """Raiz NBT. Pumpkin escreve com e sem nome na raiz; `com_nome=None` adivinha."""
    if buf[0] != 10:
        raise ValueError("raiz NBT não é compound")
    if com_nome is None:
        com_nome = buf[1:3] == b"\0\0"
    pos = 1
    if com_nome:
        pos += 2 + struct.unpack_from(">H", buf, 1)[0]
    valor, fim = _payload(buf, pos, 10)
    if fim != len(buf):
        raise ValueError("sobrou byte depois do NBT")
    return valor


def val(tag, padrao=None):
    return tag[1] if isinstance(tag, tuple) else (padrao if tag is None else tag)


# ---------------------------------------------------------------- tabelas 26.3

@lru_cache
def tabelas(fonte, rev):
    """IDs numéricos do 26.3: estado de bloco, bloco, fluido e bioma -> nome."""
    def show(caminho):
        return subprocess.run(["git", "-C", fonte, "show", f"{rev}:{caminho}"],
                              capture_output=True, check=True).stdout.decode()

    blocos = json.loads(show("assets/blocks.json"))["blocks"]
    props = {p["hash_key"]: p for p in json.loads(show("assets/properties.json"))}
    estados, por_bloco = {}, {}
    for b in blocos:
        nome = "minecraft:" + b["name"]
        por_bloco[b["id"]] = nome
        combos = [""]
        for h in b["properties"]:
            p = props[h]
            if p["type"] == "boolean":
                valores = ["true", "false"]
            elif p["type"] == "enum":
                valores = p["values"]
            else:
                valores = [str(i) for i in range(p["min"], p["max"] + 1)]
            combos = [f"{c},{p['serialized_name']}={v}" for c in combos for v in valores]
        ids = sorted(s["id"] for s in b["states"])
        assert len(ids) == len(combos) and ids[-1] - ids[0] == len(ids) - 1, nome
        for i, c in zip(ids, combos):
            estados[i] = estado(nome, dict(kv.split("=") for kv in c.split(",") if kv))
    fluidos = {f["id"]: "minecraft:" + f["name"] for f in json.loads(show("assets/fluids.json"))}
    biomas = {int(i): "minecraft:" + n for i, n in re.findall(
        r'id: (\d+)(?:u8)?,\s*registry_id: "([a-z_]+)"',
        show("crates/pumpkin-data/src/generated/biome.rs"))}
    assert biomas, "tabela de biomas vazia"
    return estados, por_bloco, fluidos, biomas


def estado(nome, props):
    nome = nome if ":" in nome else "minecraft:" + nome
    if not props:
        return nome
    return nome + "[" + ",".join(f"{k}={props[k]}" for k in sorted(props)) + "]"


# ---------------------------------------------------------------- contêineres

def lz4_bloco(src, out):
    """Um bloco LZ4 cru, acrescentado a `out`."""
    i = 0
    while i < len(src):
        token = src[i]
        i += 1
        n = token >> 4
        if n == 15:
            while True:
                n += src[i]
                i += 1
                if src[i - 1] != 255:
                    break
        out += src[i:i + n]
        i += n
        if i >= len(src):
            return
        volta = src[i] | src[i + 1] << 8
        i += 2
        n = token & 15
        if n == 15:
            while True:
                n += src[i]
                i += 1
                if src[i - 1] != 255:
                    break
        n += 4
        ini = len(out) - volta
        assert 0 < volta and ini >= 0, "LZ4 corrompido"
        if volta >= n:
            out += out[ini:ini + n]
        else:
            out += (out[ini:] * (n // volta + 1))[:n]


def lz4_java(dados):
    """Formato LZ4BlockOutputStream (compressão 4 do Anvil), que o Pumpkin usa por padrão."""
    out, p = bytearray(), 0
    while p < len(dados):
        assert dados[p:p + 8] == b"LZ4Block", "LZ4: assinatura inválida"
        metodo = dados[p + 8] & 0xF0
        n, tam = struct.unpack_from("<II", dados, p + 9)
        p += 21
        if tam == 0:
            break
        bloco = bytearray()
        if metodo == 0x10:
            bloco += dados[p:p + n]
        else:
            lz4_bloco(dados[p:p + n], bloco)
        assert len(bloco) == tam, "LZ4: tamanho errado"
        out += bloco
        p += n
    return bytes(out)


def ler_regiao(caminho):
    """{índice: payload descomprimido}. Qualquer entrada ilegível é erro, nunca pulada."""
    dados = caminho.read_bytes()
    if not dados:
        return {}
    out = {}
    if caminho.suffix == ".pump":
        assert dados[:8] == b"PUMP\0\0\0\1", f"assinatura .pump inválida: {caminho}"
        for i in range(1024):
            off, n = struct.unpack_from(">II", dados, 256 + i * 8)
            if off == 0 and n == 0:
                continue
            ini = off * 256
            if off < 33 or n == 0 or ini + n > len(dados):
                raise ValueError(f"entrada inválida no .pump {caminho}")
            tam = struct.unpack_from(">I", dados, ini)[0]
            bruto = unzstd(dados[ini + 12:ini + n])
            assert len(bruto) == tam, f"tamanho errado em {caminho}"
            out[i] = bruto
    else:
        rx, rz = map(int, caminho.name.split(".")[1:3])
        for i in range(1024):
            loc = struct.unpack_from(">I", dados, i * 4)[0]
            if loc == 0:
                continue
            ini = (loc >> 8) * 4096
            n, comp = struct.unpack_from(">IB", dados, ini)
            corpo = dados[ini + 5:ini + 4 + n]
            if comp & 0x80:
                corpo = caminho.with_name(f"c.{rx * 32 + i % 32}.{rz * 32 + i // 32}.mcc").read_bytes()
                comp &= 0x7F
            if comp == 1:
                corpo = gzip.decompress(corpo)
            elif comp == 2:
                corpo = zlib.decompress(corpo)
            elif comp == 4:
                corpo = lz4_java(corpo)
            elif comp != 3:
                raise ValueError(f"compressão {comp} não suportada em {caminho}")
            out[i] = corpo
    return out


# ---------------------------------------------------------------- chunk

class Leitor:
    def __init__(self, buf):
        self.b, self.p = buf, 0

    def ler(self, fmt):
        v = struct.unpack_from(">" + fmt, self.b, self.p)
        self.p += struct.calcsize(">" + fmt)
        return v if len(v) > 1 else v[0]

    def bytes(self, n):
        assert self.p + n <= len(self.b), "fim inesperado do chunk"
        v = self.b[self.p:self.p + n]
        self.p += n
        return v

    def texto(self):
        return self.bytes(self.ler("H")).decode()


def chunk_pump(buf, tab):
    """PCHK v1-v4; `tab()` dá as tabelas do 26.3. Cubo = (paleta de nomes, índices ou None se o cubo é de um só)."""
    r = Leitor(buf)
    assert r.bytes(4) == b"PCHK"
    ver, dv, x, z, min_y, status, flags, habitado = r.ler("BiiiiBBQ")
    assert 1 <= ver <= 4, f"PCHK v{ver}"
    alturas = {}
    if ver == 4:
        for _ in range(r.ler("B")):
            tipo, n = r.ler("BH")
            alturas[{0: "WORLD_SURFACE", 4: "MOTION_BLOCKING", 5: "MOTION_BLOCKING_NO_LEAVES"}[tipo]] = (12, r.bytes(n * 8))
        estados = []
        for _ in range(r.ler("H")):
            nome = r.texto()
            estados.append(estado(nome, {r.texto(): r.texto() for _ in range(r.ler("B"))}))
        biomas = [r.texto() for _ in range(r.ler("H"))]
        t_blocos = [r.texto() for _ in range(r.ler("H"))]
        t_fluidos = [r.texto() for _ in range(r.ler("H"))]
    else:
        estados, t_blocos, t_fluidos, biomas = tab()
        for bit, nome in ((2, "WORLD_SURFACE"), (4, "MOTION_BLOCKING"), (8, "MOTION_BLOCKING_NO_LEAVES")):
            if flags & bit:
                alturas[nome] = (12, r.bytes(37 * 8))
        if ver == 3:
            locais = {}
            for _ in range(r.ler("H")):
                i = r.ler("B")
                locais[i] = r.texto()
            biomas = locais
    secoes = {}
    for s in range(r.ler("H")):
        modo = r.ler("B")
        if modo == 0:
            blocos = ((estados[r.ler("H")],), None)
        elif modo == 1:
            n = r.ler("H")
            if ver == 4:
                pal = tuple(estados[r.ler("H")] for _ in range(n))
            else:
                pal = tuple(estados[r.ler("HH")[0]] for _ in range(n))
            blocos = (pal, r.bytes(4096))
        else:
            ids = r.ler("4096H")
            unicos = sorted(set(ids))
            pos = {v: i for i, v in enumerate(unicos)}
            blocos = (tuple(estados[v] for v in unicos), [pos[v] for v in ids])
        modo = r.ler("B")
        if modo == 0:
            bioma = ((biomas[r.ler("H" if ver == 4 else "B")],), None)
        else:
            n = r.ler("B")
            if ver == 4:
                pal = tuple(biomas[r.ler("H")] for _ in range(n))
                bioma = (pal, r.bytes(64))
            else:
                r.bytes(3 * n)  # paleta com contagens; o cubo guarda os IDs diretos
                ids = r.bytes(64)
                unicos = sorted(set(ids))
                pos = {v: i for i, v in enumerate(unicos)}
                bioma = (tuple(biomas[v] for v in unicos), bytes(pos[v] for v in ids))
        luz_flags = r.ler("B")
        luz = []
        for cheio, uniforme in ((1, 4), (2, 8)):
            if luz_flags & cheio:
                luz.append(r.bytes(2048))
            elif luz_flags & uniforme:
                luz.append(bytes([r.ler("B") * 17]) * 2048)
            else:
                luz.append(None)
        secoes[min_y // 16 + s] = (blocos, bioma, *luz)
    ticks = []
    for tabela in (t_blocos, t_fluidos):
        lista = collections.Counter()
        for _ in range(r.ler("I")):
            tx, ty, tz = r.ler("iii")
            atraso = r.ler("i" if ver == 4 else "B")
            prio, alvo = r.ler("bH")
            lista[(tx, ty, tz, atraso, prio, tabela[alvo])] += 1
        ticks.append(lista)

    def bloco_nbt():
        return nbt(r.bytes(r.ler("I")))

    entidades_bloco = [bloco_nbt() for _ in range(r.ler("I"))]
    proprios = bloco_nbt() if flags & 16 else {}
    extra = bloco_nbt() if flags & 32 else {}
    assert r.p == len(buf), "sobrou byte no chunk .pump"
    return {"pos": (x, z), "DataVersion": dv, "status": STATUS[status], "InhabitedTime": habitado,
            "isLightOn": bool(flags & 1), "secoes": secoes, "block_ticks": ticks[0], "fluid_ticks": ticks[1],
            "be": por_posicao(entidades_bloco), "PumpkinCustomData": proprios, "extra": extra,
            "Heightmaps": alturas}


def por_posicao(lista):
    out = {(val(e["x"]), val(e["y"]), val(e["z"])): e for e in lista}
    assert len(out) == len(lista), "duas block entities na mesma posição"
    return out


@lru_cache(maxsize=4096)
def desempacotar(dados, bits, n):
    longs = struct.unpack(f">{len(dados) // 8}Q", dados)
    por_long, mascara = 64 // bits, (1 << bits) - 1
    out = [(v >> (bits * i)) & mascara for v in longs for i in range(por_long)]
    assert len(out) >= n, "array de índices truncado"
    return tuple(out[:n])


def cubo(comp, nomear, minimo, n):
    pal = tuple(nomear(e) for e in comp["palette"])
    if len(pal) == 1:
        return pal, None
    bits = max(minimo, (len(pal) - 1).bit_length())
    return pal, desempacotar(comp["data"][1], bits, n)


def nome_estado(e):
    if isinstance(e, str):
        return estado(e, {})
    return estado(e["Name"] if "Name" in e else e["name"], e.get("Properties", e.get("properties", {})))


def chunk_anvil(raiz):
    secoes = {}
    for s in raiz.get("sections", []):
        blocos = cubo(s["block_states"], nome_estado, 4, 4096) if "block_states" in s else (("minecraft:air",), None)
        b = s.get("biomes", s.get("noise_biomes"))
        bioma = cubo(b, lambda x: x, 1, 64) if b else ((None,), None)
        secoes[val(s["Y"])] = (blocos, bioma, *(s[k][1] if k in s else None for k in ("BlockLight", "SkyLight")))
    ticks = []
    for chave in ("block_ticks", "fluid_ticks"):
        ticks.append(collections.Counter(
            (val(t["x"]), val(t["y"]), val(t["z"]), val(t["t"]), val(t["p"]), t["i"])
            for t in raiz.get(chave, [])))
    conhecidas = {"DataVersion", "xPos", "yPos", "zPos", "Status", "status", "Heightmaps", "sections",
                  "block_entities", "block_ticks", "fluid_ticks", "isLightOn", "InhabitedTime", "PumpkinCustomData"}
    status = raiz.get("status", raiz.get("Status", "minecraft:empty")).removeprefix("minecraft:")
    return {"pos": (val(raiz["xPos"]), val(raiz["zPos"])), "DataVersion": val(raiz["DataVersion"]),
            "status": status, "InhabitedTime": val(raiz.get("InhabitedTime"), 0),
            "isLightOn": bool(val(raiz.get("isLightOn"), 0)), "secoes": secoes,
            "block_ticks": ticks[0], "fluid_ticks": ticks[1], "be": por_posicao(raiz.get("block_entities", [])),
            "PumpkinCustomData": raiz.get("PumpkinCustomData", {}),
            "extra": {k: v for k, v in raiz.items() if k not in conhecidas},
            "Heightmaps": raiz.get("Heightmaps", {})}


# ---------------------------------------------------------------- diferenças

class Relatorio:
    def __init__(self, exemplos=0):
        self.difs = collections.Counter()
        self.visto = collections.Counter()
        self.onde = collections.defaultdict(list)
        self.exemplos = exemplos

    def dif(self, categoria, onde, n=1):
        self.difs[categoria] += n
        if len(self.onde[categoria]) < self.exemplos:
            self.onde[categoria].append(onde)

    def junta(self, outro):
        self.difs += outro.difs
        self.visto += outro.visto
        for k, v in outro.onde.items():
            self.onde[k] = (self.onde[k] + v)[:self.exemplos]

    def inesperadas(self):
        return {k: n for k, n in self.difs.items() if not any(re.search(p, k) for p, _ in ESPERADAS)}


def comparar(a, b, area, caminho, onde, rel):
    """Diferença recursiva; índices de lista não entram na categoria."""
    if a == b:
        return
    if isinstance(a, dict) and isinstance(b, dict):
        for k in a.keys() | b.keys():
            c = f"{caminho}.{k}" if caminho else k
            if k not in b:
                rel.dif(f"{area} | {c} | sumiu", onde)
            elif k not in a:
                rel.dif(f"{area} | {c} | novo", onde)
            else:
                comparar(a[k], b[k], area, c, onde, rel)
    elif isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            rel.dif(f"{area} | {caminho}[] | tamanho mudou", onde)
        for x, y in zip(a, b):
            comparar(x, y, area, caminho + "[]", onde, rel)
    else:
        rel.dif(f"{area} | {caminho} | valor mudou", onde)


def comparar_cubo(a, b, area, onde, rel):
    """Compara posição a posição sem expandir os cubos de um valor só."""
    (pa, ia), (pb, ib) = a, b
    n = 4096 if area == "bloco" else 64
    if ia is None and ib is None:
        if pa[0] != pb[0]:
            rel.dif(f"{area} | {pa[0]} -> {pb[0]}", onde, n)
        return
    ia, ib = ia or bytes(n), ib or bytes(n)
    ruins = {(i, j) for i, j in set(zip(ia, ib)) if pa[i] != pb[j]}
    if ruins:
        for par, c in collections.Counter(p for p in zip(ia, ib) if p in ruins).items():
            rel.dif(f"{area} | {pa[par[0]]} -> {pb[par[1]]}", onde, c)


VAZIA = ((("minecraft:air",), None), ((None,), None), None, None)


def _renomeados(ticks, chave):
    """Os dois lados no nome novo (datafix v5123), para o nome em si não contar como perda."""
    out = collections.Counter()
    for t, n in ticks.items():
        if chave == "fluid_ticks":
            t = (*t[:5], FLUIDOS_RENOMEADOS.get(t[5], t[5]))
        out[t] += n
    return out


def comparar_chunk(a, b, onde, rel):
    rel.visto["chunks"] += 1
    for k in ("pos", "DataVersion", "status", "InhabitedTime", "isLightOn"):
        if a[k] != b[k]:
            rel.dif(f"chunk | {k} | " + (f"{a[k]} -> {b[k]}" if k == "status" else "valor mudou"), onde)
    for y in a["secoes"].keys() | b["secoes"].keys():
        sa, sb = a["secoes"].get(y), b["secoes"].get(y)
        if sa is None or sb is None:
            rel.dif("chunk | seção | " + ("sumiu" if sb is None else "nova"), onde)
        rel.visto["seções"] += 1
        sa, sb = sa or VAZIA, sb or VAZIA
        comparar_cubo(sa[0], sb[0], "bloco", onde, rel)
        comparar_cubo(sa[1], sb[1], "bioma", onde, rel)
        for i, nome in ((2, "BlockLight"), (3, "SkyLight")):
            if sa[i] != sb[i]:
                vazio = (None, bytes(2048))
                if sa[i] is None and sb[i] == b"\xff" * 2048 and nome == "SkyLight" and not a["isLightOn"]:
                    coberto = any(n != "minecraft:air" for s, v in a["secoes"].items() if s >= y for n in v[0][0])
                    rel.dif("luz | SkyLight virou 15 em seção com bloco nela ou acima" if coberto
                            else "luz | SkyLight sem array, só ar na seção e acima, virou céu aberto", onde)
                elif sa[i] not in vazio or sb[i] not in vazio:
                    rel.dif(f"luz | {nome} da seção mudou", onde)
    for chave in ("block_ticks", "fluid_ticks"):
        antes, depois = (_renomeados(c[chave], chave) for c in (a, b))
        for t, n in a[chave].items():
            if chave == "fluid_ticks" and t[5] in FLUIDOS_RENOMEADOS and t not in b[chave]:
                rel.visto[f"tick renomeado {t[5]} -> {FLUIDOS_RENOMEADOS[t[5]]}"] += n
        if chave == "fluid_ticks":
            # o 26.3 agendava flowing_x e x no mesmo bloco; renomeados viram um só (o agendador não repete)
            for t in a[chave]:
                if t[5] in FLUIDOS_RENOMEADOS:
                    par = (*t[:5], FLUIDOS_RENOMEADOS[t[5]])
                    if par in a[chave] and depois[par] == 1 and antes[par] > 1:
                        rel.dif("tick | fluid_ticks | flowing e parado no mesmo bloco viraram um", onde, antes[par] - 1)
                        antes[par] = 1
        rel.visto[chave] += sum(antes.values())
        if faltam := sum((antes - depois).values()):
            rel.dif(f"tick | {chave} | sumiu ou mudou", onde, faltam)
        if sobram := sum((depois - antes).values()):
            rel.dif(f"tick | {chave} | novo ou mudou", onde, sobram)
    for pos in a["be"].keys() | b["be"].keys():
        x, y = a["be"].get(pos), b["be"].get(pos)
        tipo = (x or y).get("id", "?")
        rel.visto[f"block entity {tipo}"] += 1
        if x is None or y is None:
            rel.dif(f"block entity | {tipo} | " + ("sumiu" if y is None else "nova"), f"{onde} {pos}")
        else:
            comparar(x, y, f"block entity {tipo}", "", f"{onde} {pos}", rel)
    chaves = ("PumpkinCustomData", "extra", "Heightmaps")
    if a["status"] == "terrain" and not b["Heightmaps"]:
        rel.dif("chunk | status terrain | Heightmaps sumiu", onde)
        chaves = chaves[:2]
    for chave in chaves:
        rel.visto[f"chunk com {chave}"] += bool(a[chave])
        comparar(a[chave], b[chave], "chunk", chave, onde, rel)


def uuid(e):
    return e.get("UUID", (11, b""))[1] or repr(sorted(e.items()))


def comparar_entidades(a, b, onde, rel):
    for k in ("DataVersion", "Position"):
        if a.get(k) != b.get(k):
            rel.dif(f"entidades | {k} | valor mudou", onde)
    da = {uuid(e): e for e in a.get("Entities", [])}
    db = {uuid(e): e for e in b.get("Entities", [])}
    if len(da) != len(a.get("Entities", [])) or len(db) != len(b.get("Entities", [])):
        rel.dif("entidades | UUID repetido no mesmo chunk", onde)
    for k in da.keys() | db.keys():
        x, y = da.get(k), db.get(k)
        tipo = (x or y).get("id", "?")
        rel.visto[f"entidade {tipo}"] += 1
        if x is None or y is None:
            rel.dif(f"entidade | {tipo} | " + ("sumiu" if y is None else "nova"), onde)
        else:
            comparar(x, y, f"entidade {tipo}", "", onde, rel)


# ---------------------------------------------------------------- arquivos

IGNORAR = {"session.lock", ".DS_Store"}


def inventario(raiz):
    """{chave: caminho}. A região vale por qualquer extensão (.mca e .pump são o mesmo arquivo lógico)."""
    out, repetidas = {}, []
    for p in sorted(raiz.rglob("*")):
        if not p.is_file() or p.name in IGNORAR or p.suffix == ".mcc":
            continue
        chave = p.relative_to(raiz).as_posix()
        if p.suffix in (".mca", ".pump"):
            chave = chave.rsplit(".", 1)[0] + ".regiao"
            if chave in out:
                repetidas.append(chave)
        out[chave] = p
    return out, repetidas


def area_de(chave):
    """Dimensão/pasta, sem nomes de arquivo (jogadores são UUIDs)."""
    pastas = chave.split("/")[:-1]
    return "/".join(pastas) or chave


def comparar_arquivo(chave, pa, pb, tab, versao, rel):
    pasta = chave.split("/")[-2] if "/" in chave else ""
    if chave.endswith(".regiao"):
        ra, rb = ler_regiao(pa), ler_regiao(pb)
        area = area_de(chave)
        rel.visto[f"regiões {area}"] += 1
        rx, rz = map(int, pa.name.split(".")[1:3])
        for i in ra.keys() | rb.keys():
            onde = f"{area} chunk {rx * 32 + i % 32},{rz * 32 + i // 32}"
            if i not in ra or i not in rb:
                rel.dif(f"{area} | chunk | " + ("sumiu" if i not in rb else "novo"), onde)
                continue
            rel.visto[f"chunks {area}"] += 1
            if pasta == "region":
                ca, cb = (chunk_pump(x, tab) if x[:4] == b"PCHK" else chunk_anvil(nbt(x)) for x in (ra[i], rb[i]))
                if rb[i][:5] != b"PCHK\x04":
                    rel.dif("chunk | depois não é PCHK v4", onde)
                if cb["DataVersion"] != versao:
                    rel.dif("chunk | DataVersion do depois diferente da do level.dat", onde)
                comparar_chunk(ca, cb, onde, rel)
            elif pasta == "entities":
                ea, eb = nbt(ra[i]), nbt(rb[i])
                if val(eb.get("DataVersion")) != versao:
                    rel.dif("entidades | DataVersion do depois diferente da do level.dat", onde)
                comparar_entidades(ea, eb, onde, rel)
            else:
                rel.visto[f"chunks de {pasta}"] += 1
                comparar(nbt(ra[i]), nbt(rb[i]), pasta, "", onde, rel)
        return
    a, b = pa.read_bytes(), pb.read_bytes()
    area = area_de(chave)
    rel.visto[f"arquivos {area}"] += 1
    if a == b:
        return
    nome = pa.name
    rotulo = chave if not re.search(r"[0-9a-f]{8}-", nome) else f"{area}/<uuid>{pa.suffix}"
    if pa.suffix in (".dat", ".dat_old"):
        x, y = (nbt(gzip.decompress(v) if v[:2] == b"\x1f\x8b" else v) for v in (a, b))
        if nome.startswith("level.dat"):
            # o tempo do mundo só pode andar um pouco; voltar ou saltar continua "valor mudou"
            tx, ty = x.get("Data", {}).get("Time"), y.get("Data", {}).get("Time")
            if tx and ty and 0 < val(ty) - val(tx) <= 72000:
                rel.dif(f"{rotulo} | Data.Time | andou", chave)
                y["Data"]["Time"] = tx
        comparar(x, y, rotulo, "", chave, rel)
    elif pa.suffix == ".json":
        comparar(json.loads(a), json.loads(b), rotulo, "", chave, rel)
    else:
        rel.dif(f"{rotulo} | bytes mudaram", chave)


def _um(args):
    chave, pa, pb, fonte, rev, exemplos, versao = args
    rel = Relatorio(exemplos)
    try:
        def tab():
            assert fonte, "mundo .pump antigo: passe --fonte263"
            return tabelas(fonte, rev)

        comparar_arquivo(chave, pa, pb, tab, versao, rel)
    except Exception as e:  # um arquivo ilegível é uma diferença, não o fim do relatório
        rel.dif(f"ERRO ao ler {area_de(chave)} | {type(e).__name__}: {str(e)[:80]}", chave)
    return rel


def comparar_mundos(antes, depois, fonte=None, rev=REV_263, exemplos=0, processos=4):
    antes, depois = Path(antes), Path(depois)
    if antes.samefile(depois):
        raise SystemExit("antes e depois são o mesmo diretório")
    (a, rep_a), (b, rep_b) = inventario(antes), inventario(depois)
    assert a and b, "mundo vazio ou caminho errado"
    rel = Relatorio(exemplos)
    for lado, rep in (("antes", rep_a), ("depois", rep_b)):
        for chave in rep:
            rel.dif(f"{area_de(chave)} | região em .mca e .pump ao mesmo tempo ({lado})", chave)
    versao = val(nbt(gzip.decompress((depois / "level.dat").read_bytes()))["Data"]["DataVersion"])
    for chave, p in b.items():
        if chave.startswith("players/advancements/") and json.loads(p.read_bytes()).get("DataVersion", versao) != versao:
            rel.dif("players/advancements | DataVersion diferente da do level.dat: o servidor recusa o arquivo", chave)
    for p in depois.rglob("*.mcc"):
        rel.dif(f"{area_de(p.relative_to(depois).as_posix())} | arquivo .mcc no depois", str(p.relative_to(depois)))
    for chave in a.keys() ^ b.keys():
        # nome inteiro, menos quando é de jogador (UUID)
        onde = f"{area_de(chave)}/<uuid>" if re.search(r"[0-9a-f]{8}-", chave) else chave
        rotulo = f"{onde} | arquivo " + ("sumiu" if chave in a else "novo")
        if chave in a and chave.endswith(".regiao") and not ler_regiao(a[chave]):
            rotulo += " (região sem chunk)"
        rel.dif(rotulo, chave)
    trabalhos = [(k, a[k], b[k], fonte, rev, exemplos, versao) for k in sorted(a.keys() & b.keys())]
    with ProcessPoolExecutor(processos) as pool:
        for r in pool.map(_um, trabalhos, chunksize=1):
            rel.junta(r)
    if rel.visto["chunks"] and not rel.difs["chunk | DataVersion | valor mudou"]:
        rel.dif("chunk | nenhum mudou de DataVersion: o depois não foi convertido", str(depois))
    return rel


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("antes")
    ap.add_argument("depois")
    ap.add_argument("--fonte263", help="clone do Pumpkin com o commit do 26.3")
    ap.add_argument("--rev263", default=REV_263)
    ap.add_argument("--exemplos", type=int, default=0)
    ap.add_argument("-j", "--processos", type=int, default=4)
    args = ap.parse_args()
    rel = comparar_mundos(args.antes, args.depois, args.fonte263, args.rev263, args.exemplos, args.processos)
    print("== comparado")
    for k, n in sorted(rel.visto.items()):
        print(f"{n:>9}  {k}")
    ruins = rel.inesperadas()
    for titulo, difs in (("esperadas", {k: n for k, n in rel.difs.items() if k not in ruins}),
                         ("INESPERADAS", ruins)):
        print(f"== diferenças {titulo}: {len(difs)} tipo(s)")
        for k, n in sorted(difs.items(), key=lambda kv: -kv[1]):
            motivo = next((m for p, m in ESPERADAS if re.search(p, k)), "")
            print(f"{n:>9}  {k}" + (f"  [{motivo}]" if motivo else ""))
            for onde in rel.onde.get(k, []):
                print(f"{'':>11}ex.: {onde}")
    return 1 if ruins else 0


if __name__ == "__main__":
    sys.exit(main())
