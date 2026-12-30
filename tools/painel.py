#!/usr/bin/env python3
"""Painel do Minevates (Pterodactyl da End Hosting) pela API do cliente, sem navegador.

Chave da API: criada no painel (Conta > API Credentials) e guardada no Keychain do Mac:
    security add-generic-password -a "$USER" -s minevates-painel -w
(o comando pede a chave; ela nao aparece no terminal). Ou a variavel MINEVATES_PAINEL_KEY.

Comandos:
    painel.py status
    painel.py subir ARQUIVO DESTINO      sobe como DESTINO.novo e confere o sha256
    painel.py instalar DESTINO...        DESTINO -> DESTINO.bak-AAAA-MM-DD, DESTINO.novo -> DESTINO
    painel.py voltar DESTINO             desfaz o ultimo instalar desse arquivo
    painel.py reiniciar [--mesmo-com-jogadores]
    painel.py deploy ARQUIVO=DESTINO... [--reiniciar]   subir + instalar (+ reiniciar)
    painel.py backup [--pasta P] [--manter N]           baixa o backup mais novo do painel
    painel.py backup-novo [NOME]         faz um backup agora; no limite, apaga o mais velho antes
    painel.py baixar ORIGEM ARQUIVO      copia um arquivo do servidor para o Mac
    painel.py console [--esperar S] COMANDO...   roda comandos no console e mostra a resposta
                                         (precisa de websockets: uv run --with websockets painel.py console ...)

DESTINO e o caminho no servidor, por exemplo plugins/basics.wasm ou pumpkin.
"""

import argparse
import datetime
import hashlib
import json
import os
import re
import socket
import struct
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid

PAINEL = "https://mc.endhosting.com.br"
SERVIDOR = "3d407359"
UA = "minevates-painel/1"


def chave():
    k = os.environ.get("MINEVATES_PAINEL_KEY")
    if k:
        return k.strip()
    try:
        return subprocess.run(
            ["security", "find-generic-password", "-s", "minevates-painel", "-w"],
            capture_output=True, text=True, check=True,
        ).stdout.strip()
    except (subprocess.CalledProcessError, FileNotFoundError):
        sys.exit("Sem chave da API: veja o topo deste arquivo (Keychain 'minevates-painel').")


def api(metodo, caminho, corpo=None, bruto=False):
    url = f"{PAINEL}/api/client/servers/{SERVIDOR}{caminho}"
    dados = json.dumps(corpo).encode() if corpo is not None else None
    req = urllib.request.Request(url, data=dados, method=metodo, headers={
        "Authorization": f"Bearer {chave()}", "Accept": "application/json",
        "Content-Type": "application/json", "User-Agent": UA,
    })
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            texto = r.read()
    except urllib.error.HTTPError as e:
        sys.exit(f"{metodo} {caminho}: HTTP {e.code} {e.read()[:300]!r}")
    if bruto:
        return texto
    return json.loads(texto) if texto else None


def q(caminho):
    return urllib.parse.quote("/" + caminho.lstrip("/"), safe="")


def dividir(destino):
    destino = destino.lstrip("/")
    pasta, _, nome = destino.rpartition("/")
    return "/" + pasta, nome


def sha256_arquivo(caminho):
    h = hashlib.sha256()
    with open(caminho, "rb") as f:
        for bloco in iter(lambda: f.read(1 << 20), b""):
            h.update(bloco)
    return h.hexdigest()


def sha256_remoto(destino):
    url = api("GET", f"/files/download?file={q(destino)}")["attributes"]["url"]
    h = hashlib.sha256()
    with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": UA}), timeout=600) as r:
        for bloco in iter(lambda: r.read(1 << 20), b""):
            h.update(bloco)
    return h.hexdigest()


def arquivos(pasta):
    return {f["attributes"]["name"]: f["attributes"] for f in api("GET", f"/files/list?directory={q(pasta)}")["data"]}


