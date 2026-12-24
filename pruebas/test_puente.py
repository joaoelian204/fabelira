"""Lo que nunca debe pasar: dejar una máquina encendida, perder un fallo o decir «listo» sin que los audios estén en Drive."""

import json
import os
import subprocess
import sys
import unittest
from concurrent.futures import ThreadPoolExecutor

AQUI = os.path.dirname(os.path.abspath(__file__))
FIN = ["listo", "frases", "maquina", "maquina"]
CASOS = {  # caso: (máquinas encendidas, guiones enviados, sucesos)
    "normal": (1, 1, FIN),
    "dos_seguidos": (1, 2, ["listo", "frases", "maquina", *FIN]),
    "repetir": (1, 2, ["listo", "frases", "maquina", *FIN]),
    "repetir_otro_dia": (1, 1, FIN),
    "sin_frases": (1, 1, ["listo", "maquina", "maquina"]),
    "preparar": (1, 1, ["maquina", *FIN]),
    "fallo_pasajero": (2, 2, ["de-nuevo", *FIN]),
    "falla_siempre": (3, 3, ["de-nuevo", "de-nuevo", "error:GENERAR"]),
    "maquina_perdida": (2, 2, ["listo", "frases", "maquina", "de-nuevo", *FIN]),
    "archivo_roto": (3, 3, ["de-nuevo", "de-nuevo", "error:GUARDAR"]),
    "cancelar": (1, 1, ["apagando", "cancelado"]),
    "ventana_cerrada": (1, 1, FIN),
    "sin_internet": (1, 1, FIN),
    "espera_gpu": (3, 1, ["espera", "espera", *FIN]),
    "sin_gpu": (6, 0, ["espera"] * 5 + ["error:SIN_GPU"]),
    "sin_drive": (0, 0, ["error:SIN_DRIVE"]),
}


def corre(caso):
    p = subprocess.run([sys.executable, "-X", "utf8", AQUI + "/simulacion.py", caso], capture_output=True, encoding="utf-8", timeout=60)
    return p.stdout, p.stderr


class Puente(unittest.TestCase):
    def test_casos(self):
        with ThreadPoolExecutor(6) as e:
            salidas = dict(zip(CASOS, e.map(corre, CASOS)))
        for caso, (new, gen, sucesos) in CASOS.items():
            with self.subTest(caso):
                sal, err = salidas[caso]
                self.assertTrue(sal, err[-800:])
                r = json.loads(sal)
                self.assertFalse(r["encendida"], "quedó una máquina encendida")
                self.assertEqual((r["new"], r["gen"], r["sucesos"]), (new, gen, sucesos), err[-800:])
                # las frases viajan de vuelta solo si la máquina no las tiene ya
                self.assertEqual(r["traidas"], caso == "repetir_otro_dia")
                self.assertTrue(caso == "preparar" or r["guion_borrado"])


if __name__ == "__main__":
    unittest.main()
