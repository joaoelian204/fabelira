import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "motor", "colab"))
import numpy as np  # noqa: E402
from audio import acorta, mover, silencios, volumen  # noqa: E402
from texto import limpio, palabras, trozos, visible  # noqa: E402

SR = 24000


def tono(seg):
    return (0.3 * np.sin(np.arange(int(seg * SR)) * 0.06)).astype("float32")


class Texto(unittest.TestCase):
    def test_numeros_y_simbolos(self):
        self.assertEqual(limpio("Pidió 60.000 pesos 😱"), "Pidió sesenta mil pesos")
        self.assertEqual(limpio("Subió un 50%"), "Subió un cincuenta por ciento")

    def test_trozos_no_pierden_texto(self):
        t = "Uno dos tres, cuatro cinco. " * 40
        self.assertEqual(palabras(" ".join(trozos(t))), palabras(t))
        self.assertTrue(all(len(x) <= 200 for x in trozos(t)))

    def test_visible_conserva_las_cifras(self):
        self.assertEqual(visible("En 1908 **pidió** $60.000 😱 — todo"), "En 1908 pidió $60.000, todo")


class Audio(unittest.TestCase):
    def test_acorta_solo_las_pausas_largas(self):
        w = np.concatenate([tono(1), np.zeros(int(1.5 * SR), "float32"), tono(1), np.zeros(int(0.3 * SR), "float32"), tono(1)])
        s = [round((b - a) / SR, 1) for a, b in silencios(acorta(w, SR, 0.5)[0], SR, 0.2)]
        self.assertEqual(s, [0.5, 0.3])

    def test_despues_de_acortar_se_sabe_donde_quedo_todo(self):
        w = np.concatenate([tono(1), np.zeros(int(1.5 * SR), "float32"), tono(1), np.zeros(int(2 * SR), "float32"), tono(1)])
        n, cortes = acorta(w, SR, 0.5)
        self.assertEqual(mover(len(w), cortes), len(n))
        self.assertEqual(mover(int(0.5 * SR), cortes), int(0.5 * SR))
        # el segundo y el tercer sonido empiezan donde dice
        for antes in (2.5, 5.5):
            p = mover(int(antes * SR), cortes)
            self.assertLess(np.abs(n[p - 1200 : p - 300]).max(), 0.01)
            self.assertGreater(np.abs(n[p + 300 : p + 1200]).max(), 0.2)

    def test_volumen_no_cuenta_los_silencios(self):
        w = tono(1)
        self.assertAlmostEqual(volumen(w), volumen(np.concatenate([w, np.zeros(SR, "float32")])), delta=0.3)


if __name__ == "__main__":
    unittest.main()