# ---- comandos ----------------------------------------------------------------

def jogadores_online():
    """Quantos estao online, pela lista de servidores do proprio Minecraft (sem plugin)."""
    aloc = [a["attributes"] for a in api("GET", "?include=allocations")["attributes"]["relationships"]["allocations"]["data"]]
    a = next((x for x in aloc if x.get("is_default")), aloc[0])
    host, porta = a.get("ip_alias") or a["ip"], a["port"]

    def varint(n):
        out = b""
        while True:
            b = n & 0x7F
            n >>= 7
            out += bytes([b | (0x80 if n else 0)])
            if not n:
                return out

    def ler_varint(s):
        n = 0
        for i in range(5):
            b = s.recv(1)[0]
            n |= (b & 0x7F) << (7 * i)
            if not b & 0x80:
                return n
        raise ValueError("varint")

    port = porta
    with socket.create_connection((host, port), timeout=10) as s:
        h = host.encode()
        hand = b"\x00" + varint(774) + varint(len(h)) + h + struct.pack(">H", port) + varint(1)
        s.sendall(varint(len(hand)) + hand + b"\x01\x00")
        ler_varint(s)
        ler_varint(s)
        n = ler_varint(s)
        dados = b""
        while len(dados) < n:
            dados += s.recv(n - len(dados))
    return json.loads(dados)["players"]["online"]


def status(_a=None):
    r = api("GET", "/resources")["attributes"]
    up = r["resources"]["uptime"] // 1000
    print(f"Estado: {r['current_state']}, ligado ha {up // 3600}h{up % 3600 // 60:02d}, "
          f"memoria {r['resources']['memory_bytes'] / 1e9:.2f} GB, disco {r['resources']['disk_bytes'] / 1e9:.2f} GB")
    if r["current_state"] == "running":
        print(f"Jogadores online: {jogadores_online()}")


def enviar(caminho, pasta, nome):
    """Upload de um arquivo local para PASTA/NOME no painel."""
    url = api("GET", "/files/upload")["attributes"]["url"] + "&directory=" + urllib.parse.quote(pasta)
    limite = "----minevates" + uuid.uuid4().hex
    with open(caminho, "rb") as f:
        conteudo = f.read()
    corpo = (f"--{limite}\r\nContent-Disposition: form-data; name=\"files\"; filename=\"{nome}\"\r\n"
             f"Content-Type: application/octet-stream\r\n\r\n").encode() + conteudo + f"\r\n--{limite}--\r\n".encode()
    req = urllib.request.Request(url, data=corpo, method="POST", headers={
        "Content-Type": f"multipart/form-data; boundary={limite}", "User-Agent": UA})
    inicio = time.time()
    with urllib.request.urlopen(req, timeout=1800):
        pass
    print(f"  enviado {nome}: {len(conteudo) / 1e6:.1f} MB em {time.time() - inicio:.0f} s")


def subir(arquivo, destino):
    pasta, nome = dividir(destino)
    novo = nome + ".novo"
    local = sha256_arquivo(arquivo)
    tamanho = os.path.getsize(arquivo)
    if tamanho < 10_000_000:
        enviar(arquivo, pasta, novo)
        remoto = sha256_remoto(f"{pasta}/{novo}")
        if remoto != local:
            sys.exit(f"ERRO: {pasta}/{novo} chegou diferente ({remoto[:12]} != {local[:12]})")
        print(f"{pasta.rstrip('/')}/{novo}: {tamanho} bytes, sha256 {local[:16]}... conferido")
        return
    # Arquivo grande (o binario, 120 MB): vai como .tar.gz (~3x menor) e o painel descompacta.
    # O gzip confere a integridade ao descompactar; aqui conferimos o tamanho (o sha exigiria
    # baixar tudo de volta).
    import tarfile
    import tempfile
    with tempfile.TemporaryDirectory() as tmp:
        tgz = os.path.join(tmp, novo + ".tar.gz")
        with tarfile.open(tgz, "w:gz") as tar:
            tar.add(arquivo, arcname=novo)
        enviar(tgz, pasta, novo + ".tar.gz")
    api("POST", "/files/decompress", {"root": pasta, "file": novo + ".tar.gz"})
    api("POST", "/files/delete", {"root": pasta, "files": [novo + ".tar.gz"]})
    remoto = arquivos(pasta).get(novo, {}).get("size")
    if remoto != tamanho:
        sys.exit(f"ERRO: {pasta}/{novo} descompactado com {remoto} bytes, esperado {tamanho}")
    print(f"{pasta.rstrip('/')}/{novo}: {tamanho} bytes (sha256 local {local[:16]}...), tamanho conferido")


