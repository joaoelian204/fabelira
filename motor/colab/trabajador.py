"""Se ejecuta en la maquina de Colab. Carga la voz una vez y se queda esperando trabajos (trabajo.json): genera un audio por parte
y los sube a Drive. Va contando como va en estado.json. De cada frase crea dos tomas, las vuelve a escuchar
y entrega solo la mejor: la que dice bien el texto, suena como la voz elegida y lleva un ritmo normal.
Cada frase lleva su voz y su emocion, y de lo que se escucho salen los tiempos de los subtitulos."""

import copy
import difflib
import json
import os
import subprocess
import sys
import threading
import time
import traceback

import director
from audio import acorta, afinar, mover, silencios, volumen
from identidad import SUYA, propia
from idiomas import IDIOMAS, PARECIDO, largo
from montaje import guardar_frases, leer_frases, montar, unir
from subida import subir
from subtitulos import srt, tiempos
from texto import limpio, palabras, trozos, visible

B = "/content/fabelira"
RITMO = {"alegre": 1.05, "triste": 0.86, "enojado": 1.05, "miedo": 0.93}  # frente al ritmo normal de la voz
FUERZA = {"alegre": 0.5, "triste": -2.0, "enojado": 1.5, "miedo": -1.5}  # decibelios
E = {"fase": "cargando", "hecho": 0, "total": 1, "parte": 0, "partes": 0, "archivos": []}


def estado(**k):
    E.update(k)
    E["t"] = time.time()
    with open(B + "/estado.tmp", "w") as f:
        json.dump(E, f, ensure_ascii=False)
    os.replace(B + "/estado.tmp", B + "/estado.json")


