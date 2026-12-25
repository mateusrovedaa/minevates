#!/bin/bash
# HTTP lento num plugin (perms, editor web) nao segura os outros (skins responde na hora), e a
# resposta ainda chega. Servico que manda um byte a cada 3 s: o prazo do pedido (20 s no perms)
# vale do inicio ao ultimo byte, a conexao fecha e o stop termina.
source "$(dirname "$0")/lib.sh"
LENTO=$((PORTA + 1))
if lsof -nP -iTCP:"$LENTO" -sTCP:LISTEN > /dev/null; then
  echo "porta $LENTO (PORTA+1) ja ocupada: escolha outra PORTA"; exit 2
fi
FECHOU=$(mktemp)
# 1o pedido: responde depois de 8 s. Os seguintes: cabecalho na hora e um byte a cada 3 s.
python3 -c '
import socket, sys, threading, time
s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.bind(("127.0.0.1", int(sys.argv[1]))); s.listen(16)
def h(c, n):
    t = time.time(); c.recv(65536)
    try:
        if n == 1:
            time.sleep(8)
            c.sendall(b"HTTP/1.1 200 OK\r\ncontent-length: 17\r\nconnection: close\r\n\r\n{\"code\":\"abc123\"}")
        else:
            c.sendall(b"HTTP/1.1 200 OK\r\ncontent-length: 100000\r\n\r\n"); c.settimeout(3)
            while True:
                c.sendall(b"x")
                try:
                    if not c.recv(65536): break
                except socket.timeout: pass
    except OSError: pass
    open(sys.argv[2], "a").write("%d fechou %d\n" % (n, time.time() - t)); c.close()
n = 0
while True:
    c, _ = s.accept(); n += 1
    threading.Thread(target=h, args=(c, n), daemon=True).start()
' "$LENTO" "$FECHOU" > /dev/null 2>&1 &
D=$(mktemp -d); mkdir -p "$D/perms"; echo "editor-url = \"http://127.0.0.1:$LENTO\"" > "$D/perms/config.toml"
DADOS=$D
servidor perms skins
c "lp editor"; sleep 1
confere "outro plugin responde durante o pedido" tem "skin version" "Skins "
sleep 12
confere "a resposta lenta chega" grep -q "/abc123" server.log
c "lp editor"; sleep 27
confere "gota: a conexao fecha no prazo" grep -qE "^2 fechou (19|2[0-4])$" "$FECHOU"
c "lp editor"; sleep 3
echo stop >&3
for _ in $(seq 60); do kill -0 "$SP" 2>/dev/null || break; sleep 1; done
confere "gota: stop termina com um pedido em voo" nao kill -0 "$SP"
cat "$FECHOU"
fim
