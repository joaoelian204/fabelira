"""Qué actualizaciones pueden entrar solas y cuáles deben esperar a una persona."""

import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "herramientas"))
import aceptar

REPO = "alguien/fabelira"


def ficha(nombre="serde", version="1.2.4", tipo="patch", grupo="arreglos"):
    f = f"- dependency-name: {nombre}\n  dependency-version: {version}\n  dependency-type: direct:production\n"
    return f + f"  update-type: version-update:semver-{tipo}\n" + (f"  dependency-group: {grupo}\n" if grupo else "")


class Aceptar(unittest.TestCase):
    def setUp(s):
        s.pr = {"user": {"login": aceptar.BOT}, "draft": False, "base": {"ref": "main"}}
        s.pr["head"] = {"sha": "abc", "repo": {"full_name": REPO}}
        s.archivos = ["Cargo.toml", "Cargo.lock"]
        s.revisiones = [{"name": n, "status": "completed", "conclusion": "success"} for n in aceptar.REVISIONES]
        s.commits = [{"sha": "abc", "author": {"login": aceptar.BOT}, "commit": {"verification": {"verified": True}}}]

    def pega(s, *fichas):
        texto = "deps: bump\n\n---\nupdated-dependencies:\n" + "".join(fichas or [ficha()]) + "...\n\nSigned-off-by: dependabot"
        s.commits[0]["commit"]["message"] = texto
        return aceptar.pega(s.pr, s.commits, [{"filename": a} for a in s.archivos], s.revisiones, REPO)

    def test_pequenas_entran(s):
        s.assertIsNone(s.pega())
        s.assertIsNone(s.pega(ficha(), ficha("zbus", "0.5.3")))
        s.assertIsNone(s.pega(ficha(version="1.3.0", tipo="minor", grupo="mejoras")))
        s.archivos = ["android/app/build.gradle.kts", "android/gradle/libs.versions.toml", "motor/requisitos.txt"]
        s.revisiones[0]["conclusion"] = "skipped"
        s.assertIsNone(s.pega())

    def test_grandes_sueltas_y_de_prueba_esperan(s):
        s.assertIn("suelta", s.pega(ficha(version="2.0.0", tipo="major", grupo=None)))
        s.assertIn("suelta", s.pega(ficha(grupo=None)))  # así llegan las de seguridad
        s.assertIn("pequeña", s.pega(ficha(version="2.0.0", tipo="major")))
        s.assertIn("de prueba", s.pega(ficha(version="1.3.0-beta.1")))
        s.assertIn("1.0", s.pega(ficha(version="0.6.0", tipo="minor", grupo="mejoras")))
        s.assertIsNotNone(s.pega(ficha(), ficha("otra", "3.0.0", "major", None)))

    def test_si_falla_o_falta_una_revision_espera(s):
        s.revisiones[0]["conclusion"] = "failure"
        s.assertIn("no ha pasado", s.pega())
        s.revisiones[0].update(status="in_progress", conclusion=None)
        s.assertIn("no ha pasado", s.pega())
        s.revisiones.pop(0)
        s.assertIn("falta", s.pega())

    def test_de_otros_o_tocadas_por_otros_esperan(s):
        s.archivos.append(".github/workflows/publicar.yml")
        s.assertIn("toca", s.pega())
        s.archivos.pop()
        s.commits[0]["author"] = {"login": "alguien"}
        s.assertIn("alguien más", s.pega())
        s.commits[0]["author"] = {"login": aceptar.BOT}
        s.pr["head"]["repo"] = {"full_name": "otra/copia"}
        s.assertIn("Dependabot", s.pega())
        s.pr["head"]["repo"] = None
        s.assertIn("Dependabot", s.pega())

    def test_sin_datos_espera(s):
        s.commits[0]["commit"]["message"] = "deps: bump"
        s.assertIsNotNone(aceptar.pega(s.pr, s.commits, [], s.revisiones, REPO))


if __name__ == "__main__":
    unittest.main()
