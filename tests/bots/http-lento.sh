#!/bin/bash
# HTTP lento num plugin (perms, editor web) nao segura os outros (skins responde na hora), e a
# resposta ainda chega.
source "$(dirname "$0")/lib.sh"
LENTO=$((PORTA + 1))
python3 -c '
import http.server, sys, time
class H(http.server.BaseHTTPRequestHandler):
    def do_POST(s):
        s.rfile.read(int(s.headers["content-length"])); time.sleep(8); s.send_response(200); s.end_headers(); s.wfile.write(b"{\"code\":\"abc123\"}")
http.server.HTTPServer(("127.0.0.1", int(sys.argv[1])), H).serve_forever()
' "$LENTO" > /dev/null 2>&1 &
D=$(mktemp -d); mkdir -p "$D/perms"; echo "editor-url = \"http://127.0.0.1:$LENTO\"" > "$D/perms/config.toml"
DADOS=$D
servidor perms skins
c "lp editor"; sleep 1
confere "outro plugin responde durante o pedido" tem "skin version" "Skins "
sleep 12
confere "a resposta lenta chega" grep -q "/abc123" server.log
fim
