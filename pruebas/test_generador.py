"""El generador entero con modelos simulados: cada voz «habla» con un tono propio y cada palabra suena un rato conocido.
Así se comprueba, en el audio final, que cada quien usa su voz y que los subtítulos caen donde suena cada palabra."""

import contextlib
import io
import json
import os
import re
import shutil
import sys
import tempfile
import types
import unittest
import wave
from unittest import mock

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "motor", "colab"))
import trabajador  # noqa: E402
from montaje import leer_frases  # noqa: E402

SR = 24000
TONO = {"v1": 220, "v2": 440, "v3": 880}  # Hz
dichas = []  # lo que se pidió decir: (voz, emoción, texto)
sonidos = {}  # por cantidad de muestras: las palabras y sus tiempos, para el que «escucha»


def hablar(texto, ref):
    """Silencio, y luego un tono por palabra, más largo cuanto más larga es, con 0,1 s entre ellas. Tras un punto, 1,62 s: una pausa que se debe acortar."""
    voz, emocion = ref
    dichas.append((voz, emocion, texto))
    w = [np.zeros(int((0.4 + 0.001 * len(dichas)) * SR), "float32")]
    n = len(w[0])
    ps = []
    for p in texto.split():
        k = int((0.16 + 0.037 * len(p)) * SR)
        w.append((0.3 * np.sin(2 * np.pi * TONO[voz] * np.arange(k) / SR)).astype("float32"))
        antes = 0.3 if not ps or ps[-1].word[-1] in ".!?" else 0.0  # se adelanta tras las pausas, como el de verdad
        ps.append(types.SimpleNamespace(word=p, start=n / SR - antes, end=(n + k) / SR))
        h = int((1.62 if p[-1] in ".!?" else 0.1) * SR)
        w.append(np.zeros(h, "float32"))
        n += k + h
    w = np.concatenate(w)
    sonidos[len(w)] = ps
    return w


class Modelo:
    def __init__(self):
        self.model = types.SimpleNamespace(speech_tokenizer=types.SimpleNamespace(decode=None))

    @classmethod
    def from_pretrained(cls, *a, **k):
        return cls()

    def create_voice_clone_prompt(self, ref_audio, ref_text=None, x_vector_only_mode=False):
        nombre = os.path.basename(ref_audio)[:-4] if isinstance(ref_audio, str) else "v1"
        voz, _, emocion = nombre.partition("-")
        x = [types.SimpleNamespace(ref=(voz, emocion), ref_spk_embedding=Vector((voz, emocion)))]
        return x

    def generate_voice_clone(self, text, language, voice_clone_prompt, **k):
        assert len(text) == len(voice_clone_prompt) == len(language)
        for r in voice_clone_prompt:  # con cualquier emocion, quien habla sale de la grabacion normal de esa voz
            assert r.ref_spk_embedding.de == (r.ref[0], ""), r.ref
        return [hablar(t, r.ref) for t, r in zip(text, voice_clone_prompt)], SR


class Vector:
    float = flatten = cpu = lambda self: self

    def __init__(self, de):
        self.de = de

    def numpy(self):
        return np.arange(2048, dtype="float32")


class Oido:
    def __init__(self, *a, **k):
        pass

    def transcribe(self, w, **k):
        return [types.SimpleNamespace(words=sonidos.get(len(w), []))], None


def falsos():
    torch = types.SimpleNamespace(
        float16=0,
        manual_seed=lambda s: None,
        OutOfMemoryError=MemoryError,
        cuda=types.SimpleNamespace(is_available=lambda: True, empty_cache=lambda: None),
        nn=types.SimpleNamespace(functional=types.SimpleNamespace(cosine_similarity=lambda *a, **k: 0.9)),
    )

    def leer(p, dtype=None):
        with wave.open(p) as h:
            return np.frombuffer(h.readframes(h.getnframes()), "<i2").astype("float32") / 32767, h.getframerate()

    def escribir(p, w, sr):
        with wave.open(p, "wb") as h:
            h.setnchannels(1)
            h.setsampwidth(2)
            h.setframerate(sr)
            h.writeframes((np.clip(w, -1, 1) * 32767).astype("<i2").tobytes())

    sf = types.SimpleNamespace(read=leer, write=escribir, info=lambda p: types.SimpleNamespace(duration=len(leer(p)[0]) / leer(p)[1]))
    return {
        "torch": torch,
        "soundfile": sf,
        "librosa": types.SimpleNamespace(resample=lambda w, **k: w),
        "faster_whisper": types.SimpleNamespace(WhisperModel=Oido),
        "qwen_tts": types.SimpleNamespace(Qwen3TTSModel=Modelo),
    }