def instalar(destino):
    pasta, nome = dividir(destino)
    tem = arquivos(pasta)
    if nome + ".novo" not in tem:
        sys.exit(f"{destino}.novo nao existe no painel: rode 'subir' antes")
    bak = f"{nome}.bak-{datetime.date.today().isoformat()}"
    n = 2
    while bak in tem:
        bak = f"{nome}.bak-{datetime.date.today().isoformat()}-{n}"
        n += 1
    trocas = ([{"from": nome, "to": bak}] if nome in tem else []) + [{"from": nome + ".novo", "to": nome}]
    for t in trocas:  # um de cada vez: o segundo so depois do primeiro
        api("PUT", "/files/rename", {"root": pasta, "files": [t]})
    if "." not in nome:  # binario (pumpkin): precisa poder executar
        api("POST", "/files/chmod", {"root": pasta, "files": [{"file": nome, "mode": "755"}]})
    print(f"{destino}: instalado" + (f" (o anterior ficou como {bak})" if nome in tem else "")
          + ". Vale no proximo reinicio.")


def baixar(origem, arquivo):
    url = api("GET", f"/files/download?file={q(origem)}")["attributes"]["url"]
    with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": UA}), timeout=600) as r, open(arquivo, "wb") as f:
        for bloco in iter(lambda: r.read(1 << 20), b""):
            f.write(bloco)
    print(f"{origem} -> {arquivo} ({os.path.getsize(arquivo)} bytes, sha256 {sha256_arquivo(arquivo)[:16]}...)")


def voltar(destino):
    pasta, nome = dividir(destino)
    tem = arquivos(pasta)
    baks = sorted((n for n in tem if n.startswith(nome + ".bak-")), key=lambda n: tem[n]["modified_at"])
    if not baks:
        sys.exit(f"Nenhum {nome}.bak-* em {pasta}")
    ultimo = baks[-1]
    api("PUT", "/files/rename", {"root": pasta, "files": [{"from": nome, "to": nome + ".desfeito"}]})
    api("PUT", "/files/rename", {"root": pasta, "files": [{"from": ultimo, "to": nome}]})
    print(f"{destino}: voltou para {ultimo} (o que estava ficou como {nome}.desfeito). Vale no proximo reinicio.")


def estado():
    return api("GET", "/resources")["attributes"]["current_state"]


def reiniciar(mesmo_com_jogadores=False, matar_se_travar=False):
    if estado() == "running":
        n = jogadores_online()
        if n and not mesmo_com_jogadores:
            sys.exit(f"{n} jogador(es) online: nao reiniciei (use --mesmo-com-jogadores)")
        api("POST", "/command", {"command": "save-all"})
        print("save-all enviado; esperando 15 s")
        time.sleep(15)
        api("POST", "/power", {"signal": "stop"})
        for _ in range(60):
            time.sleep(3)
            if estado() == "offline":
                break
        else:
            if not matar_se_travar:
                sys.exit("O servidor nao desligou em 3 min (o stop as vezes trava). Use Kill no painel ou rode com --matar-se-travar.")
            print("O stop travou por 3 min; mandando kill")
            api("POST", "/power", {"signal": "kill"})
            for _ in range(20):
                time.sleep(3)
                if estado() == "offline":
                    break
            else:
                sys.exit("Nem o kill desligou: veja o painel")
        print("Desligado")
    api("POST", "/power", {"signal": "start"})
    for _ in range(60):
        time.sleep(3)
        if estado() == "running":
            print("Ligado")
            return
    sys.exit("Nao ligou em 3 min: veja o console no painel")


