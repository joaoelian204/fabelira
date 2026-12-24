"""Se ejecuta en Colab. Crea las voces inventadas: el modelo VoiceDesign las hace a partir de una descripcion (no son personas reales).
Por cada voz hace varios intentos, los escucha con Whisper y se queda con el que mejor dice el texto."""

import difflib
import json
import os
import re
import sys
import time
import unicodedata

try:
    import numpy as np
    import soundfile as sf
    import torch
except ImportError:
    pass
MX = "Native Latin American Spanish speaker with a neutral Mexican accent. Studio quality, close microphone, no background noise. "
V = [
    # id, nombre, genero, estilo, descripcion corta, instruccion, texto de referencia
    (
        "bruno",
        "Bruno",
        "h",
        "Terror",
        "grave y tenebroso",
        "Male, 45 years old, very deep and dark voice, slightly raspy. Horror storyteller: slow, tense, menacing, almost whispering at times, with suspenseful pauses.",
        "Eran las tres de la mañana... cuando escuché que alguien susurraba mi nombre. Lo peor es que yo... vivo completamente solo.",
    ),
    (
        "ulises",
        "Ulises",
        "h",
        "Terror",
        "susurro inquietante",
        "Male, 35 years old, low breathy whispering voice. Creepy, intimate and nervous, as if someone could hear him, fear growing with every sentence.",
        "No hagas ruido. Hay algo detrás de la puerta, y lleva horas respirando. Si lo escuchas reír... no mires.",
    ),
    (
        "damian",
        "Damián",
        "h",
        "Historias",
        "narrador de documental",
        "Male, 40 years old, warm deep baritone, cinematic documentary narrator. Confident, engaging, with rich intonation and dramatic emphasis on the key words.",
        "Nadie lo sabía entonces, pero aquel hombre estaba a punto de cambiar la historia para siempre. Y todo empezó con un simple error.",
    ),
    (
        "leo",
        "Leo",
        "h",
        "TikTok",
        "joven y con mucha energía",
        "Adult man, 26 years old, clearly masculine low-medium pitched voice with chest resonance, energetic. Viral TikTok storyteller: fast paced, excited, playful, very expressive, hooks the listener from the first second.",
        "¡No vas a creer lo que hizo este tipo! Compró una isla por error, y lo que encontró ahí... ¡te va a volar la cabeza!",
    ),
    (
        "thiago",
        "Thiago",
        "h",
        "TikTok",
        "relajado y con humor",
        "Adult man, 32 years old, clearly masculine, low relaxed voice, casual, funny and ironic, with a smile. Talks like telling gossip to a close friend, natural rhythm, lively ups and downs.",
        "A ver, te cuento, porque esto está buenísimo. El tipo llega tarde, sin zapatos, ¡y encima pide un aumento! ¿Tú qué harías?",
    ),
    (
        "marco",
        "Marco",
        "h",
        "Tutorial",
        "claro y amable",
        "Adult man, 36 years old, clearly masculine, low warm friendly voice with chest resonance. Tutorial presenter: upbeat, confident, conversational, excellent diction, steady pace.",
        "Hola, hoy te voy a enseñar un truco que te va a ahorrar horas de trabajo. Es muy fácil, así que vamos paso a paso.",
    ),
    (
        "gael",
        "Gael",
        "h",
        "Emotivo",
        "cálido y profundo",
        "Male, 38 years old, soft warm voice full of emotion. Moving and inspirational, vulnerable, close to tears, then hopeful at the end.",
        "Mi papá trabajó toda su vida para que yo pudiera estudiar. El día que me gradué, él ya no estaba... pero sé que me estaba mirando.",
    ),
    (
        "victor",
        "Víctor",
        "h",
        "Épico",
        "potente, de tráiler",
        "Male, 50 years old, powerful epic movie trailer voice, deep and resonant. Intense, solemn, building up tension to a strong climax.",
        "En un mundo donde todos se rindieron, un solo hombre decidió luchar. Esta es la batalla que nadie se atrevió a contar.",
    ),
    (
        "noa",
        "Noa",
        "m",
        "Terror",
        "suave y escalofriante",
        "Female, 34 years old, soft low eerie voice. Horror storyteller: calm but chilling, breathy, intimate, with short suspenseful pauses and a hint of fear.",
        "La niña sonrió y me señaló la ventana. Me dijo: ella siempre te mira cuando duermes... Entonces, la luz se apagó.",
    ),
    (
        "abril",
        "Abril",
        "m",
        "Terror",
        "asustada, muy real",
        "Female, 28 years old, medium-low pitched trembling scared voice, short breaths. Telling a terrifying real experience, on the edge of panic, very natural and raw.",
        "Te juro que cerré la puerta con llave. ¡La cerré! Y cuando volteé... estaba abierta, y había huellas mojadas en el piso.",
    ),
    (
        "renata",
        "Renata",
        "m",
        "Historias",
        "narradora envolvente",
        "Female, 36 years old, rich velvety voice, captivating storyteller. Expressive, mysterious, elegant intonation, emphasis on surprising details.",
        "Dicen que en ese pueblo el tiempo se detuvo. Y cuando por fin abrieron la vieja casa, encontraron la mesa servida para cinco.",
    ),
    (
        "mia",
        "Mía",
        "m",
        "TikTok",
        "juvenil y muy alegre",
        "Female, 21 years old, bright bubbly voice. Viral TikTok creator: fast, excited, amused, laughing tone, very expressive and catchy.",
        "¡Espera, espera, no te vayas! Porque lo que pasó después es una locura. Yo me quedé así, ¡con la boca abierta!",
    ),
    (
        "zoe",
        "Zoe",
        "m",
        "TikTok",
        "pícara, de chisme",
        "Female, 27 years old, confident sassy voice with a smirk. Tells juicy gossip to her best friend: playful, dramatic, intrigued, natural pauses.",
        "Amiga, siéntate, porque este chisme está fuerte. Resulta que ella lo sabía todo... ¡y no dijo ni una sola palabra!",
    ),
    (
        "sara",
        "Sara",
        "m",
        "Tutorial",
        "cercana y clara",
        "Female, 30 years old, clear warm friendly voice. Tutorial presenter: upbeat, encouraging, conversational, excellent diction, steady lively pace.",
        "¿Listo para empezar? Primero abre la aplicación y busca este botón. ¿Lo ves? Perfecto, ahora viene la mejor parte.",
    ),
    (
        "emma",
        "Emma",
        "m",
        "Emotivo",
        "dulce y conmovedora",
        "Female, 33 years old, tender gentle voice full of feeling. Heartfelt and nostalgic, voice almost breaking, ending with hope.",
        "Guardó esa carta durante cuarenta años. Nunca se atrevió a enviarla... hasta el día en que él volvió a tocar su puerta.",
    ),
    (
        "kira",
        "Kira",
        "m",
        "Épico",
        "firme e intensa",
        "Female, 40 years old, strong commanding voice, deep for a woman. Epic trailer narration: intense, solemn, dramatic, rising to a powerful finish.",
        "Le dijeron que era imposible. Que ninguna mujer había llegado tan lejos. Ella no respondió... simplemente, avanzó.",
    ),
]