class Fin(Exception):
    pass


def encargo(num, **mas):
    voces = {
        v: {
            "ref": v + ".wav",
            "texto": "x",
            "ritmo": 1 if v == "v1" else 99,
            "pausa": 0.5,
            "tonos": {"triste": {"ref": v + "-triste.wav", "texto": "y"}},
        }
        for v in TONO
    }
    partes = [
        {
            "archivo": "01 - Uno",
            "frases": [
                {"texto": "Era de noche. Nadie salía de su casa.", "quien": "Narrador", "voz": "v1", "tono": None},
                {"texto": "¿Quién anda ahí afuera?", "quien": "Ana", "voz": "v2", "tono": "triste"},
            ],
        },
        {"archivo": "02 - Dos", "frases": [{"texto": "Soy yo, tu vecino del 5.", "quien": "Luis", "voz": "v3", "tono": None}]},
    ]
    return {
        "num": num,
        "voces": voces,
        "partes": partes,
        "completo": "00 - Todo",
        "subtitulos": "normales",
        "subir": {n + x: n + x for n in ("01 - Uno", "02 - Dos", "00 - Todo") for x in (".wav", ".srt")},
        **mas,
    }


@unittest.skipUnless(shutil.which("ffmpeg"), "hace falta ffmpeg")
class Generador(unittest.TestCase):
    def correr(self, *encargos):
        """Hace los encargos uno detrás de otro y devuelve la carpeta con lo que se habría subido a Drive y los estados finales."""
        dichas.clear()
        d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        os.makedirs(d + "/drive")
        open(d + "/modelos.ok", "w").close()
        for v in TONO:
            with wave.open(f"{d}/{v}.wav", "wb") as h:
                h.setparams((1, 2, SR, 0, "NONE", ""))
                h.writeframes(bytes(SR))
        cola = list(encargos)
        finales = []

        def subir(ruta, nombre):
            shutil.copy(ruta, d + "/drive/" + nombre)
            return {"id": nombre, "md5Checksum": "x"}

        def dormir(_):
            # solo se espera cuando no hay encargo: se entrega el siguiente
            if os.path.exists(d + "/estado.json"):
                with open(d + "/estado.json") as f:
                    E = json.load(f)
                if E["fase"] in ("hecho", "error"):
                    finales.append(E)
            if not cola:
                raise Fin
            with open(d + "/trabajo.json", "w") as f:
                json.dump(cola.pop(0), f)

        reloj = types.SimpleNamespace(time=lambda: 0.0, sleep=dormir)
        hilo = types.SimpleNamespace(Thread=lambda **k: types.SimpleNamespace(start=lambda: None, join=lambda t: None))
        with (
            mock.patch.dict(sys.modules, falsos()),
            mock.patch.multiple(trabajador, B=d, subir=subir, time=reloj, threading=hilo),
            contextlib.redirect_stdout(io.StringIO()),
            self.assertRaises(Fin),
        ):
            trabajador.main()
        return d, finales

    def subtitulos_en_su_sitio(self, d, nombre):
        """Cada subtítulo empieza cuando empieza a sonar algo y mientras dura, suena la voz que toca."""
        with wave.open(f"{d}/drive/{nombre}.wav") as h:
            sr = h.getframerate()
            w = np.frombuffer(h.readframes(h.getnframes()), "<i2").astype("float32") / 32767
        with open(f"{d}/drive/{nombre}.srt", encoding="utf-8", newline="") as f:
            s = f.read()
        bloques = re.findall(r"(\d+):(\d+):(\d+),(\d+) --> .*?\r\n(.*?)\r\n(?:\r\n|$)", s, re.S)
        self.assertTrue(bloques)
        suena = np.flatnonzero(np.abs(w) > 0.05)
        self.assertLess(suena[0] / sr, 0.1, "empieza con silencio de más")
        self.assertLess(len(w) / sr - suena[-1] / sr, 0.35, "acaba con silencio de más")
        for h_, m, s_, ms, t in bloques:
            a = int((int(h_) * 3600 + int(m) * 60 + int(s_) + int(ms) / 1000) * sr)
            antes, despues = np.abs(w[max(0, a - int(0.06 * sr)) : a - int(0.02 * sr)]), np.abs(w[a + int(0.02 * sr) : a + int(0.06 * sr)])
            self.assertGreater(despues.max(), 0.05, f"«{t}» sale antes de sonar")
            self.assertLess(antes.max(initial=0), 0.02, f"«{t}» sale tarde")
        return w, sr, " ".join(b[4].replace("\r\n", " ") for b in bloques)

    def tonos(self, w, sr):
        """Qué voces suenan y en qué orden."""
        n = sr // 10
        sal = []
        for i in range(0, len(w) - n, n):
            x = w[i : i + n]
            if np.abs(x).max() > 0.05 and np.abs(x[: n // 4]).max() > 0.05 and np.abs(x[-n // 4 :]).max() > 0.05:
                f = np.fft.rfft(x).__abs__().argmax() * 10
                v = min(TONO, key=lambda k: abs(TONO[k] - f))
                if not sal or sal[-1] != v:
                    sal.append(v)
        return sal

    def test_cada_quien_con_su_voz_y_los_subtitulos_en_su_sitio(self):
        d, (E,) = self.correr(encargo(1))
        self.assertEqual(E["fase"], "hecho", E.get("error"))
        self.assertEqual(len(E["archivos"]), 6)
        w, sr, t = self.subtitulos_en_su_sitio(d, "01 - Uno")
        self.assertEqual(self.tonos(w, sr), ["v1", "v2"])
        self.assertEqual(t, "Era de noche. Nadie salía de su casa. ¿Quién anda ahí afuera?")
        w, sr, t = self.subtitulos_en_su_sitio(d, "00 - Todo")
        self.assertEqual(self.tonos(w, sr), ["v1", "v2", "v3"])
        self.assertTrue(t.endswith("Soy yo, tu vecino del 5."), t)  # la cifra, como se escribió
        self.assertIn(("v2", "triste", "¿Quién anda ahí afuera?"), dichas)
        self.assertIn(("v3", "", "Soy yo, tu vecino del cinco."), dichas)

    def test_repetir_una_frase_no_toca_las_demas(self):
        otra = encargo(2, repetir={"n": 1, "parte": 0, "texto": "¿Quién vive aquí?", "tono": "normal"}, traido=False)
        d, (_, E) = self.correr(encargo(1), otra)
        self.assertEqual(E["fase"], "hecho", E.get("error"))
        self.assertEqual({a["nombre"] for a in E["archivos"]}, {n + x for n in ("01 - Uno", "00 - Todo") for x in (".wav", ".srt")})
        _, _, t = self.subtitulos_en_su_sitio(d, "00 - Todo")
        self.assertEqual(t, "Era de noche. Nadie salía de su casa. ¿Quién vive aquí? Soy yo, tu vecino del 5.")
        self.assertEqual({x[2] for x in dichas[-4:]}, {"¿Quién vive aquí?"})
        self.assertEqual([f["dice"] for f in leer_frases(d + "/ultimo.zip")["frases"]][1], "¿Quién vive aquí?")

    def test_repetir_con_otra_maquina(self):
        d, _ = self.correr(encargo(1))
        with open(d + "/ultimo.zip", "rb") as f:
            guardado = f.read()
        real = leer_frases

        def traer(ruta):  # como si el puente lo acabara de subir
            with open(ruta, "wb") as f:
                f.write(guardado)
            return real(ruta)

        with mock.patch.object(trabajador, "leer_frases", traer):
            otra = encargo(1, repetir={"n": 2, "parte": 1, "texto": "", "tono": "triste"}, traido=True)
            d, (E,) = self.correr(otra)
        self.assertEqual(E["fase"], "hecho", E.get("error"))
        w, sr, _ = self.subtitulos_en_su_sitio(d, "00 - Todo")
        self.assertEqual(self.tonos(w, sr), ["v1", "v2", "v3"])
        self.assertEqual({x[:2] for x in dichas if x[2].startswith("Soy")}, {("v3", "triste")})

    def test_sin_subtitulos_ni_texto(self):
        _, (E,) = self.correr(encargo(1, subtitulos=None))
        self.assertEqual(len(E["archivos"]), 3)
        J = encargo(1)
        for p in J["partes"]:
            for f in p["frases"]:
                f["texto"] = "***"
        _, (E,) = self.correr(J)
        self.assertIn("SIN_TEXTO", E["error"])


if __name__ == "__main__":
    unittest.main()