def backup_novo(nome="manual"):
    """O agendamento diario enche o limite do painel; como ele, apagamos o mais velho para abrir vaga."""
    limite = api("GET", "")["attributes"]["feature_limits"]["backups"]
    todos = [b["attributes"] for b in api("GET", "/backups")["data"]]
    livres = sorted((b for b in todos if not b["is_locked"]), key=lambda b: b["created_at"])
    if limite and len(todos) >= limite and livres:
        velho = livres[0]
        api("DELETE", f"/backups/{velho['uuid']}")
        print(f"Apagado do painel (limite de {limite}): {velho['name']}")
    uuid = api("POST", "/backups", {"name": nome})["attributes"]["uuid"]
    for _ in range(180):
        time.sleep(10)
        b = api("GET", f"/backups/{uuid}")["attributes"]
        if b["completed_at"]:
            if not b["is_successful"]:
                sys.exit(f"Backup {nome} falhou no painel")
            print(f"Backup pronto: {nome} ({b['bytes'] / 1e6:.0f} MB)")
            return uuid
    sys.exit(f"Backup {nome} nao terminou em 30 min")


def backup(pasta, manter):
    pasta = os.path.expanduser(pasta)
    os.makedirs(pasta, exist_ok=True)
    feitos = [b["attributes"] for b in api("GET", "/backups")["data"] if b["attributes"]["completed_at"] and b["attributes"]["is_successful"]]
    if not feitos:
        sys.exit("Nenhum backup pronto no painel")
    b = max(feitos, key=lambda x: x["completed_at"])
    nome = b["completed_at"][:10] + "-" + "".join(ch if ch.isalnum() else "-" for ch in b["name"])[:40] + ".tar.gz"
    alvo = os.path.join(pasta, nome)
    if os.path.exists(alvo) and os.path.getsize(alvo) == b["bytes"]:
        print(f"Ja baixado: {alvo}")
    else:
        url = api("GET", f"/backups/{b['uuid']}/download")["attributes"]["url"]
        parcial = alvo + ".parcial"
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": UA}), timeout=3600) as r, open(parcial, "wb") as f:
            for bloco in iter(lambda: r.read(1 << 20), b""):
                f.write(bloco)
        if os.path.getsize(parcial) != b["bytes"]:
            sys.exit(f"Download incompleto: {os.path.getsize(parcial)} de {b['bytes']} bytes (ficou {parcial})")
        os.replace(parcial, alvo)
        print(f"Baixado: {alvo} ({b['bytes'] / 1e6:.0f} MB)")
    guardados = sorted(f for f in os.listdir(pasta) if f.endswith(".tar.gz"))
    for velho in guardados[:-manter]:
        os.remove(os.path.join(pasta, velho))
        print(f"Apagado (mais de {manter}): {velho}")