def palabras(t):
    t = unicodedata.normalize("NFD", t.lower())
    return re.sub(r"[^a-z0-9 ]", "", "".join(c for c in t if unicodedata.category(c) != "Mn")).split()


def tono(x, sr):
    f = []
    N = int(0.04 * sr)
    for i in range(0, len(x) - N, N):
        s = x[i : i + N] * np.hanning(N)
        if np.sqrt((s**2).mean()) < 0.02:
            continue
        c = np.fft.irfft(np.abs(np.fft.rfft(s, 4 * N)) ** 2)[:N]
        a, b = sr // 400, sr // 60
        k = a + c[a:b].argmax()
        if c[k] > 0.45 * c[0]:
            f.append(sr / k)
    f = np.array(f or [1.0])
    m = np.median(f)
    return round(float(m)), round(float(np.std(12 * np.log2(f / m))), 1)


if __name__ == "__main__":
    import librosa
    from faster_whisper import WhisperModel
    from qwen_tts import Qwen3TTSModel

    S = "/content/vd"
    os.makedirs(S, exist_ok=True)
    solo = sys.argv[1:]
    L = [v for v in V if not solo or v[0] in solo]
    t0 = time.time()
    m = Qwen3TTSModel.from_pretrained("/content/m/disenio", device_map="cuda:0", dtype=torch.float16, attn_implementation="sdpa")
    w = WhisperModel("/content/m/oido", device="cuda", compute_type="float16")
    print("cargado", round(time.time() - t0), flush=True)
    R = json.load(open(S + "/r.json")) if os.path.exists(S + "/r.json") else {}
    N = 3
    A = [(v, k) for v in L for k in range(N)]  # todo en lotes de 12: tarda casi lo mismo que uno solo
    for i in range(0, len(A), 12):
        b = A[i : i + 12]
        torch.manual_seed(500 + i)
        t0 = time.time()
        ws, sr = m.generate_voice_design(
            text=[v[6] for v, _ in b], language=["Spanish"] * len(b), instruct=[MX + v[5] for v, _ in b], max_new_tokens=230
        )
        print("lote", i, round(time.time() - t0, 1), "s para", round(sum(len(x) for x in ws) / sr, 1), "s de audio", flush=True)
        for (v, k), x in zip(b, ws):
            n = f"{v[0]}_{k}"
            x = np.asarray(x, "float32")
            sf.write(f"{S}/{n}.wav", x, sr)
            seg, info = w.transcribe(librosa.resample(x, orig_sr=sr, target_sr=16000), language="es", beam_size=3)
            h = " ".join(s.text for s in seg)
            f = difflib.SequenceMatcher(None, palabras(v[6]), palabras(h), autojunk=False).ratio()
            R[n] = {"fid": round(f, 3), "seg": round(len(x) / sr, 1), "tono": tono(x, sr), "pico": round(float(np.abs(x).max()), 2)}
        with open(S + "/r.json", "w") as f:
            json.dump(R, f, ensure_ascii=False)
    print("FIN", flush=True)
