//! Del guion a lo que hay que mandarle a la máquina. Es lo mismo que hace el escritorio en `src/trabajo/mod.rs`.

use crate::{guion, idioma, reparto};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct FichaVoz {
    pub id: String,
    pub estilo: String,
    pub mujer: bool,
    /// Cómo es: «mayor fuerte». Ayuda a darle un personaje que se le parezca.
    #[serde(default)]
    pub rasgos: String,
    /// Lo que dice la grabación que imita, y la de cada emoción.
    #[serde(default)]
    pub texto: String,
    #[serde(default)]
    pub tonos: HashMap<String, String>,
}

static VOCES: LazyLock<Vec<FichaVoz>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../recursos/voces.json")).expect("voces.json"));

impl FichaVoz {
    /// Letras por segundo y pausa más larga (en segundos) que le van bien a cada estilo.
    fn ritmo(&self) -> (f64, f64) {
        match self.estilo.as_str() {
            "Terror" => (13.0, 0.7),
            "Drama" | "Tráiler" => (13.5, 0.6),
            "Redes" => (16.0, 0.42),
            _ => (15.0, 0.42),
        }
    }

    fn ficha(&self, con_emocion: bool, refs: &mut Vec<Value>) -> Value {
        let mut trae = |n: String| {
            refs.push(n.clone().into());
            format!("voz-{n}")
        };
        let (ritmo, pausa) = self.ritmo();
        let siempre = trae(format!("{}.wav", self.id));
        let mut tonos: Vec<_> = self.tonos.iter().filter(|_| con_emocion).collect();
        tonos.sort();
        let tonos: Map<String, Value> =
            tonos.into_iter().map(|(t, dice)| (t.clone(), json!({ "ref": trae(format!("{}-{t}.ogg", self.id)), "texto": dice }))).collect();
        let mut tonos = tonos;
        // no hay una grabación tímida: se imita la nerviosa, que es la más suave
        if let Some(t) = tonos.get("miedo").cloned() {
            tonos.insert("timido".into(), t);
        }
        json!({ "ref": siempre, "texto": self.texto, "ritmo": ritmo, "pausa": pausa, "tonos": tonos })
    }
}

/// Un archivo que eligió la persona. En los MD quita los títulos, las rayas y las marcas, que no se deben leer en voz alta.
pub fn abrir(b: &[u8], md: bool) -> Value {
    let Some(t) = guion::decodificar(b) else { return json!({ "fallo": "NO_ES_TEXTO" }) };
    let t = t.replace("\r\n", "\n").replace('\r', "\n");
    if !md {
        return json!({ "texto": t.trim(), "quitado": "" });
    }
    let mut quitado = String::new();
    let mut sal = vec![];
    for l in t.lines() {
        let r = l.trim();
        let titulo = r.trim_start_matches('#');
        if titulo.len() < r.len() && r.len() - titulo.len() <= 6 && (titulo.is_empty() || titulo.starts_with(' ')) {
            if quitado.is_empty() {
                quitado = titulo.trim().into();
            }
            continue;
        }
        if r.len() > 2 && ["-", "*", "_"].iter().any(|c| r.replace(c, "").is_empty()) {
            continue;
        }
        let r = ["- ", "* ", "+ ", "• ", "> "].iter().find_map(|c| r.strip_prefix(c)).unwrap_or(r);
        sal.push(r.replace("**", "").replace("__", ""));
    }
    json!({ "texto": sal.join("\n").trim(), "quitado": quitado })
}

/// Se pega al principio de lo que se dice con timidez. No se ve, y se quita antes de mandar nada.
const TIMIDO: char = '\u{2063}';

/// Lo que hace el personaje, escrito como en un guion: «(se sonroja)», «(suspirando)». Basta con cómo empieza la palabra, salvo las que acaban en `$`.
const GESTOS: [(&str, &str); 5] = [
    ("timido", "sonroj ruboriz averg vergüenza verguenza timid tímid apenad coquet"),
    ("alegre", "rie$ rien$ ríe risa riendo riéndo sonri sonrí carcaj bromea celebra"),
    ("triste", "llora solloz suspir lament quebrad"),
    ("enojado", "grita gritando furi gruñ"),
    ("miedo", "tiembl tembl susurr asust nervios tartamud"),
];

