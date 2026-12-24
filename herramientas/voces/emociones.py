"""Se ejecuta en Colab. Cada voz actua cuatro emociones: la imita el mismo modelo que narra los guiones, asi sigue siendo la misma persona.
(Pedirle la voz triste a VoiceDesign crea a otra persona: medido con ECAPA, 0,1 a 0,5 de parecido frente a 0,8 de este modo.)

  emociones.py grabar bruno,noa 6      varias tomas de cada emocion en /content/emo/act
  emociones.py elegir bruno,noa        deja la mejor en /content/emo/tonos y sus textos en tonos.json"""

import difflib
import glob
import json
import os
import subprocess
import sys

sys.path.insert(0, "/content/fabelira")
import librosa
import numpy as np
import soundfile as sf
import torch
from texto import palabras

D = "/content/emo"
TEXTOS = {  # los mismos que en tonos.json, que es lo que lee armar.py
    "alegre": "¡No lo puedo creer, lo logramos! ¡Ja, ja, ja! Es el mejor día de mi vida, de verdad. ¡Ven, dame un abrazo, tenemos que celebrarlo!",
    "triste": "Ya no va a volver... y yo no pude despedirme. Todavía guardo su taza en la mesa, como si mañana... como si mañana fuera a llegar.",
    "enojado": "¡Ya basta! ¡Me mentiste en la cara todo este tiempo! ¡No quiero escucharte más! ¡Vete! ¡Vete ahora mismo de mi casa!",
    "miedo": "No, no, no... hay alguien ahí afuera. Escucha... está subiendo las escaleras. Por favor... por favor, no hagas ruido.",
}
# hacia donde debe ir cada emocion: tono (semitonos), fuerza (decibelios), velocidad (proporcion) y variedad (semitonos)
HACIA = {"alegre": (1, 0.3, 2, 0.5), "triste": (-1, -0.7, -6, -0.2), "enojado": (0.8, 0.8, 5, 0.3), "miedo": (-0.4, -1, -3, 0.3)}


def grabar(ids, n):
    from faster_whisper import WhisperModel
    from qwen_tts import Qwen3TTSModel

    fichas = {v["id"]: v for v in json.load(open(D + "/voces.json"))}
    os.makedirs(D + "/act", exist_ok=True)
    m = Qwen3TTSModel.from_pretrained(
        "/content/fabelira/modelos/base", device_map="cuda:0", dtype=torch.float16, attn_implementation="sdpa"
    )
    entero = m.model.speech_tokenizer.decode

    def decodifica(lista):
        sal = []
        torch.cuda.empty_cache()
        for x in lista:
            w, sr = entero([x])
            sal += list(w)
        return sal, sr

    m.model.speech_tokenizer.decode = decodifica
    oido = WhisperModel("/content/fabelira/modelos/oido", device="cuda", compute_type="float16")
    ref = {v: m.create_voice_clone_prompt(ref_audio=f"{D}/voces/{v}.wav", ref_text=fichas[v]["texto"])[0] for v in ids}
    todas = [(v, t, k) for v in ids for t in TEXTOS for k in range(n)]
    for i in range(0, len(todas), 16):
        b = todas[i : i + 16]
        torch.manual_seed(70 + i)
        ws, sr = m.generate_voice_clone(
            text=[TEXTOS[t] for _, t, _ in b],
            language=["Spanish"] * len(b),
            voice_clone_prompt=[ref[v] for v, _, _ in b],
            max_new_tokens=230,
            temperature=1.0,
            subtalker_temperature=1.0,
        )
        for (v, t, k), w in zip(b, ws):
            w = np.asarray(w, "float32")
            seg, _ = oido.transcribe(librosa.resample(w, orig_sr=sr, target_sr=16000), language="es", beam_size=2, word_timestamps=True)
            ps = [p for s in seg for p in (s.words or [])]
            dicho = palabras(" ".join(p.word for p in ps))
            if difflib.SequenceMatcher(None, palabras(TEXTOS[t]), dicho, autojunk=False).ratio() > 0.9:
                w = w[max(0, int((ps[0].start - 0.1) * sr)) : int((ps[-1].end + 0.3) * sr)]
                sf.write(f"{D}/act/{v}-{t}-{k}.wav", w, sr)
        print("tanda", i, "de", len(todas), flush=True)


def medir(w, sr):
    f = librosa.yin(w, fmin=60, fmax=450, sr=sr, frame_length=2048)
    r = librosa.feature.rms(y=w, frame_length=2048)[0][: len(f)]
    suena = r > r.max() * 0.15
    f = f[: len(r)][suena]
    m = np.median(f)
    return float(m), float(20 * np.log10(np.sqrt((r[suena] ** 2).mean()))), float(np.std(12 * np.log2(f / m)))


def elegir(ids):
    import torchaudio

    if not hasattr(torchaudio, "list_audio_backends"):
        torchaudio.list_audio_backends = lambda: ["soundfile"]
    from speechbrain.inference.speaker import EncoderClassifier

    quien = EncoderClassifier.from_hparams("speechbrain/spkrec-ecapa-voxceleb", savedir=D + "/ecapa", run_opts={"device": "cuda"})

    def huella(w, sr):
        x = quien.encode_batch(torch.tensor(librosa.resample(w, orig_sr=sr, target_sr=16000))[None])[0, 0]
        return (x / x.norm()).cpu().numpy()

    os.makedirs(D + "/tonos", exist_ok=True)
    for v in ids:
        w, sr = sf.read(f"{D}/voces/{v}.wav", dtype="float32")
        propia = huella(w, sr)
        tomas = {}
        for t in TEXTOS:
            for p in sorted(glob.glob(f"{D}/act/{v}-{t}-*.wav")):
                w, sr = sf.read(p, dtype="float32")
                tomas.setdefault(t, []).append((p, float(huella(w, sr) @ propia), *medir(w, sr), len(TEXTOS[t]) / (len(w) / sr)))
        # lo normal de esta voz es el punto medio de todas sus tomas
        base = [float(np.median([x[i] for l in tomas.values() for x in l])) for i in (2, 3, 4, 5)]
        for t, l in tomas.items():

            def nota(x, h=HACIA[t]):
                cambio = (12 * np.log2(x[2] / base[0]), x[3] - base[1], np.log(x[5] / base[3]), x[4] - base[2])
                # que siga siendo la misma persona pesa mas que lo mucho que actue
                return sum(a * b for a, b in zip(h, cambio)) - 60 * max(0, 0.80 - x[1])

            g = max(l, key=nota)
            subprocess.run(
                ["ffmpeg", "-y", "-v", "error", "-i", g[0], "-c:a", "libvorbis", "-q:a", "7", f"{D}/tonos/{v}-{t}.ogg"], check=True
            )
            print(
                f"{v} {t}: persona {g[1]:.2f}, tono {12 * np.log2(g[2] / base[0]):+.1f} semitonos, fuerza {g[3] - base[1]:+.1f} dB,",
                f"ritmo {100 * (g[5] / base[3] - 1):+.0f} %",
                flush=True,
            )
    with open(D + "/tonos.json", "w") as f:
        json.dump(TEXTOS, f, ensure_ascii=False)


if __name__ == "__main__":
    voces = sys.argv[2].split(",")
    if sys.argv[1] == "grabar":
        grabar(voces, int(sys.argv[3]))
    else:
        elegir(voces)
    print("FIN", flush=True)
