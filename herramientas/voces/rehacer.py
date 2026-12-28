"""en Colab: rehace una voz para que suene a persona y no a locutor. Despues se elige a oido.

  rehacer.py disenar gael,kira      diez intentos de cada voz y cuatro de cada emocion, con el modelo que crea voces
  rehacer.py actuar gael=4,kira=1   las emociones del intento elegido: el gesto sale de lo actuado; quien habla, de su voz normal

Va en /content/fabelira junto a disenar.py, tonos-rehechas.json y los archivos de motor/colab. Deja todo en rehechas/.
"""

import copy
import difflib
import glob
import json
import os
import sys

import librosa
import numpy as np
import soundfile as sf
import torch
from disenar import HUMANA, V
from faster_whisper import WhisperModel
from identidad import SUYA, propia
from qwen_tts import Qwen3TTSModel
from texto import palabras

B = "/content/fabelira/"
D = B + "rehechas/"
FICHAS = {v[0]: v for v in V}
with open(B + "tonos-rehechas.json") as f:
    TEXTOS = json.load(f)
COMO = {
    "alegre": "Now truly happy, laughing softly while speaking, bright and moved with joy, voice smiling.",
    "triste": "Now grieving, voice breaking and low, holding back tears, a slow sigh before speaking, long pauses.",
    "enojado": "Now furious, raising the voice, sharp and hurt, breathing hard, almost shouting.",
    "miedo": "Now terrified, trembling whisper-like voice, short shaky breaths, trying not to be heard.",
}


def modelo(nombre):
    m = Qwen3TTSModel.from_pretrained(B + "modelos/" + nombre, device_map="cuda:0", dtype=torch.float16, attn_implementation="sdpa")
    entero = m.model.speech_tokenizer.decode

    def de_uno_en_uno(lista):
        sal = []
        torch.cuda.empty_cache()
        for x in lista:
            w, sr = entero([x])
            sal += list(w)
        return sal, sr

    m.model.speech_tokenizer.decode = de_uno_en_uno
    return m


def disenar(ids):
    m = modelo("disenio")

    def crear(texto, como, n, semilla):
        torch.manual_seed(semilla)
        return m.generate_voice_design(text=[texto] * n, language=["Spanish"] * n, instruct=[HUMANA + como] * n, max_new_tokens=230)

    for i in ids:
        *_, como, texto = FICHAS[i]
        for k, w in enumerate((s := crear(texto, como, 10, 900))[0]):
            sf.write(f"{D}{i}_{k}.wav", w, s[1])
        for t, dice in TEXTOS.items():
            for k, w in enumerate((s := crear(dice, como.split(":")[0] + ". " + COMO[t], 4, 77))[0]):
                sf.write(f"{D}{i}-{t}_{k}.wav", w, s[1])
        print("lista", i, flush=True)


def actuar(elegidas):
    m = modelo("base")
    oido = WhisperModel(B + "modelos/oido", device="cuda", compute_type="float16")

    def imita(ref, dice):
        return m.create_voice_clone_prompt(ref_audio=ref, ref_text=dice)[0]

    def huella(ref):
        x = m.create_voice_clone_prompt(ref_audio=ref, x_vector_only_mode=True)[0].ref_spk_embedding
        return propia(x.float().flatten().cpu().numpy())

    def fiel(w, sr, dice):
        s = oido.transcribe(librosa.resample(w, orig_sr=sr, target_sr=16000), language="es", beam_size=2)[0]
        return difflib.SequenceMatcher(None, palabras(dice), palabras(" ".join(x.text for x in s)), autojunk=False).ratio()

    for i, k in elegidas.items():
        normal = f"{D}{i}_{k}.wav"
        base = imita(normal, FICHAS[i][6])
        quien = huella(normal)
        for t, dice in TEXTOS.items():
            gestos = [imita(p, dice) for p in sorted(glob.glob(f"{D}{i}-{t}_?.wav"))]
            mejor = (-1.0, 0.0, None, 0)
            for vez in range(3):  # si ninguna suena a la misma persona, la ultima vez parte de su voz normal
                pide = [copy.copy(g) for g in (gestos if vez < 2 else [base] * 4)]
                for p in pide:
                    p.ref_spk_embedding = base.ref_spk_embedding
                torch.manual_seed(40 + 500 * vez)
                ws, sr = m.generate_voice_clone(
                    text=[dice] * len(pide), language=["Spanish"] * len(pide), voice_clone_prompt=pide, max_new_tokens=230
                )
                for w in (np.asarray(x, "float32") for x in ws):
                    if len(w) > 2 * sr:
                        p = float(huella((w, sr)) @ quien)
                        mejor = max(mejor, (p + fiel(w, sr, dice), p, w, sr), key=lambda x: x[0])
                if mejor[1] >= SUYA:
                    break
            if mejor[2] is None:
                print(i, t, "sin ninguna toma buena", flush=True)
                continue
            sf.write(f"{D}{i}-{t}.ogg", mejor[2], mejor[3], format="OGG", subtype="VORBIS")
            print(i, t, "parecido", round(mejor[1], 2), flush=True)


if __name__ == "__main__":
    os.makedirs(D, exist_ok=True)
    if sys.argv[1] == "disenar":
        disenar(sys.argv[2].split(","))
    else:
        actuar(dict(x.split("=") for x in sys.argv[2].split(",")))