/// Cambia los gestos por una emoción de las que el guion ya entiende. Solo las acotaciones cortas: una frase entera entre
/// paréntesis es parte de la historia.
fn con_gestos(texto: &str) -> String {
    let (mut sal, mut r) = (String::with_capacity(texto.len()), texto);
    while let Some(i) = r.find('(') {
        let Some(f) = r[i..].find(')') else { break };
        let dentro = r[i + 1..i + f].to_lowercase();
        let ps: Vec<&str> = dentro.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).collect();
        let gesto =
            GESTOS.iter().find(|(_, l)| ps.iter().any(|p| l.split(' ').any(|g| g.strip_suffix('$').map_or(p.starts_with(g), |g| *p == g))));
        match gesto.filter(|_| ps.len() <= 5 && !dentro.contains('\n')) {
            Some((tono, _)) => {
                sal.push_str(&r[..i]);
                let timido = *tono == "timido";
                sal.push('(');
                for p in ps.iter().filter(|p| ["mujer", "hombre", "niña", "niño", "chica", "chico"].contains(p)) {
                    sal.push_str(p);
                    sal.push(' ');
                }
                sal.push_str(if timido { "miedo)" } else { tono });
                if !timido {
                    sal.push(')');
                }
                r = &r[i + f + 1..];
                if timido {
                    // «Carla (se sonroja): Hola» o «(se sonroja) Hola»
                    if let Some(x) = r.trim_start_matches([' ', '*']).strip_prefix(':') {
                        sal.push(':');
                        r = x;
                    }
                    sal.push(TIMIDO);
                }
            }
            None => {
                sal.push_str(&r[..=i + f]);
                r = &r[i + f + 1..];
            }
        }
    }
    sal + r
}

fn entender(texto: &str) -> reparto::Guion {
    let mut g = reparto::leer(&con_gestos(texto));
    for f in g.partes.iter_mut().flatten().filter(|f| f.texto.contains(TIMIDO)) {
        f.texto = f.texto.replace(TIMIDO, "").trim().into();
        f.tono = Some("timido");
    }
    g.partes = std::mem::take(&mut g.partes).into_iter().flat_map(cortar).collect();
    g
}

/// Lo que se le manda a la máquina de una vez, en letras (unos 14 minutos de audio) y en archivos.
/// Un guion más largo se hace en varias tandas seguidas: si algo falla, lo anterior ya está guardado en Drive.
const LETRAS: usize = 12_000;
const ARCHIVOS: usize = 30;
/// Cuántas tandas se hacen seguidas. Son unas dos horas de máquina; el resto espera a que la persona siga.
pub const TANDAS: usize = 8;

fn largo(p: &[reparto::Frag]) -> usize {
    p.iter().map(|f| idioma::largo(&f.texto)).sum()
}

/// Un capítulo sin líneas en blanco sería un solo audio de horas: se corta al acabar una frase.
fn cortar(p: Vec<reparto::Frag>) -> Vec<Vec<reparto::Frag>> {
    if largo(&p) <= LETRAS {
        return vec![p];
    }
    let (mut sal, mut va, mut n) = (vec![], Vec::<reparto::Frag>::new(), 0);
    for f in p {
        let mut nueva = true;
        for t in f.texto.split_inclusive([' ', '。', '！', '？']).fold(vec![String::new()], |mut v, x| {
            let u = v.last_mut().expect("nunca vacía");
            // al acabar una frase o, si no hay puntos, antes de pasarse
            if u.trim_end().ends_with(['.', '!', '?', '…', '。', '！', '？']) && u.len() > 200 || u.len() + x.len() > LETRAS {
                v.push(x.into());
            } else {
                u.push_str(x);
            }
            v
        }) {
            let k = idioma::largo(&t);
            if n + k > LETRAS && !va.is_empty() {
                sal.push(std::mem::take(&mut va));
                (n, nueva) = (0, true);
            }
            n += k;
            match va.last_mut().filter(|_| !nueva) {
                Some(u) => u.texto.push_str(&t),
                None => va.push(reparto::Frag { texto: t, ..f.clone() }),
            }
            nueva = false;
        }
    }
    sal.push(va);
    sal
}

/// Dónde empieza y acaba cada tanda, y cuántas letras tiene. `letras`: las de cada parte.
pub fn tandas(letras: &[usize]) -> Vec<(std::ops::Range<usize>, usize)> {
    let mut v: Vec<(std::ops::Range<usize>, usize)> = vec![];
    for (i, &n) in letras.iter().enumerate() {
        match v.last_mut().filter(|(r, l)| l + n <= LETRAS && r.len() < ARCHIVOS) {
            Some((r, l)) => (r.end, *l) = (i + 1, *l + n),
            None => v.push((i..i + 1, n)),
        }
    }
    v
}

fn elegidas(j: &Value) -> HashMap<String, String> {
    j["voces"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.into()))).collect()
}

