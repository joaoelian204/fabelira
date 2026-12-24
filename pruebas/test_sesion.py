"""Cerrar sesión borra todo rastro de la cuenta. Usa una cartera de contraseñas falsa en memoria: nunca toca la del sistema."""

import json
import os
import sys
import tempfile
import unittest
from unittest import mock

TMP = tempfile.mkdtemp(prefix="fabelira-prueba-")
os.environ["FABELIRA_DATOS"] = TMP
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "motor"))

import keyring  # noqa: E402
from keyring.backend import KeyringBackend  # noqa: E402


class CarteraFalsa(KeyringBackend):
    priority = 1

    def __init__(self):
        super().__init__()
        self.datos = {}

    def get_password(self, s, u):
        return self.datos.get((s, u))

    def set_password(self, s, u, p):
        self.datos[s, u] = p

    def delete_password(self, s, u):
        del self.datos[s, u]


class Sesion(unittest.TestCase):
    def test_sesion_larga_en_windows(self):
        """La cartera de Windows rechaza las sesiones largas: se guarda sin la llave de una hora."""
        import llavero

        class Corta(CarteraFalsa):
            def set_password(self, s, u, p):
                if len(p) > 1200:
                    raise OSError("no cabe")
                super().set_password(s, u, p)

        keyring.set_keyring(Corta())
        larga = json.dumps({"token": "t" * 2000, "refresh_token": "r", "client_id": "c", "expiry": "2030-01-01T00:00:00Z"})
        with mock.patch.object(llavero, "WINDOWS", True):
            llavero.guardar(larga)
        self.assertEqual(json.loads(llavero.leer()), {"refresh_token": "r", "client_id": "c"})
        with mock.patch.object(llavero, "WINDOWS", False), self.assertRaises(OSError):
            llavero.guardar(larga)

    def test_olvidar(self):
        cartera = CarteraFalsa()
        keyring.set_keyring(cartera)
        import entorno
        import sesion
        from colab_cli import auth

        auth._save_token_to_keyring(json.dumps({"refresh_token": "ficha-de-mentira"}))
        self.assertTrue(cartera.datos, "la sesión debe quedar solo en la cartera")
        entorno.preparar_casa()
        with open(TMP + "/cuentas.json", "w") as f:
            f.write("{}")
        with open(TMP + "/memoria.json", "w") as f:
            f.write('{"guion": "mi borrador"}')
        with mock.patch("requests.post") as post:
            sesion.olvidar()
        self.assertEqual(post.call_args.kwargs["data"], {"token": "ficha-de-mentira"})
        self.assertNotIn("ficha-de-mentira", str(cartera.datos))
        self.assertEqual(os.listdir(TMP), ["memoria.json"], "solo queda el borrador")
        self.assertIsNone(sesion.sesion())


if __name__ == "__main__":
    unittest.main()
