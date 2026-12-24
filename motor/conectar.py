"""Inicia sesion en Google: abre el navegador y Google devuelve la respuesta sola a esta computadora (sin copiar codigos).
Dice por lineas: ESPERANDO <direccion>, CONECTADO. Termina si la aplicacion cierra la entrada."""

import hmac
import http.server
import json
import os
import secrets
import sys
import threading
import time
import urllib.parse
from importlib import resources

import equipo
import llavero
from colab_cli import auth
from entorno import HOME_REAL
from google_auth_oauthlib.flow import InstalledAppFlow

PAGINA = """<!doctype html><html lang=es><meta charset=utf-8><title>Fabelira</title><body style="background:#11131a;color:#f5f5f5;font-family:sans-serif;display:grid;place-items:center;height:95vh;margin:0"><div style="text-align:center"><h1>%s</h1><p style="color:#a3a7b8;font-size:18px">%s</p></div>"""


def main():
    resp = {}
    estado = secrets.token_urlsafe(24)
    hecho = threading.Event()

    class H(http.server.BaseHTTPRequestHandler):
        def do_GET(s):
            q = {k: v[0] for k, v in urllib.parse.parse_qs(urllib.parse.urlparse(s.path).query).items()}
            bien = hmac.compare_digest(q.get("state", ""), estado)
            t = PAGINA % (
                ("Sesión iniciada", "Ya puedes cerrar esta pestaña y volver a Fabelira.")
                if bien and "code" in q
                else ("No se inició la sesión", "Vuelve a Fabelira e inténtalo otra vez.")
            )
            s.send_response(200 if bien else 404)
            s.send_header("Content-Type", "text/html; charset=utf-8")
            s.end_headers()
            s.wfile.write(t.encode())
            s.wfile.flush()
            if bien and not hecho.is_set():
                resp.update(q)
                s.close_connection = True
                threading.Timer(0.4, hecho.set).start()

        def log_message(s, *a):
            pass

    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    threading.Thread(target=lambda: (sys.stdin.read(), os._exit(3)), daemon=True).start()  # la aplicacion se cerro o cancelo
    cfg = json.loads(resources.files("colab_cli").joinpath("oauth_config.json").read_text())
    flow = InstalledAppFlow.from_client_config(cfg, auth.PUBLIC_SCOPES)
    flow.redirect_uri = f"http://localhost:{srv.server_port}/"
    url, _ = flow.authorization_url(prompt="select_account consent", access_type="offline", state=estado)
    if not os.environ.get("FABELIRA_SIN_NAVEGADOR"):
        equipo.abrir_web(url, HOME_REAL)
    print("ESPERANDO " + url, flush=True)
    if not hecho.wait(900):
        sys.exit("TARDO")
    if "code" not in resp:
        sys.exit("NO_ACEPTO " + resp.get("error", ""))
    flow.oauth2session.scope = None
    for i in range(3):
        try:
            tok = flow.fetch_token(code=resp["code"])
            break
        except (ConnectionError, OSError):
            if i == 2:
                sys.exit("RED")
            time.sleep(2)
        except Exception as e:
            sys.exit("CODIGO_MALO " + type(e).__name__)
    sc = tok.get("scope") or []
    sc = sc.split() if isinstance(sc, str) else list(sc)
    if any(not any(x.endswith("/" + s) for x in sc) for s in ("colaboratory", "drive.file", "cloud-platform")):
        print("FALTA_PERMISO", flush=True)
        sys.exit(1)
    flow.oauth2session.scope = sc
    llavero.guardar(flow.credentials.to_json())
    print("CONECTADO", flush=True)
    time.sleep(0.5)
    os._exit(0)


if __name__ == "__main__":
    main()
