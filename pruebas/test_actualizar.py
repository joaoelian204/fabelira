"""Actualizaciones contra un GitHub de mentira en esta misma computadora."""

import hashlib
import http.server
import json
import os
import subprocess
import sys
import tempfile
import threading
import time
import unittest

GUION = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "motor", "actualizar.py")
REPO = "alguien/fabelira"
WINDOWS = os.name == "nt"
NOMBRE = "Fabelira-x86_64.exe" if WINDOWS else "Fabelira-x86_64.AppImage"
VIEJO = b"#!/bin/sh\necho Fabelira 1.0.0\n"


def paquete(version, relleno=0):
    return f"#!/bin/sh\necho Fabelira {version}\nexit 0\n".encode() + b"#" * relleno


class GitHub:
    def __init__(self, etiqueta="v1.1.0", datos=None, huella=None, recorte=0, lento=0.0, url=None, estado=200, notas=None):
        datos = datos if datos is not None else paquete("1.1.0")
        huella = huella or hashlib.sha256(datos).hexdigest()

        class H(http.server.BaseHTTPRequestHandler):
            def do_GET(s):
                base = f"http://127.0.0.1:{s.server.server_port}"
                if s.path == f"/repos/{REPO}/releases/latest":
                    d = f"{url or base}/{REPO}/releases/download/{etiqueta}/"
                    a = [{"name": n, "size": len(datos), "browser_download_url": d + n} for n in (NOMBRE, NOMBRE + ".sha256")]
                    return s.manda(json.dumps({"tag_name": etiqueta, "assets": a, "body": notas}).encode(), estado)
                if s.path.endswith(".sha256"):
                    return s.manda(f"{huella}  {NOMBRE}\n".encode())
                return s.manda(datos, corta=recorte)

            def manda(s, b, cod=200, corta=0):
                s.send_response(cod)
                s.send_header("Content-Length", str(len(b)))
                s.end_headers()
                b = b[: len(b) - corta]
                try:
                    for i in range(0, len(b), 1 << 16):
                        s.wfile.write(b[i : i + (1 << 16)])
                        time.sleep(lento)
                except OSError:
                    pass

            def log_message(s, *a):
                pass

        self.srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
        threading.Thread(target=self.srv.serve_forever, daemon=True).start()
        self.dir = f"http://127.0.0.1:{self.srv.server_port}"


class Actualizar(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="fabelira-prueba-")
        self.addCleanup(self.tmp.cleanup)
        self.app = os.path.join(self.tmp.name, "Mi app.AppImage")
        self.espera = os.path.join(self.tmp.name, "datos", "version-nueva")
        with open(self.app, "wb") as f:
            f.write(VIEJO)
        os.chmod(self.app, 0o755)

    def abre(self, gh, *a):
        d = gh.dir if gh else "http://127.0.0.1:9"
        env = {**os.environ, "FABELIRA_DATOS": self.tmp.name + "/datos", "FABELIRA_GITHUB_API": d, "FABELIRA_GITHUB_WEB": d}
        return subprocess.Popen(
            [sys.executable, "-X", "utf8", "-B", GUION, *a],  # como lo arranca la ventana
            env=env,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            encoding="utf-8",
        )

    def sucesos(self, p):
        r = [json.loads(x) for x in p.stdout]
        p.wait(20)
        for f in (p.stdin, p.stdout, p.stderr):
            f.close()
        return r

    def buscar(self, gh, actual="1.0.0"):
        return self.sucesos(self.abre(gh, "buscar", REPO, actual))

    def instalar(self, gh):
        return self.sucesos(self.abre(gh, "instalar", REPO, "1.0.0", self.app))[-1]

    def intacta(self):
        with open(self.app, "rb") as f:
            self.assertEqual(f.read(), VIEJO, "la versión que funcionaba no se debe tocar")
        self.assertEqual([f for _, _, fs in os.walk(self.tmp.name) for f in fs], ["Mi app.AppImage"], "no deben quedar restos")

    def test_buscar(self):
        self.assertEqual(self.buscar(GitHub())[0]["version"], "1.1.0")
        self.assertTrue(self.buscar(GitHub("v1.10.0"), "1.9.3"), "1.10 es más nueva que 1.9")
        for gh, actual in ((GitHub(), "1.1.0"), (GitHub(), "2.0.0"), (GitHub("beta"), "1.0.0"), (GitHub(estado=404), "1.0.0")):
            self.assertEqual(self.buscar(gh, actual), [])
        self.assertEqual(self.buscar(None), [], "sin internet no dice nada")
        self.assertEqual(self.buscar(GitHub(url="https://otro-sitio.example")), [], "solo se baja del propio proyecto")

    def test_cuenta_que_trae(self):
        notas = "Hola\r\n\r\n- **Nuevo: voces.** Con `María: hola`.\r\n- **Mejora: rapidez.**\r\n"
        self.assertEqual(self.buscar(GitHub(notas=notas))[0]["novedades"], ["Nuevo: voces. Con María: hola.", "Mejora: rapidez."])
        self.assertEqual(self.buscar(GitHub())[0]["novedades"], [])

    def test_instala(self):
        datos = paquete("1.1.0", 3_000_000)
        self.assertEqual(self.instalar(GitHub(datos=datos)), {"ev": "instalada", "version": "1.1.0"})
        if WINDOWS:  # espera a que se cierre la ventana; al volver a abrir, se borra
            self.assertEqual(os.listdir(self.espera), [NOMBRE])
            self.buscar(GitHub(), "1.1.0")
            return self.intacta()
        with open(self.app, "rb") as f:
            self.assertEqual(f.read(), datos)
        self.assertTrue(os.access(self.app, os.X_OK))
        self.assertEqual(len(os.listdir(self.tmp.name)), 1)

    def test_fallos_no_rompen_nada(self):
        casos = {
            "DANADA": GitHub(huella="0" * 64),
            "RED": GitHub(datos=paquete("1.1.0", 500_000), recorte=200_000),
            "NADA": GitHub("v1.0.0"),
        }
        if not WINDOWS:
            casos["NO_ARRANCA"] = GitHub(datos=b"#!/bin/sh\nexit 1\n")
        for cod, gh in casos.items():
            with self.subTest(cod):
                self.assertEqual(self.instalar(gh), {"ev": "error", "cod": cod})
                self.intacta()
        with self.subTest("sin internet"):
            self.assertEqual(self.instalar(None)["cod"], "RED")
            self.intacta()

    @unittest.skipIf(WINDOWS or os.geteuid() == 0, "aquí se puede escribir en cualquier carpeta")
    def test_carpeta_protegida(self):
        os.chmod(self.tmp.name, 0o555)
        try:
            self.assertEqual(self.instalar(GitHub())["cod"], "PERMISO")
        finally:
            os.chmod(self.tmp.name, 0o755)
        self.intacta()

    def test_cancelar(self):
        p = self.abre(GitHub(datos=paquete("1.1.0", 8_000_000), lento=0.05), "instalar", REPO, "1.0.0", self.app)
        self.assertEqual(json.loads(p.stdout.readline())["ev"], "bajando")
        p.stdin.close()
        self.assertEqual(p.wait(5), 3)
        p.stdout.close()
        p.stderr.close()
        self.intacta()


if __name__ == "__main__":
    unittest.main()