def main():
    def esperar(f):
        while not os.path.exists(B + "/" + f):
            if os.path.exists(B + "/preparado.mal"):
                sys.exit(1)
            time.sleep(0.2)

    t0 = time.time()
    import librosa
    import numpy as np
    import soundfile as sf
    import torch
    from faster_whisper import WhisperModel
    from qwen_tts import Qwen3TTSModel

    print("programas", round(time.time() - t0), "s", flush=True)
    if not torch.cuda.is_available():
        raise RuntimeError("SIN_GPU")  # con el procesador tardaria horas
    esperar("modelos.ok")
    estado(fase="cargando")
    t0 = time.time()
    M = Qwen3TTSModel.from_pretrained(B + "/modelos/base", device_map="cuda:0", dtype=torch.float16, attn_implementation="sdpa")
    entero = M.model.speech_tokenizer.decode

    def decodifica(L):  # de uno en uno: 16 juntos no caben en la memoria de la tarjeta
        sal = []
        torch.cuda.empty_cache()
        for x in L:
            w, sr = entero([x])
            sal += list(w)
        return sal, sr

    M.model.speech_tokenizer.decode = decodifica
    oido = WhisperModel(B + "/modelos/oido", device="cuda", compute_type="float16")
    LOTE = 8
    TOMAS = 2
    refs = {}
    huellas = {}

    def crear(textos, idiomas, R, sem, temp=0.9):
        torch.manual_seed(sem)
        tope = int(max(map(largo, textos, idiomas)) * 1.5) + 60
        fuera = None
        for n in (len(textos), 5, 1):  # si no cabe en la memoria de la tarjeta, de menos en menos
            try:
                sal = []
                for i in range(0, len(textos), n):
                    b = textos[i : i + n]
                    w, sr = M.generate_voice_clone(
                        text=b,
                        language=[IDIOMAS[x] for x in idiomas[i : i + n]],
                        voice_clone_prompt=R[i : i + n],
                        max_new_tokens=tope,
                        temperature=temp,
                        subtalker_temperature=temp,
                    )
                    sal += [np.asarray(x, "float32") for x in w]
                torch.cuda.empty_cache()
                return sal, sr  # deja sitio al que escucha
            except torch.OutOfMemoryError as e:
                fuera = e
                torch.cuda.empty_cache()
        raise fuera

    def oir(w, sr, idioma):
        seg, _ = oido.transcribe(
            librosa.resample(w, orig_sr=sr, target_sr=16000),
            language=idioma,
            beam_size=2,
            word_timestamps=True,
            condition_on_previous_text=False,
        )
        return afinar(w, sr, [(p.word, p.start, p.end) for s in seg for p in (s.words or [])])

    def acento(w, sr, idioma):  # cuanto suena a ese idioma (1 = seguro). Las voces se grabaron en español y a veces se les nota
        if idioma == "es" or len(w) < sr:
            return 1.0
        return dict(oido.detect_language(librosa.resample(w, orig_sr=sr, target_sr=16000))[2]).get(idioma, 0.0)

    def recorta(w, ps, sr):  # quita silencios y ruidos antes y despues de la voz. Devuelve tambien donde empezo a contar
        if not ps:
            return w, 0
        a = max(0, int((ps[0][1] - 0.06) * sr))
        b = min(len(w), int((ps[-1][2] + 0.25) * sr))
        w = w[a:b].copy()
        n = min(int(0.012 * sr), len(w) // 4)
        w[:n] *= np.linspace(0, 1, n)
        m = min(int(0.08 * sr), len(w) // 4)
        w[-m:] *= np.linspace(1, 0, m)
        return w, a

    def huella(x, sr):
        return propia(
            M.create_voice_clone_prompt(ref_audio=(x, sr), x_vector_only_mode=True)[0].ref_spk_embedding.float().flatten().cpu().numpy()
        )

    def parecido(w, sr, k):  # cuanto suena a la voz elegida (1 = identica)
        if len(w) < sr // 2:
            return 0.0
        return float(huella(w, sr) @ huellas[k])

    def ffmpeg(*a, entra=None):
        return subprocess.run(["ffmpeg", "-y", "-v", "error", *a], input=entra, check=True, capture_output=True).stdout

    def acelera(f, x, sr):  # si la voz es lenta, un poco mas de ritmo. Los tiempos se estiran igual que el audio
        if x < 1.01:
            return
        crudo = ["-f", "f32le", "-ar", str(sr), "-ac", "1"]
        w = np.frombuffer(ffmpeg(*crudo, "-i", "-", "-af", f"atempo={x:.3f}", *crudo, "-", entra=f["w"].tobytes()), "float32").copy()
        r = len(w) / len(f["w"])
        f["w"] = w
        f["pal"] = [[p, a * r, b * r] for p, a, b in f["pal"]]

    def guardar(J, w, P, sr, nombre):
        """Sube el audio y sus subtitulos. Los tiempos se ajustan a lo que dura de verdad el archivo final."""
        tmp = B + "/tmp.wav"
        sal = B + "/sal.wav"
        sf.write(tmp, w, sr)
        ffmpeg("-i", tmp, "-af", "loudnorm=I=-15:TP=-1.5:LRA=11", "-ar", "48000", "-ac", "1", "-c:a", "pcm_s16le", sal)
        d = subir(sal, J["subir"][nombre + ".wav"])
        dura = sf.info(sal).duration
        L = [{"nombre": nombre + ".wav", "seg": round(dura, 1), "id": d["id"], "md5": d["md5Checksum"]}]
        if J.get("subtitulos"):
            r = dura / (len(w) / sr)
            with open(B + "/sal.srt", "w", encoding="utf-8", newline="") as h:
                h.write(srt([[p, a * r, b * r, q] for p, a, b, q in P], dura, J["subtitulos"] == "cortos"))
            d = subir(B + "/sal.srt", J["subir"][nombre + ".srt"])
            L.append({"nombre": nombre + ".srt", "id": d["id"], "md5": d["md5Checksum"]})
        return L

    def timbre(J, voz):
        """Solo quien habla, sin copiar como lo dice. Se parece algo menos, pero no arrastra el español:
        imitando la grabacion entera, algunas voces balbucean en chino."""
        referencia(J, voz, None)
        k = J["voces"][voz]["ref"] + " timbre"
        if k not in refs:
            refs[k] = M.create_voice_clone_prompt(ref_audio=B + "/" + J["voces"][voz]["ref"], x_vector_only_mode=True)[0]
        return refs[k]

    def referencia(J, voz, tono):
        """La grabacion que imita: la de la emocion pedida o, si esa voz no la tiene, la de siempre.
        De la emocion toma como se dice; quien lo dice sale siempre de la grabacion normal, para que no parezca otra persona."""
        v = J["voces"][voz]
        g = v.get("tonos", {}).get(tono) or v
        for x in (v, g):
            if x["ref"] not in refs:
                p = copy.copy(M.create_voice_clone_prompt(ref_audio=B + "/" + x["ref"], ref_text=x["texto"])[0])
                if x is not v:
                    p.ref_spk_embedding = refs[v["ref"]].ref_spk_embedding
                refs[x["ref"]] = p
        if voz not in huellas:
            huellas[voz] = huella(*sf.read(B + "/" + v["ref"], dtype="float32"))
        return refs[g["ref"]]

    def clave(f):  # cada idioma tiene su ritmo
        return f["voz"] if f["idioma"] == "es" else f"{f['voz']} {f['idioma']}"

    def tomar(J, F, sem, tomas, vels, avisar=lambda n: None):
        """Graba las frases `F`: varias tomas de cada una y se queda la mejor. Deja en cada frase su audio y sus tiempos."""
        for a in range(0, len(F), LOTE):
            lote = F[a : a + LOTE]
            falta = lote
            T = {}
            for vez in range(3):
                pide = [f for f in falta for _ in range(tomas)]
                R = [timbre(J, f["voz"]) if vez and f["idioma"] != "es" else referencia(J, f["voz"], f["tono"]) for f in pide]
                ws, sr = crear([f["texto"] for f in pide], [f["idioma"] for f in pide], R, sem + 101 * vez + a, 0.9 if vez < 2 else 0.7)
                for f, w in zip(pide, ws):
                    mide = largo(f["texto"], f["idioma"])
                    pausa = J["voces"][f["voz"]].get("pausa", 0.5)
                    ps = oir(w, sr, f["idioma"]) if len(w) > sr // 5 and np.isfinite(w).all() else []
                    fid = difflib.SequenceMatcher(
                        None, palabras(f["texto"], f["idioma"]), palabras(" ".join(p for p, _, _ in ps), f["idioma"]), autojunk=False
                    ).ratio()
                    w, ini = recorta(w, ps, sr)
                    lentas = sum((b - c) / sr - pausa for c, b in silencios(w, sr, pausa + 0.15))
                    w, cortes = acorta(w, sr, pausa)
                    vel = mide / (len(w) / sr) / RITMO.get(f["tono"], 1)
                    if vel < 6 and mide > 25:
                        fid -= 0.15  # demasiado largo para el texto: se quedo colgada

                    def pasa(s, ini=ini, cortes=cortes, n=len(w)):  # del audio entero al recortado
                        return min(max(mover(s * sr - ini, cortes), 0), n) / sr

                    T.setdefault(id(f), []).append(
                        {
                            "f": fid,
                            "vel": vel,
                            "voz": parecido(w, sr, f["voz"]),
                            "acento": acento(w, sr, f["idioma"]),
                            "lentas": lentas,
                            "roto": float((np.abs(w) > 0.995).mean() > 0.0005),
                            "w": w,
                            "oidas": [(p, pasa(x), pasa(y)) for p, x, y in ps],
                        }
                    )

                def sirve(t, f):  # dice el texto y suena al personaje; en una frase muy corta no se puede saber quien es
                    corta = len(palabras(f["texto"], f["idioma"])) < 6
                    bien = t["f"] >= PARECIDO.get(f["idioma"], 1.0 if corta else 0.95)
                    return bien and (vez > 0 or t["acento"] >= 0.6 and (t["voz"] >= SUYA or len(t["w"]) < 1.5 * sr))

                falta = [f for f in falta if not any(sirve(t, f) for t in T[id(f)])]
                print(f"lote {a} vez {vez}: {len(pide)} tomas, repetir {len(falta)}, {time.time() - t0:.0f} s", flush=True)
                if not falta:
                    break
            for f in lote:  # primero que diga bien el texto; despues, voz, ritmo y pausas
                v = vels.setdefault(clave(f), {"L": [], "x": None})
                normal = float(np.median(v["L"] + [t["vel"] for g in lote if clave(g) == clave(f) for t in T[id(g)]]))

                def nota(t, normal=normal):
                    return (
                        4 * min(t["f"], 1)
                        + 2 * t["voz"]
                        + t["acento"]
                        - 0.8 * abs(float(np.log(t["vel"] / normal)))
                        - 0.15 * min(t["lentas"], 2)
                        - t["roto"]
                    )

                g = max(T[id(f)], key=nota)
                f.update(w=g["w"], fid=round(g["f"], 3), pal=tiempos(f["dice"], g["oidas"], len(g["w"]) / sr, f["idioma"]), vel=g["vel"])
                print(
                    f"elegida {f['parte']} {f['voz']} {f['tono']} {f['idioma']}",
                    " | ".join(
                        f"{'*' if t is g else ' '}texto {t['f']:.2f} voz {t['voz']:.2f} acento {t['acento']:.2f} ritmo {t['vel']:.1f} nota {nota(t):.2f}"
                        for t in T[id(f)]
                    ),
                    flush=True,
                )
            for f in lote:
                vels[clave(f)]["L"].append(f["vel"])
            for f in lote:
                v = vels[clave(f)]
                if v["x"] is None:  # igual en todo el guion para cada voz y cada idioma
                    v["x"] = min(1.12, max(1.0, J["voces"][f["voz"]].get("ritmo", 14) / float(np.median(v["L"]))))
                acelera(f, v["x"], sr)
                # todas las voces igual de fuertes; quien grita, algo mas, y quien susurra, algo menos
                sube = min(max(-20 + FUERZA.get(f["tono"], 0) - volumen(f["w"]), -9), 9)
                f["w"] = np.clip(f["w"] * 10 ** (sube / 20), -1, 1).astype("float32")
            avisar(sum(len(f["texto"]) for f in lote))
        return sr

    ULT = {}  # el ultimo trabajo, por si se quiere repetir una frase

    def recordar(J, F, vels, sr):
        ULT.clear()
        ULT.update(
            sr=sr,
            frases=F,
            vels={k: v["x"] for k, v in vels.items()},
            encargo={k: J.get(k) for k in ("voces", "partes", "completo", "subtitulos", "estilo")},
        )
        guardar_frases(B + "/ultimo.zip", ULT)

    def trabajo(J):
        P = J["partes"]
        F = []
        for i, p in enumerate(P):
            for x in p["frases"]:
                k = x.get("idioma", "es")
                for t in trozos(visible(x["texto"]), k):
                    F.append(
                        {
                            "parte": i,
                            "dice": t,
                            "texto": limpio(t, k),
                            "quien": x["quien"],
                            "voz": x["voz"],
                            "tono": x.get("tono"),
                            "idioma": k,
                        }
                    )
        F = [f for f in F if palabras(f["texto"], f["idioma"])]
        if not F:
            raise ValueError("SIN_TEXTO")
        estado(num=J["num"], fase="generando", hecho=0, total=sum(len(f["texto"]) for f in F), parte=1, partes=len(P), archivos=[])
        if J.get("emocion"):
            varios = len({f["quien"] for f in F}) > 1
            dirige = dirigir()
            for f, t in zip(F, dirige([(f["quien"] if varios else "", f["dice"], f["tono"]) for f in F], J.get("estilo"))):
                f["tono"] = t
        arch = []
        hechas = {}
        vels = {}
        sr = 24000

        def avisar(n):
            estado(hecho=E["hecho"] + n)
            for i in range(len(P)):  # partes que ya estan completas
                suyas = [f for f in F if f["parte"] == i]
                if i in hechas or not suyas:
                    continue
                if not all("w" in f for f in suyas):
                    break
                hechas[i] = montar(suyas, sr)
                L = guardar(J, *hechas[i], sr, P[i]["archivo"])
                L[0]["fid"] = min(f["fid"] for f in suyas)
                arch.extend(L)
                estado(archivos=arch, parte=min(i + 2, len(P)))

        tomar(J, F, 11, TOMAS, vels, avisar)
        if J.get("completo") and len(hechas) > 1:
            arch.extend(guardar(J, *unir([hechas[i] for i in sorted(hechas)], sr), sr, J["completo"]))
        recordar(J, F, vels, sr)
        estado(fase="hecho", archivos=arch)

    def repetir(J):
        """Vuelve a grabar una sola frase y rehace solo los archivos donde sale."""
        if J.get("traido"):  # la maquina es nueva: el trabajo anterior viene de la computadora
            ULT.clear()
            ULT.update(leer_frases(B + "/ultimo.zip"))
        U = dict(ULT)
        r = J["repetir"]
        F = U["frases"]
        f = F[r["n"]]
        J = {**U["encargo"], **J}
        dice = visible(r.get("texto") or f["dice"])
        for g in F:
            g.setdefault("idioma", "es")  # lo grabado con una version anterior
        k = r.get("idioma") or f["idioma"]
        nueva = {
            **f,
            "dice": dice,
            "texto": limpio(dice, k),
            "tono": r.get("tono") or f["tono"],
            "idioma": k,
            "veces": f.get("veces", 0) + 1,
        }
        if not palabras(nueva["texto"], k):
            raise ValueError("SIN_TEXTO")
        n = len(nueva["texto"])
        estado(num=J["num"], fase="generando", hecho=0, total=n, parte=1, partes=1, archivos=[])
        vels = {k: {"L": [g["vel"] for g in F if clave(g) == k], "x": x} for k, x in U["vels"].items()}
        sr = tomar(J, [nueva], 5000 + 17 * nueva["veces"], 4, vels)
        estado(hecho=n)
        F = [*F[: r["n"]], nueva, *F[r["n"] + 1 :]]
        i = f["parte"]
        arch = guardar(J, *montar([g for g in F if g["parte"] == i], sr), sr, J["partes"][i]["archivo"])
        arch[0]["fid"] = min(g["fid"] for g in F if g["parte"] == i)
        partes = sorted({g["parte"] for g in F})
        if J.get("completo") and len(partes) > 1:
            arch += guardar(J, *unir([montar([g for g in F if g["parte"] == k], sr) for k in partes], sr), sr, J["completo"])
        recordar(J, F, vels, sr)
        estado(fase="hecho", archivos=arch)

    # el que lee el guion se va cargando aparte: no retrasa a las voces
    D = {}

    def cargar_director():
        try:
            esperar("director.ok")
            D["leer"] = director.cargar(B + "/modelos/director")
        except BaseException:
            traceback.print_exc()

    hilo = threading.Thread(target=cargar_director, daemon=True)

    def dirigir():
        hilo.join(180)
        if "leer" in D:
            return D["leer"]
        print("sin director: solo las emociones marcadas", flush=True)
        return lambda F, _: [t or "normal" for _, _, t in F]

    # calentar: la primera vez siempre es lenta, mejor que pase aqui y no con el guion
    r = M.create_voice_clone_prompt(
        ref_audio=(np.random.default_rng(1).normal(0, 0.01, 48000).astype("float32"), 24000), x_vector_only_mode=True
    )
    w, sr = crear(["Hola, ¿qué tal?"], ["es"], r, 1)
    oir(w[0], sr, "es")
    print("cargado", round(time.time() - t0), "s", flush=True)
    estado(fase="libre", num=0)
    hilo.start()
    ultimo = 0
    while True:
        esperar("trabajo.json")
        t0 = time.time()
        try:
            with open(B + "/trabajo.json") as f:
                J = json.load(f)
        except ValueError:  # todavía está llegando
            time.sleep(0.2)
            continue
        os.remove(B + "/trabajo.json")
        if J["num"] <= ultimo:  # el mismo encargo, enviado dos veces por un corte de internet
            continue
        ultimo = J["num"]
        try:
            (repetir if "repetir" in J else trabajo)(J)
        except Exception as e:
            traceback.print_exc()
            sys.stderr.flush()
            estado(fase="error", num=J["num"], error=f"{type(e).__name__}: {e}"[:300])


if __name__ == "__main__":
    try:
        main()
    except BaseException as e:
        traceback.print_exc()
        estado(fase="error", num=0, error=f"{type(e).__name__}: {e}"[:300])
        sys.exit(1)
