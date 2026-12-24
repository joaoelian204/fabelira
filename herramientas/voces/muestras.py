"""en Colab: con cada voz elegida crea su muestra (una frase distinta a la de referencia), 3 tomas a la vez, y deja la mejor"""

import difflib
import os
import subprocess
import sys
import time

sys.path.insert(0, "/content")
import librosa
import numpy as np
import soundfile as sf
import torch
from disenar import V, palabras, tono
from faster_whisper import WhisperModel
from frases import D
from qwen_tts import Qwen3TTSModel

M = Qwen3TTSModel.from_pretrained("/content/m/base", device_map="cuda:0", dtype=torch.float16, attn_implementation="sdpa")
_d = M.model.speech_tokenizer.decode


def deco(L):
    s = []
    torch.cuda.empty_cache()
    for x in L:
        a, sr = _d([x])
        s += list(a)
    return s, sr


M.model.speech_tokenizer.decode = deco
w = WhisperModel("/content/m/oido", device="cuda", compute_type="float16")
P = {v[0]: M.create_voice_clone_prompt(ref_audio=f"/content/voces/voz-{v[0]}.wav", ref_text=v[6])[0] for v in V}
R = {}
os.makedirs("/content/mu", exist_ok=True)
for sem in range(2):
    t0 = time.time()
    torch.manual_seed(7 + sem)
    ids = [v[0] for v in V]
    ws, sr = M.generate_voice_clone(
        text=[D[i] for i in ids], language=["Spanish"] * len(ids), voice_clone_prompt=[P[i] for i in ids], max_new_tokens=260
    )
    print("tanda", round(time.time() - t0), "s para", round(sum(map(len, ws)) / sr), "s", flush=True)
    for i, x in zip(ids, ws):
        x = np.asarray(x, "float32")
        h = " ".join(s.text for s in w.transcribe(librosa.resample(x, orig_sr=sr, target_sr=16000), language="es", beam_size=3)[0])
        f = difflib.SequenceMatcher(None, palabras(D[i]), palabras(h), autojunk=False).ratio()
        if i not in R or f > R[i][0] + 0.03:
            R[i] = (round(f, 3), round(len(x) / sr, 1), tono(x, sr), h if f < 0.95 else "")
            sf.write("/content/t.wav", x, sr)
            subprocess.run(
                [
                    "ffmpeg",
                    "-y",
                    "-v",
                    "error",
                    "-i",
                    "/content/t.wav",
                    "-af",
                    "loudnorm=I=-15:TP=-1.5:LRA=11",
                    "-ar",
                    "44100",
                    "-ac",
                    "1",
                    "-c:a",
                    "pcm_s16le",
                    f"/content/mu/{i}.wav",
                ],
                check=True,
            )
for k, v in R.items():
    print(k, *v)
subprocess.run("cd /content; tar czf voces.tgz mu el.json -C /content/voces " + " ".join(f"voz-{v[0]}.wav" for v in V), shell=True)
print("FIN")
