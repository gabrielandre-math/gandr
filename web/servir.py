#!/usr/bin/env python3
"""Servidor local do editor web com isolamento de origem.

Igual a `python3 -m http.server`, mas manda os cabeçalhos
Cross-Origin-Opener-Policy e Cross-Origin-Embedder-Policy. Com eles o
navegador libera o SharedArrayBuffer, e o `leia` interativo espera a resposta
no próprio trabalhador em vez de rodar o programa de novo a cada linha.

Uso: python3 web/servir.py [porta] [pasta]   (padrão: 8000 e web/dist)
Só para uso local: não publica nada.
"""

import http.server
import os
import sys


class ComIsolamento(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
        ".mjs": "text/javascript",
    }

    def end_headers(self):
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        self.send_header("Cross-Origin-Resource-Policy", "same-origin")
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()


def main():
    porta = int(sys.argv[1]) if len(sys.argv) > 1 else 8000
    aqui = os.path.dirname(os.path.abspath(__file__))
    pasta = sys.argv[2] if len(sys.argv) > 2 else os.path.join(aqui, "dist")
    os.chdir(pasta)
    with http.server.ThreadingHTTPServer(("127.0.0.1", porta), ComIsolamento) as servidor:
        print(f"editor em http://localhost:{porta}/ (pasta {pasta}); Ctrl+C para parar")
        try:
            servidor.serve_forever()
        except KeyboardInterrupt:
            pass


if __name__ == "__main__":
    main()