def console(comandos, esperar):
    """A saida dos comandos so aparece no console ao vivo (websocket), nao no latest.log."""
    try:
        import asyncio, websockets
    except ImportError:
        sys.exit("Falta o websockets: uv run --with websockets tools/painel.py console ...")

    async def rodar():
        w = api("GET", "/websocket")["data"]
        async with websockets.connect(w["socket"], origin=PAINEL, user_agent_header=UA) as ws:
            await ws.send(json.dumps({"event": "auth", "args": [w["token"]]}))
            loop = asyncio.get_running_loop()
            fim = loop.time() + 30  # sem "auth success" ate la, desiste

            # Envia enquanto o laco de baixo le: sem leitura a conexao cai em 40 s, e fechar logo
            # depois do ultimo envio perdia comandos. `esperar` conta a partir do ultimo.
            async def enviar_todos():
                nonlocal fim
                fim = float("inf")
                try:
                    for i, c in enumerate(comandos):
                        await ws.send(json.dumps({"event": "send command", "args": [c]}))
                        # a burst loses answers in the server console; e depois de uns 30 a 0,4 s o
                        # painel descarta comandos calado (visto em 30/12/2026, montando o mural)
                        await asyncio.sleep(0.4 if i < 12 else 2.2)
                finally:
                    fim = loop.time() + esperar

            envio = None
            while (resta := fim - loop.time()) > 0:
                try:
                    m = json.loads(await asyncio.wait_for(ws.recv(), min(resta, 1)))
                except asyncio.TimeoutError:
                    continue
                if m["event"] == "auth success" and envio is None:
                    envio = asyncio.create_task(enviar_todos())
                elif m["event"] == "console output":
                    # tira cores e o eco do prompt; esconde o "Can't keep up" que inunda a saida
                    for linha in re.sub(r"\x1b\[[^a-zA-Z]*[a-zA-Z]", "", m["args"][0]).splitlines():
                        # the prompt echo ("$ comando") can share the line with the answer
                        linha = re.sub(r"^\s*\$ .*?(?=(Test |TPS|The game|Target|Average|Percentiles|Perfil|==|  |Entidades|$))", "", linha)
                        if linha.strip() and "Can't keep up" not in linha:
                            print(linha)

    asyncio.run(rodar())


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    sub.add_parser("status")
    s = sub.add_parser("subir"); s.add_argument("arquivo"); s.add_argument("destino")
    s = sub.add_parser("instalar"); s.add_argument("destino", nargs="+")
    s = sub.add_parser("voltar"); s.add_argument("destino")
    s = sub.add_parser("baixar"); s.add_argument("origem"); s.add_argument("arquivo")
    s = sub.add_parser("reiniciar"); s.add_argument("--mesmo-com-jogadores", action="store_true"); s.add_argument("--matar-se-travar", action="store_true")
    s = sub.add_parser("deploy"); s.add_argument("pares", nargs="+", metavar="ARQUIVO=DESTINO"); s.add_argument("--reiniciar", action="store_true")
    s = sub.add_parser("console"); s.add_argument("comandos", nargs="+"); s.add_argument("--esperar", type=float, default=5)
    s = sub.add_parser("backup-novo"); s.add_argument("nome", nargs="?", default="manual")
    s = sub.add_parser("backup"); s.add_argument("--pasta", default="~/Minevates-backups"); s.add_argument("--manter", type=int, default=4)
    a = p.parse_args()
    if a.cmd == "status":
        status()
    elif a.cmd == "subir":
        subir(a.arquivo, a.destino)
    elif a.cmd == "instalar":
        for d in a.destino:
            instalar(d)
    elif a.cmd == "baixar":
        baixar(a.origem, a.arquivo)
    elif a.cmd == "voltar":
        voltar(a.destino)
    elif a.cmd == "reiniciar":
        reiniciar(a.mesmo_com_jogadores, a.matar_se_travar)
    elif a.cmd == "deploy":
        pares = [x.split("=", 1) for x in a.pares]
        if any(len(x) != 2 for x in pares):
            sys.exit("Use ARQUIVO=DESTINO, por exemplo plugins/target/wasm32-wasip2/release/basics.wasm=plugins/basics.wasm")
        for arq, dest in pares:
            subir(arq, dest)
        for _, dest in pares:
            instalar(dest)
        if a.reiniciar:
            reiniciar()
    elif a.cmd == "console":
        console(a.comandos, a.esperar)
    elif a.cmd == "backup-novo":
        backup_novo(a.nome)
    elif a.cmd == "backup":
        backup(a.pasta, a.manter)


if __name__ == "__main__":
    main()
