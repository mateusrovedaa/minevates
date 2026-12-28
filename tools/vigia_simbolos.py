#!/usr/bin/env python3
"""Traduz a pilha de uma linha `[vigia]` do log (patch 0055) em nomes de funcao.

    python3 tools/vigia_simbolos.py BINARIO_COM_SIMBOLOS < trecho-do-log.txt

BINARIO_COM_SIMBOLOS e o proprio binario do painel (`painel.py baixar pumpkin /tmp/pumpkin`):
desde o patch 0055 ele e compilado com CARGO_PROFILE_RELEASE_STRIP=none e tem .symtab. So os enderecos `pumpkin+0x...` sao traduzidos; os de libc ficam como
estao. Sem dependencias: le a tabela de simbolos do ELF direto.
"""
import bisect
import re
import struct
import sys


def simbolos(caminho):
    f = open(caminho, "rb").read()
    shoff = struct.unpack_from("<Q", f, 0x28)[0]
    shentsize, shnum, _ = struct.unpack_from("<HHH", f, 0x3A)
    secs = [struct.unpack_from("<IIQQQQIIQQ", f, shoff + i * shentsize) for i in range(shnum)]
    symtab = next(s for s in secs if s[1] == 2)  # SHT_SYMTAB
    strtab = secs[symtab[6]]
    tab = []
    for i in range(symtab[5] // 24):
        nome, info, _, _, valor, tam = struct.unpack_from("<IBBHQQ", f, symtab[4] + i * 24)
        if info & 0xF == 2 and valor:  # STT_FUNC
            ini = strtab[4] + nome
            tab.append((valor, tam, f[ini:f.index(b"\0", ini)].decode(errors="replace")))
    tab.sort()
    return tab


def main():
    tab = simbolos(sys.argv[1])
    inicios = [t[0] for t in tab]
    for linha in sys.stdin:
        if "[vigia]" not in linha:
            continue
        # "... parado ha N ms; pilha ...: <enderecos>" ou "thread xN (nomes): <enderecos>"
        cabeca, sep, resto = (re.split(r"(; pilha[^:]*: |\): )", linha, maxsplit=1) + ["", ""])[:3]
        print(cabeca.strip() + (")" if sep == "): " else ""))
        for m in re.finditer(r"(\S+)\+0x([0-9a-f]+)", resto):
            arquivo, off = m.group(1), int(m.group(2), 16)
            if arquivo != "pumpkin":
                print(f"    {arquivo}+{off:#x}")
                continue
            i = bisect.bisect_right(inicios, off) - 1
            if i >= 0 and off < tab[i][0] + max(tab[i][1], 1):
                print(f"    {tab[i][2]} +{off - tab[i][0]:#x}")
            else:
                print(f"    pumpkin+{off:#x} (sem simbolo)")


if __name__ == "__main__":
    main()