/// Los idiomas de un guion, del que mas se habla al que menos.
fn todos<'a>(textos: impl Iterator<Item = &'a str>, base: &'static str) -> Vec<&'static str> {
    let mut v: Vec<(&'static str, usize)> = vec![];
    for (id, x) in textos.flat_map(|t| idioma::separar(t, base)) {
        match v.iter_mut().find(|(c, _)| *c == id) {
            Some(u) => u.1 += idioma::largo(&x),
            None => v.push((id, idioma::largo(&x))),
        }
    }
    v.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    v.into_iter().map(|(c, _)| c).collect()
}

/// Lo que las voces no saben leer: dónde empieza y acaba, contado como lo cuenta Android, y en qué idioma está.
pub fn raros(texto: &str) -> Vec<Value> {
    let en = |i: usize| texto[..i].encode_utf16().count();
    idioma::extranos(texto).into_iter().map(|(r, c)| json!([en(r.start), en(r.end), idioma::nombre(c)])).collect()
}

/// Quién habla, qué dice y con qué voz. `j`: `texto`, `voces` (las que ya tiene cada uno) y `antes`, el guion que había.
pub fn leer(j: &Value) -> Value {
    let texto = j["texto"].as_str().unwrap_or("");
    let g = entender(texto);
    // las voces que venían son de la historia de antes: si esta es otra, empieza con las suyas
    let puestas = if reparto::misma_historia(j["antes"].as_str().unwrap_or(""), texto) { elegidas(j) } else { HashMap::new() };
    let r = reparto::repartir(&g, reparto::estilo(texto), &VOCES, &puestas, &HashMap::new(), reparto::semilla(texto));
    let cual = |c: &str| g.personajes.iter().position(|p| p.clave == c);
    json!({
        "personajes": g.personajes.iter().map(|p| json!({ "clave": p.clave, "nombre": p.nombre, "voz": r[&p.clave] })).collect::<Vec<_>>(),
        "partes": g.partes.iter().map(|p| {
            p.iter().map(|f| json!({ "quien": cual(&f.quien), "tono": f.tono, "texto": f.texto })).collect::<Vec<_>>()
        }).collect::<Vec<_>>(),
        "suelta": j["idioma"].as_str().is_some_and(|x| !x.is_empty() && idioma::olvidado(x, j["visto"].as_str().unwrap_or(""), texto)),
        "principal": if g.partes.is_empty() { None } else { Some(idioma::principal(texto)) },
        "idiomas": todos(g.partes.iter().flatten().map(|f| f.texto.as_str()), idioma::principal(texto)),
        "raros": raros(texto),
        "tandas": tandas(&g.partes.iter().map(|p| largo(p)).collect::<Vec<_>>()).iter().map(|(r, l)| json!([r.len(), l])).collect::<Vec<_>>(),
        "nombre": guion::titulo(g.partes.first().and_then(|p| p.first()).map_or("", |f| &f.texto)),
    })
}

/// `j`: `texto`, `nombre`, `voces`, `emocion`, `junto` y `subtitulos` ("", "normales" o "cortos"). Null si no hay nada que leer.
pub fn armar(j: &Value) -> Value {
    let texto = j["texto"].as_str().unwrap_or("");
    let g = entender(texto);
    if g.partes.is_empty() {
        return Value::Null;
    }
    let estilo = reparto::estilo(texto);
    let r = reparto::repartir(&g, estilo, &VOCES, &elegidas(j), &HashMap::new(), reparto::semilla(texto));
    let emocion = j["emocion"] == true;
    // si se marcó alguna emoción a mano, también hacen falta sus grabaciones
    let con_tonos = emocion || g.partes.iter().flatten().any(|f| f.tono.is_some());
    let (mut voces, mut refs) = (Map::new(), vec![]);
    for p in &g.personajes {
        if let Some(v) = VOCES.iter().find(|v| v.id == r[&p.clave]).filter(|v| !voces.contains_key(&v.id)) {
            voces.insert(v.id.clone(), v.ficha(con_tonos, &mut refs));
        }
    }
    let nombre = |c: &str| g.personajes.iter().find(|p| p.clave == c).map_or("", |p| p.nombre.as_str());
    let (fijo, base) = (idioma::elegido(j["idioma"].as_str().unwrap_or("")), idioma::principal(texto));
    let ancho = g.partes.len().to_string().len().max(2);
    let partes: Vec<Value> = g
        .partes
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let frases: Vec<Value> = p
                .iter()
                .flat_map(|f| idioma::frases(&f.texto, fijo, base).into_iter().map(move |x| (f, x)))
                .map(|(f, (id, t))| json!({ "texto": t, "quien": nombre(&f.quien), "voz": r[&f.quien], "tono": f.tono, "idioma": id }))
                .collect();
            json!({ "archivo": format!("{:0ancho$} - {}", i + 1, guion::titulo(p.first().map_or("", |f| &f.texto))), "frases": frases })
        })
        .collect();
    let mut s = json!({
        "nombre": guion::nombre_limpio(j["nombre"].as_str().unwrap_or("")),
        "texto": texto, "estilo": estilo, "emocion": emocion, "voces": voces, "refs": refs, "partes": partes, "letras": g.letras(),
    });
    if let Some(t) = j["subtitulos"].as_str().filter(|t| !t.is_empty()) {
        s["subtitulos"] = t.into();
    }
    if j["junto"] == true && g.partes.len() > 1 {
        s["completo"] = format!("{:0ancho$} - Audio completo", 0).into();
    }
    s
}
