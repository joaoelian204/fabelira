"""Lee el guion entero y decide con que emocion se dice cada frase, segun el momento de la historia.
Es un modelo de lenguaje pequeño y libre que corre en la maquina de Colab: el guion no sale de ahi."""

import re

TONOS = ("normal", "alegre", "triste", "enojado", "miedo")
# en un guion de risa o en un tutorial, una voz triste o furiosa queda fuera de lugar
VALEN = {"Redes": ("normal", "alegre"), "Enseñar": ("normal",)}
VENTANA = 20
PIDE = """Eres director de doblaje. Te doy un guion, con una frase numerada por línea. Puede estar en cualquier idioma, o en varios. Decide con qué emoción debe leer cada \
frase el actor de voz, según lo que siente quien habla y el momento de la historia:
normal = narrar o informar con calma, sin emoción fuerte
alegre = alegría, humor, entusiasmo, cariño
triste = pena, pérdida, nostalgia, despedida
enojado = rabia, reclamo, amenaza, gritos
miedo = terror, peligro, angustia, suspenso
La historia suele empezar en normal y la emoción crece poco a poco. Usa normal cuando una frase solo describe el lugar, la hora o lo \
que alguien hace.
Responde solo con una línea por frase, con el formato: número: emoción"""


def leer_respuesta(s, n):
    r = {int(a): b for a, b in re.findall(r"(\d+)\s*[:.)-]\s*(\w+)", s.lower())}
    return [r.get(i + 1) if r.get(i + 1) in TONOS else "normal" for i in range(n)]


def emociones(frases, estilo, preguntar):
    """`frases`: [(quien, texto, tono marcado o None)]. Lo que marco la persona se respeta siempre."""
    valen = VALEN.get(estilo, TONOS)
    if len(valen) == 1 or all(t for _, _, t in frases):
        return [t or "normal" for _, _, t in frases]
    sal = []
    for i in range(0, len(frases), VENTANA):
        b = frases[i : i + VENTANA]
        antes = " ".join(t for _, t, _ in frases[max(0, i - 6) : i])
        u = (f"Lo que pasó antes: {antes}\n\n" if antes else "") + "\n".join(
            f"{k + 1}. {q + ': ' if q else ''}{t}" for k, (q, t, _) in enumerate(b)
        )
        sal += leer_respuesta(preguntar(PIDE, u, 9 * len(b) + 20), len(b))
    return [t or (s if s in valen else "normal") for (_, _, t), s in zip(frases, sal)]


def cargar(ruta):
    """Se guarda en la memoria normal y solo pasa a la tarjeta grafica mientras lee, para dejarle el sitio a las voces."""
    import torch
    from transformers import AutoModelForCausalLM, AutoTokenizer

    T = AutoTokenizer.from_pretrained(ruta)
    G = AutoModelForCausalLM.from_pretrained(ruta, dtype=torch.float16).eval()

    def preguntar(sistema, usuario, largo):
        m = [{"role": "system", "content": sistema}, {"role": "user", "content": usuario}]
        x = T(T.apply_chat_template(m, tokenize=False, add_generation_prompt=True, enable_thinking=False), return_tensors="pt").to("cuda")
        with torch.no_grad():
            o = G.generate(**x, max_new_tokens=largo, do_sample=False, temperature=None, top_p=None, top_k=None)
        return T.decode(o[0][x.input_ids.shape[1] :], skip_special_tokens=True)

    def leer(frases, estilo):
        G.to("cuda")
        try:
            return emociones(frases, estilo, preguntar)
        finally:
            G.to("cpu")
            torch.cuda.empty_cache()

    return leer
