#!/usr/bin/env python3
"""Deploy automatico do Minevates (terca e quinta, 6h; .github/workflows/deploy.yml).

    implantar.py plano                 o que mudou desde a tag `implantado` (saida para o GitHub)
    implantar.py aplicar [--binario B] sobe, avisa no jogo, reinicia, confere; volta tudo se nao ligar
    implantar.py changelog DATA        tira do site o bloco "Proxima atualizacao", posta no Discord
                                       e deixa o site com o bloco datado

A chave do painel vem de MINEVATES_PAINEL_KEY; o webhook do Discord, de DISCORD_WEBHOOK_CHANGELOG.
"""

import hashlib
import html
import json
import os
import re
import subprocess
import sys
import time
import urllib.request

sys.path.insert(0, os.path.dirname(__file__))
import painel  # noqa: E402

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SITE = os.path.join(RAIZ, "site/index.html")


def sha(caminho):
    with open(caminho, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def shas_plugins(texto):
    return {"plugins/" + p[0]: p[1] for p in (l.split() for l in texto.splitlines()) if len(p) >= 2 and p[0].endswith(".wasm")}


def git(*args):
    return subprocess.run(["git", *args], cwd=RAIZ, capture_output=True, text=True, check=True).stdout


def plugins_novos():
    """plugins/X.wasm -> arquivo de plugins-patch/, so os que o PLUGINS.txt mudou desde a tag `implantado`
    (o que foi trocado a mao no painel e nao mudou no repositorio fica como esta)."""
    locais = {sha(os.path.join(RAIZ, "plugins-patch", n)): os.path.join(RAIZ, "plugins-patch", n)
              for n in os.listdir(os.path.join(RAIZ, "plugins-patch")) if n.endswith(".wasm")}
    antes = shas_plugins(git("show", "implantado:server/plugins/PLUGINS.txt"))
    agora = shas_plugins(open(os.path.join(RAIZ, "server/plugins/PLUGINS.txt")).read())
    return {d: locais[s] for d, s in agora.items() if s != antes.get(d) and s in locais}


def plano():
    mudou = git("diff", "--name-only", "implantado", "HEAD").split()
    binario = any(re.match(r"pumpkin-patch/\d{4}-.*\.patch$", m) for m in mudou)
    plugins = list(plugins_novos())
    linhas = [f"binario={'true' if binario else 'false'}", f"plugins={' '.join(plugins)}",
              f"nada={'true' if not binario and not plugins else 'false'}"]
    print("\n".join(linhas))
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a") as f:
            f.write("\n".join(linhas) + "\n")


def avisar(texto):
    painel.api("POST", "/command", {"command": f"broadcast {texto}"})


def ligou(minutos=5):
    for _ in range(minutos * 6):
        time.sleep(10)
        try:
            painel.jogadores_online()
            return True
        except Exception:
            pass
    return False


def aplicar(binario):
    pares = plugins_novos()
    if binario:
        pares["pumpkin"] = binario
    if not pares:
        print("Nada a subir")
        return
    painel.backup_novo("antes do deploy " + time.strftime("%d/%m %H:%M"))
    for destino, arquivo in pares.items():  # .novo nao mexe no servidor ligado
        painel.subir(arquivo, destino)
    if painel.estado() == "running":
        for falta, espera in ((10, 300), (5, 240), (1, 60)):
            avisar(f"&eO servidor reinicia em {falta} min para a atualização de hoje. Novidades no Discord.")
            time.sleep(espera)
    for destino in pares:
        painel.instalar(destino)
    try:
        # ponytail: mata se o stop travar (save-all ja foi feito); sem isso o servidor fica desligado ate alguem ver
        painel.reiniciar(mesmo_com_jogadores=True, matar_se_travar=True)
        ok = ligou()
    except SystemExit as e:
        print(e)
        ok = False
    if ok:
        print("Atualizado e no ar: " + ", ".join(pares))
        return
    print("Nao voltou: desfazendo")
    for destino in pares:
        painel.voltar(destino)
    try:
        painel.reiniciar(mesmo_com_jogadores=True, matar_se_travar=True)
    except SystemExit as e:
        print(e)
    sys.exit("Deploy desfeito: o servidor nao ligou com os arquivos novos")


BLOCO = re.compile(r'\n  <details class="log"[^>]*><summary>Próxima atualização.*?</details>\n', re.S)


def para_discord(trecho):
    t = re.sub(r'<a href="([^"]+)">([^<]+)</a>', "[\\2](\0\\1\1)", trecho)  # <url> sem embed
    t = re.sub(r"</?b>", "**", t)
    t = re.sub(r"</?code>", "`", t)
    t = re.sub(r"<h4>(.*?)</h4>", r"\n**\1**", t)
    t = re.sub(r"<li>", "- ", t)
    t = re.sub(r"<[^>]+>", "", t)
    t = t.replace("\0", "<").replace("\1", ">")
    return html.unescape("\n".join(l.strip() for l in t.splitlines() if l.strip()))


def changelog(data):
    texto = open(SITE, encoding="utf-8").read()
    blocos = BLOCO.findall(texto)
    if not blocos:
        print("Sem bloco 'Próxima atualização' no site: nada a publicar")
        return
    corpo = "".join(re.search(r"<div>(.*)</div></details>", b, re.S).group(1) for b in blocos)
    novo = (f'\n  <details class="log" open><summary>{data} <span>atualização com reinício</span></summary><div>'
            f"{corpo}</div></details>\n")
    texto = BLOCO.sub("", texto)
    texto = texto.replace('<details class="log" open>', '<details class="log">')
    marca = "leva à issue do GitHub onde ele foi pedido e discutido.</p>\n"
    with open(SITE, "w", encoding="utf-8") as f:
        f.write(texto.replace(marca, marca + novo, 1))
    msg = f"**Atualização de {data}** (já no ar)\n{para_discord(corpo)}"
    gancho = os.environ.get("DISCORD_WEBHOOK_CHANGELOG")
    if not gancho:
        print(msg)
        return
    for parte in partes(msg):
        req = urllib.request.Request(gancho, data=json.dumps({"content": parte}).encode(), method="POST",
                                     headers={"Content-Type": "application/json", "User-Agent": painel.UA})
        urllib.request.urlopen(req, timeout=30)
    print("Postado no Discord")


def partes(msg, limite=2000):
    """O Discord recusa mensagem com mais de 2000 caracteres: quebra nas linhas."""
    blocos, atual = [], ""
    for linha in msg.splitlines():
        if atual and len(atual) + 1 + len(linha) > limite:
            blocos.append(atual)
            atual = ""
        atual = f"{atual}\n{linha}" if atual else linha[:limite]
    return blocos + [atual]


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "plano":
        plano()
    elif cmd == "aplicar":
        aplicar(sys.argv[3] if len(sys.argv) > 3 and sys.argv[2] == "--binario" else None)
    elif cmd == "changelog" and len(sys.argv) > 2:
        changelog(sys.argv[2])
    else:
        sys.exit(__doc__)
