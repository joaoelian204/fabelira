"""Los subtítulos: que digan el guion tal cual, en su momento, y en el formato que entienden todos los editores."""

import os
import re
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "motor", "colab"))
import director  # noqa: E402
import numpy as np  # noqa: E402
from montaje import guardar_frases, leer_frases, montar, unir  # noqa: E402
from subtitulos import srt, tiempos  # noqa: E402


def habla(t, a=0.0, cada=0.3):
    return [[p, a + i * cada, a + (i + 1) * cada - 0.02, "x"] for i, p in enumerate(t.split())]


def leer(s):
    L = []
    for b in s.strip().split("\r\n\r\n"):
        n, h, *t = b.strip().split("\r\n")
        m = re.fullmatch(r"(\d\d):(\d\d):(\d\d),(\d{3}) --> (\d\d):(\d\d):(\d\d),(\d{3})", h)
        x = [int(v) for v in m.groups()]
        L.append((int(n), x[0] * 3600 + x[1] * 60 + x[2] + x[3] / 1000, x[4] * 3600 + x[5] * 60 + x[6] + x[7] / 1000, t))
    return L


class Tiempos(unittest.TestCase):
    def test_el_texto_es_el_del_guion_y_el_tiempo_el_del_audio(self):
        oidas = [("En", 0.1, 0.2), ("1908", 0.2, 1.4), ("algo", 1.5, 1.8), ("explotó.", 1.8, 2.3)]
        self.assertEqual(
            tiempos("En 1908, algo explotó.", oidas, 2.5),
            [["En", 0.1, 0.2], ["1908,", 0.2, 1.4], ["algo", 1.5, 1.8], ["explotó.", 1.8, 2.3]],
        )

    def test_lo_que_se_oyo_distinto_queda_en_su_hueco(self):
        P = tiempos("Hola Ximena, ven aquí", [("Hola", 0.0, 0.4), ("Jimena", 0.5, 1.0), ("ven", 1.0, 1.2), ("aquí", 1.2, 1.5)], 1.6)
        self.assertEqual(P[1][0], "Ximena,")
        self.assertTrue(0.4 <= P[1][1] < P[1][2] <= 1.0)

    def test_sin_oir_nada_se_reparte(self):
        P = tiempos("uno dos tres", [], 3.0)
        self.assertEqual(len(P), 3)
        self.assertEqual((P[0][1], round(P[-1][2], 3)), (0.0, 3.0))

    def test_siempre_en_orden_y_sin_perder_palabras(self):
        t = "Pagó $60.000 por eso - ¡una locura! - y se fue a las 3:30."
        P = tiempos(t, [("Pagó", 0.2, 0.5), ("sesenta", 0.5, 0.9), ("mil", 0.9, 1.1), ("eso", 1.6, 1.8), ("fue", 3.0, 3.2)], 5.0)
        self.assertEqual(" ".join(p[0] for p in P), t)
        x = [v for p in P for v in p[1:]]
        self.assertEqual(x, sorted(x))


class Srt(unittest.TestCase):
    LARGO = "Era de noche y nadie quería salir. La puerta se abrió sola, muy despacio, y entonces escuché mi nombre. ¿Quién era? " * 4

    def test_no_se_pisan_caben_y_no_falta_nada(self):
        for cortos, linea, lineas in ((False, 42, 2), (True, 18, 1)):
            P = habla(self.LARGO)
            L = leer(srt(P, P[-1][2] + 0.3, cortos))
            self.assertEqual([x[0] for x in L], list(range(1, len(L) + 1)))
            self.assertEqual(" ".join(" ".join(x[3]) for x in L), self.LARGO.strip())
            for _, a, b, t in L:
                self.assertLess(a, b)
                self.assertLessEqual(len(t), lineas)
                self.assertTrue(all(len(l) <= linea for l in t), t)
            for x, y in zip(L, L[1:]):
                self.assertLessEqual(x[2], y[1])
            self.assertLessEqual(L[-1][2], P[-1][2] + 0.301)

    def test_cada_persona_en_su_subtitulo(self):
        P = habla("Hola Pedro") + [[p, a, b, "y"] for p, a, b, _ in habla("Hola Ana", 0.62)]
        self.assertEqual([x[3] for x in leer(srt(P, 2.0))], [["Hola Pedro"], ["Hola Ana"]])


class Montaje(unittest.TestCase):
    SR = 1000

    def frase(self, texto, quien, seg):
        w = np.zeros(int(seg * self.SR), "float32")
        w[100:200] = 0.5  # la primera palabra suena en el segundo 0,1
        return {"w": w, "pal": [[texto, 0.1, 0.2]], "quien": quien, "parte": 0}

    def test_cada_palabra_cae_donde_suena(self):
        F = [self.frase("a", "x", 1), self.frase("b", "x", 2), self.frase("c", "y", 1.5)]
        for w, P in (montar(F, self.SR), unir([montar(F, self.SR), montar(F[1:], self.SR)], self.SR)):
            for _, a, b, _ in P:
                self.assertTrue((w[round(a * self.SR) : round(b * self.SR)] == 0.5).all())
                self.assertEqual(w[round(a * self.SR) - 1], 0)

    def test_se_guarda_y_se_recupera(self):
        with tempfile.TemporaryDirectory() as d:
            U = {"sr": self.SR, "frases": [self.frase("añó", "x", 1)], "vels": {"v": 1.0}}
            guardar_frases(d + "/u.zip", U)
            V = leer_frases(d + "/u.zip")
        self.assertEqual(V["frases"][0]["pal"], [["añó", 0.1, 0.2]])
        self.assertLess(np.abs(V["frases"][0]["w"] - U["frases"][0]["w"]).max(), 1e-3)


class Director(unittest.TestCase):
    def test_respeta_lo_marcado_y_aguanta_respuestas_raras(self):
        F = [("", "a", None), ("", "b", "triste"), ("", "c", None), ("", "d", None)]
        r = "1: miedo\n2: alegre\n3: neutral\nblablá"
        self.assertEqual(director.emociones(F, "Terror", lambda *_: r), ["miedo", "triste", "normal", "normal"])

    def test_en_los_de_risa_no_hay_dramas(self):
        F = [("", "a", None), ("", "b", None), ("", "c", "enojado")]
        self.assertEqual(director.emociones(F, "TikTok", lambda *_: "1: triste\n2: alegre\n3: normal"), ["normal", "alegre", "enojado"])

    def test_guiones_largos_por_ventanas(self):
        veces = []

        def r(_, u, __):
            veces.append(u)
            return "\n".join(f"{i}: miedo" for i in range(1, 21))

        self.assertEqual(director.emociones([("Ana", f"f{i}", None) for i in range(45)], "Terror", r), ["miedo"] * 45)
        self.assertEqual(len(veces), 3)
        self.assertIn("Lo que pasó antes", veces[1])


if __name__ == "__main__":
    unittest.main()
