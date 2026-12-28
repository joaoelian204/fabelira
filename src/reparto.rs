//! Quien habla en el guion, si es hombre o mujer, de que trata la historia y que voz le va a cada uno.
//!
//! Se escribe como un guion normal: `María: hola`, `Pedro (hombre, enojado): vete`, `Parte de María:` o `[María]`.
//! Tambien se puede marcar solo el tono: `(triste) Ya no va a volver.`
use crate::estado::FichaVoz;
use std::collections::{HashMap, HashSet};

pub const NARRADOR: &str = "narrador";

/// Un trozo del guion dicho por una sola persona con un solo tono. Sin tono, lo decide el motor al leer la historia.
#[derive(Debug, Clone, PartialEq)]
pub struct Frag {
    pub quien: String,
    pub tono: Option<&'static str>,
    pub texto: String,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Personaje {
    pub clave: String,
    pub nombre: String,
    /// Lo que se sabe por el nombre o porque el guion lo dice. None: no se puede saber.
    pub mujer: Option<bool>,
    pub letras: usize,
}
#[derive(Debug, Default)]
pub struct Guion {
    /// Cada parte es un audio.
    pub partes: Vec<Vec<Frag>>,
    /// Por orden de aparicion; el narrador, si habla, va primero.
    pub personajes: Vec<Personaje>,
}
impl Guion {
    pub fn letras(&self) -> f64 {
        self.partes.iter().flatten().map(|f| crate::idioma::largo(&f.texto)).sum::<usize>() as f64
    }
}

/// Sin tildes ni mayusculas, para comparar.
pub fn llano(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            c => c,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn en(lista: &str, p: &str) -> bool {
    lista.split_whitespace().any(|x| x == p)
}

const ELLAS: &str = "abigail ainhoa anahi araceli ariel arlet ashley astrid azul beatriz belen brigitte carmen caridad chloe
    concepcion consuelo damaris denisse deysi dolores doris edith elizabeth emily ester esther estefany evelyn flor gladys
    guadalupe heidi helen ingrid ines irene iris isabel itzel ivonne jacqueline janeth jazmin jennifer jenny jocelyn judith
    karen katherine kelly kimberly leonor lesly liz lizbeth lourdes luz mabel maite maribel marisol maricruz marlene
    mercedes merche michelle milagros miriam monserrat montserrat nancy nataly nayeli nelly nicole nieves noemi noe paz pilar
    raquel rocio rosario ruth salome scarlett sharon shirley sol soledad sofi socorro susy trinidad vivian wendy ximena
    yamileth yasmin zoe madre mujer mami mother abuelita voz-femenina actriz emperatriz";
const ELLOS: &str = "luca joshua borja garcia noah sasha nikita elias isaias jeremias josias matias tobias zacarias lucas
    nicolas tomas jonas andres papa padre hombre abuelo juez rey principe duque conde dios diablo demonio policia guardia
    fiscal alcalde sacerdote cura chofer mago bandido capitan general coronel sargento mendoza batista bautista
    adan adrian agustin alan alejandro alex alexis alfonso alvaro angel anibal anthony antonio ariel armando arturo axel
    bastian benjamin bruno bryan carlos cesar christian cristian cristobal damian daniel dario david dennis diego edgar
    eduardo edwin efrain emanuel emiliano emilio enrique erick ernesto esteban ezequiel fabian felipe felix fernando
    francisco gabriel gael gerardo german gilberto gonzalo guillermo gustavo hector henry hernan hugo ian ignacio isaac
    ismael israel ivan jaime javier jesus joaquin joel jhon john jonathan jorge jose josue juan julian julio kevin leo
    leonardo leonel luis manuel marco marcos mariano mario martin mateo mauricio max maximiliano miguel moises nelson
    octavio omar orlando oscar pablo patricio pedro rafael ramiro ramon raul ricardo roberto rodrigo rolando ruben
    samuel santiago saul sebastian sergio simon thiago ulises valentin vicente victor walter william xavier yahir";
const NADIE: &str = "nota notas ejemplo ejemplos titulo subtitulo paso pasos ingredientes atencion moraleja resultado
    recuerda pregunta respuesta escena capitulo parte acto consejo truco tip importante conclusion resumen dato datos lugar
    fecha hora precio ojo advertencia spoiler fin introduccion final materiales instrucciones objetivo problema solucion
    primero segundo tercero ademas entonces pero luego despues ahora hoy ayer siguiente link enlace http https tema video
    musica sonido efecto toma plano actualizacion pd posdata";

fn tono(p: &str) -> Option<&'static str> {
    let r = [
        ("alegre", "alegre feliz contento contenta emocionado emocionada riendo riendose risa alegria divertido divertida chistoso chistosa entusiasmado entusiasmada happy excited heureux heureuse joyeux joyeuse felice glucklich frohlich ilusionado ilusionada sonriendo"),
        ("triste", "triste tristeza llorando llora melancolico melancolica nostalgico nostalgica dolido dolida deprimido deprimida destrozado destrozada sollozando sad crying traurig afligido afligida"),
        ("enojado", "enojado enojada enojo furioso furiosa furia molesto molesta enfadado enfadada ira rabia gritando grita bravo brava angry furious colere arrabbiato arrabbiata wutend"),
        ("miedo", "miedo asustado asustada aterrado aterrada aterrorizado aterrorizada terror panico temblando nervioso nerviosa susurrando susurro angustiado angustiada tenso tensa suspenso scared afraid nervous peur paura medo angst"),
        ("normal", "normal neutro neutra tranquilo tranquila calmado calmada calma serio seria sereno serena calm neutral"),
    ];
    r.iter().find(|(_, l)| en(l, p)).map(|(t, _)| *t)
}
fn genero_escrito(p: &str) -> Option<bool> {
    if en("mujer femenina femenino chica nina senora ella muchacha anciana", p) {
        Some(true)
    } else if en("hombre masculina masculino chico nino nińo senor el varon muchacho anciano", p) {
        Some(false)
    } else {
        None
    }
}

/// Lo que se puede saber de un nombre o de un papel («mamá», «el doctor»).
pub fn genero(nombre: &str) -> Option<bool> {
    let l = llano(nombre).replace('ñ', "n");
    let ps: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|x| !x.is_empty()).collect();
    if let Some(p) = ps.first() {
        match *p {
            "la" | "una" | "dona" | "sra" | "srta" | "senora" | "senorita" | "narradora" => return Some(true),
            "el" | "un" | "don" | "sr" | "senor" | "narrador" => return Some(false),
            _ => {}
        }
    }
    ps.iter().find_map(|p| {
        if en(ELLOS, p) {
            Some(false)
        } else if en(ELLAS, p) || p.ends_with('a') {
            Some(true)
        } else if p.ends_with('o') {
            Some(false)
        } else {
            None
        }
    })
}
fn conocido(nombre: &str) -> bool {
    let l = llano(nombre).replace('ñ', "n");
    l.split_whitespace().next().is_some_and(|p| {
        en(ELLAS, p) || en(ELLOS, p) || en("dona don sr sra srta senorita dr dra tio nino abuelito profesor profesora maestro maestra narrador narradora mama papa hija hijo abuela tia tio nina nino senora senor doctora doctor maria ana laura lucia sofia valentina camila daniela gabriela andrea paula mariana fernanda carla claudia diana elena emma eva gloria julia juana karla lola luisa marta martha mia monica natalia olivia patricia renata rosa sandra sara silvia teresa valeria veronica victoria violeta alicia adriana alejandra amanda angela antonia barbara carolina catalina cecilia cristina isabella regina rebeca", p)
    })
}

#[derive(Default, Clone)]
struct Marca {
    nombre: Option<String>,
    mujer: Option<bool>,
    tono: Option<&'static str>,
}
/// Lee «mujer, triste» o «voz de mujer». None si hay algo que no es una indicacion.
fn indicaciones(s: &str) -> Option<Marca> {
    let mut m = Marca::default();
    let l = llano(s).replace('ñ', "n");
    for p in l.split(|c: char| !c.is_alphanumeric()).filter(|x| !x.is_empty()) {
        if let Some(t) = tono(p) {
            m.tono = Some(t);
        } else if let Some(g) = genero_escrito(p) {
            m.mujer = Some(g);
        } else if !en("voz de con tono y muy en off una un la", p) {
            return None;
        }
    }
    (m.mujer.is_some() || m.tono.is_some()).then_some(m)
}

/// Separa «Nombre (indicaciones)» si tiene forma de nombre.
fn nombre_y_marcas(s: &str) -> Option<Marca> {
    let mut s = s.trim().trim_matches(|c| c == '*' || c == '_' || c == '#' || c == '-').trim();
    let l = llano(s);
    for a in ["parte de ", "habla ", "voz de ", "dice ", "turno de "] {
        if l.starts_with(a) {
            s = s.char_indices().nth(a.chars().count()).map_or("", |(i, _)| &s[i..]);
            break;
        }
    }
    let (n, dentro) = match s.find(['(', '[']) {
        Some(i) => (s[..i].trim(), Some(s[i + 1..].trim_end_matches([')', ']', ' ']))),
        None => (s, None),
    };
    // «María, mujer» y «María - triste» tambien valen
    let (n, resto) = match n.find([',', '-', '–', '—']) {
        Some(i) => (n[..i].trim(), Some(n[i..].trim_matches([',', '-', '–', '—', ' ']))),
        None => (n, None),
    };
    let mut m = Marca::default();
    for x in [dentro, resto].into_iter().flatten().filter(|x| !x.is_empty()) {
        let i = indicaciones(x)?;
        m.mujer = i.mujer.or(m.mujer);
        m.tono = i.tono.or(m.tono);
    }
    let palabras = n.split_whitespace().count();
    let forma = (1..=4).contains(&palabras)
        && n.chars().count() <= 32
        && n.chars().next().is_some_and(|c| c.is_alphabetic() && !c.is_lowercase()) // en chino no hay mayusculas
        && n.chars().all(|c| c.is_alphanumeric() || " .'’".contains(c))
        && n.chars().any(char::is_alphabetic);
    if !forma || llano(n).replace('ñ', "n").split_whitespace().any(|p| en(NADIE, p.trim_end_matches('.'))) {
        return None;
    }
    m.nombre = Some(n.to_string());
    Some(m)
}

/// Empieza la linea con alguien? Devuelve quien y lo que dice.
fn cabecera(l: &str) -> Option<(Marca, &str)> {
    let l = l.trim();
    if let Some(r) = l.strip_prefix('[') {
        let (d, resto) = r.split_once(']')?;
        return Some((nombre_y_marcas(d)?, resto.trim().trim_start_matches(':').trim()));
    }
    if let Some((a, b)) = l.split_once([':', '：']) {
        let hora = a.ends_with(|c: char| c.is_ascii_digit()) && b.starts_with(|c: char| c.is_ascii_digit());
        if !hora && !b.starts_with("//") {
            return nombre_y_marcas(a.trim()).map(|m| (m, b.trim().trim_start_matches(['*', '_']).trim_start()));
        }
    }
    // «Parte de María», en su propia linea y sin dos puntos
    llano(l).starts_with("parte de ").then(|| nombre_y_marcas(l)).flatten().map(|m| (m, ""))
}

/// Saca las marcas de tono que haya dentro del texto: «(triste) Adiós. (enojado) ¡Vete!»
fn por_tonos(texto: &str, inicial: Option<&'static str>) -> Vec<(Option<&'static str>, String)> {
    let (mut sal, mut t, mut b, mut r) = (Vec::new(), inicial, String::new(), texto);
    while let Some(i) = r.find(['(', '[']) {
        let cierre = if r[i..].starts_with('(') { ')' } else { ']' };
        let Some(f) = r[i..].find(cierre) else { break };
        match indicaciones(&r[i + 1..i + f]).filter(|m| m.tono.is_some()) {
            Some(m) => {
                b.push_str(&r[..i]);
                sal.push((t, std::mem::take(&mut b)));
                t = m.tono;
            }
            None => b.push_str(&r[..=i + f]),
        }
        r = &r[i + f + 1..];
    }
    b.push_str(r);
    sal.push((t, b));
    sal.retain(|(_, x)| x.chars().any(char::is_alphanumeric));
    sal.into_iter().map(|(t, x)| (t, x.split_whitespace().collect::<Vec<_>>().join(" "))).collect()
}

pub fn leer(texto: &str) -> Guion {
    let texto = texto.replace("\r\n", "\n").replace('\r', "\n");
    let mut veces: HashMap<String, usize> = HashMap::new();
    for (m, _) in texto.lines().filter_map(cabecera) {
        *veces.entry(llano(m.nombre.as_deref().unwrap_or(""))).or_default() += 1;
    }
    let seguro = |m: &Marca, l: &str| {
        let n = m.nombre.as_deref().unwrap_or("");
        m.mujer.is_some()
            || m.tono.is_some()
            || l.trim().starts_with('[')
            || llano(l).starts_with("parte de ")
            || conocido(n)
            || veces[&llano(n)] > 1
    };
    let alguien = texto.lines().any(|l| cabecera(l).is_some_and(|(m, _)| seguro(&m, l)));
    // si ya se sabe que es un dialogo, un nombre raro que habla una sola vez tambien es alguien
    let vale = |m: &Marca, l: &str| seguro(m, l) || alguien && m.nombre.as_deref().is_some_and(|n| n.split_whitespace().count() <= 2);

    let mut g = Guion::default();
    let mut nombres: HashMap<String, (String, Option<bool>)> = HashMap::new();
    let mut bloque: Vec<Frag> = Vec::new();
    let (mut quien, mut tono_de) = (NARRADOR.to_string(), None);
    let mut esperando = false; // el nombre iba solo en su linea: lo que dice viene despues
    let mut varias = false; // y sigue siendo suyo hasta la linea en blanco
    let mut cortada = false; // la linea anterior no acabo la frase: esta es su continuacion
    let unido = |b: &mut Vec<Frag>| {
        let mut v: Vec<Frag> = Vec::new();
        for f in b.drain(..) {
            match v.last_mut() {
                Some(u) if u.quien == f.quien && u.tono == f.tono => {
                    u.texto.push(' ');
                    u.texto.push_str(&f.texto);
                }
                _ => v.push(f),
            }
        }
        v
    };
    let mut lineas = Vec::new(); // para el guion sin lineas en blanco, donde cada linea es una parte
    for l in texto.lines() {
        if l.trim().is_empty() {
            if !bloque.is_empty() {
                g.partes.push(unido(&mut bloque));
            }
            cortada = false;
            if !esperando {
                varias = false;
                (quien, tono_de) = (NARRADOR.into(), None);
            }
            continue;
        }
        let mut dice = l.trim();
        if let Some((m, resto)) = cabecera(l).filter(|(m, _)| vale(m, l)) {
            let n = m.nombre.clone().unwrap_or_default();
            let clave = llano(&n);
            quien = if en("narrador narradora", &clave) || clave == "voz en off" { NARRADOR.into() } else { clave };
            tono_de = m.tono;
            let e = nombres.entry(quien.clone()).or_insert_with(|| (n.clone(), None));
            e.1 = m.mujer.or(e.1).or_else(|| genero(&n));
            dice = resto;
            esperando = dice.is_empty();
            varias = esperando; // el nombre iba solo: todo el bloque es suyo
            if esperando {
                continue;
            }
        } else if !varias && !cortada {
            // una linea nueva sin nombre vuelve al narrador
            (quien, tono_de) = (NARRADOR.into(), None);
        }
        cortada =
            !dice.trim_end_matches(['"', '\'', '»', '”', ')', '*', '_', ' ']).ends_with(['.', '!', '?', '…', ':', ';', '。', '！', '？']);
        esperando = false;
        for (t, x) in por_tonos(dice, tono_de) {
            let f = Frag { quien: quien.clone(), tono: t, texto: x };
            lineas.push(vec![f.clone()]);
            bloque.push(f);
        }
    }
    if !bloque.is_empty() {
        g.partes.push(unido(&mut bloque));
    }
    if g.partes.len() == 1 && !alguien {
        g.partes = lineas;
    }
    let mut vistos = HashSet::new();
    for f in g.partes.iter().flatten() {
        if vistos.insert(f.quien.clone()) {
            let (nombre, mujer) = nombres.get(&f.quien).cloned().unwrap_or(("Narrador".into(), None));
            let nombre = if f.quien == NARRADOR { "Narrador".into() } else { bonito(&nombre) };
            g.personajes.push(Personaje { clave: f.quien.clone(), nombre, mujer, letras: 0 });
        }
        if let Some(p) = g.personajes.iter_mut().find(|p| p.clave == f.quien) {
            p.letras += f.texto.chars().count();
        }
    }
    g.personajes.sort_by_key(|p| p.clave != NARRADOR); // conserva el orden de los demas
    g
}
/// «MARÍA JOSÉ» se muestra «María José».
fn bonito(n: &str) -> String {
    if n.chars().any(char::is_lowercase) {
        return n.into();
    }
    n.split_whitespace()
        .map(|p| {
            let mut c = p.chars();
            c.next().map_or(String::new(), |x| x.to_string() + &c.as_str().to_lowercase())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// De que trata el guion, con el mismo nombre que los estilos de las voces.
pub fn estilo(texto: &str) -> &'static str {
    // raices: «fantasma» cuenta fantasmas; «sangr», sangre y sangriento
    const PISTAS: [(&str, &str); 5] = [
        ("Terror", "terror miedo fantasma sangr muert cadaver demonio diablo espirit embruj maldi oscur sombra susurr grit asesin cementerio tumba escalofr aterr horror pesadill bruja poseid ouija sotano crujid criatura monstruo sobrenatural paranormal desaparec pasos"),
        ("Redes", "jaja chiste gracios risa chisme amig suegra borrach ridicul verguenza locura increible viral broma flip chistos payaso cunad meme obvio literal"),
        ("Enseñar", "paso aprend ensen truco tutorial descarg instal configur aplicacion boton herramienta consejo facil programa archivo clic guia receta ingrediente minutos opcion pantalla"),
        ("Drama", "llor lagrim abraz despedi extran amor corazon triste perdon funeral carta recuerd nostalg hospital enferm esperanza hij madre padre abuel promet solo sola murio"),
        ("Tráiler", "batalla guerra guerrer ejercito imperio espada heroe destino gloria honor victoria venganza reino dragon trono legend conquist soldad luchar rendir"),
    ];
    let l = llano(texto).replace('ñ', "n");
    let ps: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|x| x.len() > 2).collect();
    if ps.is_empty() {
        return "Historias";
    }
    let mut mejor = ("Historias", 0.0);
    for (e, r) in PISTAS {
        let raices: Vec<&str> = r.split_whitespace().collect();
        let (mut n, mut distintas) = (0, HashSet::new());
        for p in &ps {
            if let Some(x) = raices.iter().find(|x| p.starts_with(**x)) {
                n += 1;
                distintas.insert(*x);
            }
        }
        let nota = n as f64 / (ps.len() as f64).max(25.0);
        // una palabra suelta no hace un guion de terror
        if distintas.len() >= 2 && nota >= 0.025 && nota > mejor.1 {
            mejor = (e, nota);
        }
    }
    mejor.0
}

/// Una voz con acento extranjero solo le toca sola a quien el guion pinta asi; para los demas hay que elegirla.
const ACENTO: &str = "extranjera";
/// Como es alguien segun lo que se escribe de el. Son los mismos rasgos que llevan las voces en `voces.json`.
const RASGOS: [(&str, &str); 8] = [
    ("mayor", "abuel ancian viej veteran"),
    ("joven", "nina nino joven jovencit hija hijo estudiant adolescent muchach"),
    ("fuerte", "rey reina general capitan jefe jefa coronel guerrer soldad demoni diablo monstru gigant policia guardia villan furios"),
    ("misterioso", "bruj fantasm espirit sombra desconocid vampir asesin siniestr misterios"),
    ("amable", "doctor profesor maestr enfermer madre padre mama papa amable carinos bondados"),
    ("alegre", "amig vecin payas bromist alegr divertid gracios"),
    ("suave", "timid dulce tiern tranquil calmad triste"),
    (ACENTO, "gring estadounidens norteamerican extranjer turist"),
];
/// Lee el papel («la abuela»), lo que el narrador cuenta cerca de su nombre («la anciana Carla») y como habla.
fn rasgos(g: &Guion, p: &Personaje) -> HashSet<&'static str> {
    let mut r = HashSet::new();
    let mira = |r: &mut HashSet<&'static str>, x: &str| {
        for (rasgo, raices) in RASGOS {
            if raices.split_whitespace().any(|y| x.starts_with(y)) {
                r.insert(rasgo);
            }
        }
    };
    let palabras = |t: &str| -> Vec<String> {
        let l = llano(t).replace('ñ', "n");
        l.split(|c: char| !c.is_alphanumeric()).filter(|x| !x.is_empty()).map(String::from).collect()
    };
    let nombre = palabras(&p.nombre);
    nombre.iter().for_each(|x| mira(&mut r, x));
    let Some(propio) = nombre.iter().find(|x| x.len() > 3 && !en("dona senor senora", x)) else { return r };
    let (mut tonos, mut gritos, mut dichas) = (HashMap::new(), 0, 0);
    for f in g.partes.iter().flatten() {
        if f.quien == p.clave {
            dichas += 1;
            gritos += usize::from(f.texto.contains('!'));
            *tonos.entry(f.tono.unwrap_or("normal")).or_insert(0) += 1;
        } else if f.quien == NARRADOR {
            for frase in f.texto.split(['.', '!', '?', ';']) {
                let ps = palabras(frase);
                for (i, _) in ps.iter().enumerate().filter(|(_, x)| *x == propio) {
                    ps[i.saturating_sub(4)..ps.len().min(i + 5)].iter().for_each(|x| mira(&mut r, x));
                }
            }
        }
    }
    let casi = |t: &str| tonos.get(t).is_some_and(|n| n * 2 >= dichas);
    if casi("enojado") {
        r.insert("fuerte");
    }
    if casi("triste") || casi("miedo") {
        r.insert("suave");
    }
    if casi("alegre") || dichas > 1 && gritos == dichas && !casi("enojado") {
        r.insert("alegre");
    }
    r
}

/// Un numero que siempre sale igual para el mismo texto, en cualquier sistema y version.
pub fn semilla(t: &str) -> u64 {
    let h = t.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let h = (h ^ (h >> 33)).wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^ (h >> 33)
}

/// Palabras distintas de un guion, sin las cortas, que salen en todos.
fn vocabulario(t: &str) -> HashSet<String> {
    llano(t).split(|c: char| !c.is_alphanumeric()).filter(|x| x.chars().count() > 3).map(String::from).collect()
}
/// Hace falta algo de texto para saber si es otra historia.
pub fn se_puede_comparar(t: &str) -> bool {
    vocabulario(t).len() >= 5
}
/// Si es la historia de antes, corregida o continuada, sus personajes conservan la voz. Si es otra, se reparte de nuevo.
pub fn misma_historia(antes: &str, ahora: &str) -> bool {
    let (a, b) = (vocabulario(antes), vocabulario(ahora));
    if a.len() < 5 || b.len() < 5 {
        return true;
    }
    if a.intersection(&b).count() * 2 >= a.len().min(b.len()) {
        return true;
    }
    // otro capitulo: texto nuevo, pero hablan los mismos
    let quienes = |t: &str| -> HashSet<String> { leer(t).personajes.into_iter().map(|p| p.clave).filter(|c| c != NARRADOR).collect() };
    let (a, b) = (quienes(antes), quienes(ahora));
    let iguales = a.intersection(&b).count();
    iguales >= 2 && iguales * 2 >= a.len().min(b.len())
}

/// Una voz para cada personaje, segun la historia y como es cada uno. Respeta las ya puestas y no repite mientras queden libres.
/// `semilla` cambia con cada historia: entre las voces que le van bien a alguien, decide cual le toca.
pub fn repartir(
    g: &Guion,
    estilo: &str,
    voces: &[FichaVoz],
    puestas: &HashMap<String, String>,
    mujeres: &HashMap<String, bool>,
    semilla_de: u64,
) -> HashMap<String, String> {
    let gustos: &[&str] = match estilo {
        "Terror" => &["Terror", "Drama", "Historias"],
        "Redes" => &["Redes", "Enseñar", "Historias"],
        "Enseñar" => &["Enseñar", "Historias", "Redes"],
        "Drama" => &["Drama", "Historias", "Enseñar"],
        "Tráiler" => &["Tráiler", "Historias", "Drama"],
        _ => &["Historias", "Enseñar", "Drama"],
    };
    let mut r: HashMap<String, String> = g
        .personajes
        .iter()
        .filter_map(|p| Some((p.clave.clone(), voces.iter().find(|v| Some(&v.id) == puestas.get(&p.clave))?.id.clone())))
        .collect();
    let mut usadas: HashSet<String> = r.values().cloned().collect();
    for p in &g.personajes {
        if r.contains_key(&p.clave) {
            continue;
        }
        let mujer = mujeres.get(&p.clave).copied().or(p.mujer);
        let narra = p.clave == NARRADOR;
        let suyos = if narra { HashSet::new() } else { rasgos(g, p) };
        let nota = |v: &FichaVoz| {
            let gusto = gustos.iter().position(|e| *e == v.estilo).map_or(0, |i| 40 - 10 * i as u64);
            let parecido = 45 * v.rasgos.split_whitespace().filter(|x| suyos.contains(x)).count() as u64;
            let narrador = if narra && v.estilo == "Historias" { 10 } else { 0 };
            gusto + parecido + narrador + semilla(&format!("{semilla_de}/{}/{}", p.clave, v.id)) % 60
        };
        let acento = |v: &FichaVoz| v.rasgos.split_whitespace().any(|x| x == ACENTO);
        // si no se sabe quien es, lo del genero no cuenta; el genero pesa mas que no repetir
        let elegida = voces
            .iter()
            .max_by_key(|v| (mujer.is_none_or(|m| m == v.mujer), acento(v) == suyos.contains(ACENTO), !usadas.contains(&v.id), nota(v)));
        if let Some(v) = elegida {
            usadas.insert(v.id.clone());
            r.insert(p.clave.clone(), v.id.clone());
        }
    }
    r
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn textos(g: &Guion) -> Vec<Vec<(&str, Option<&str>, &str)>> {
        g.partes.iter().map(|p| p.iter().map(|f| (f.quien.as_str(), f.tono, f.texto.as_str())).collect()).collect()
    }
    #[test]
    fn sin_personajes_sigue_igual() {
        let s =
            |t: &str| leer(t).partes.iter().map(|p| p.iter().map(|f| f.texto.clone()).collect::<Vec<_>>().join("|")).collect::<Vec<_>>();
        assert_eq!(s("Uno.\nsigue\n\n\n  \nDos.\r\n\r\nTres"), ["Uno. sigue", "Dos.", "Tres"]);
        assert_eq!(s("a\nb\nc"), ["a", "b", "c"]);
        assert!(s(" \n\n***\n\n—").is_empty());
        assert_eq!(s("Hola\n\n---\n\nAdiós").len(), 2);
        // dos puntos que no son nadie hablando
        assert_eq!(
            s("Lo peor de todo: nadie lo sabía\n\nNota: esto es real\n\nEran las 3:00 de la mañana"),
            ["Lo peor de todo: nadie lo sabía", "Nota: esto es real", "Eran las 3:00 de la mañana"]
        );
        assert_eq!(leer("Ingredientes: sal\n\nIngredientes: pan").personajes.len(), 1);
    }
    #[test]
    fn dialogo() {
        let g = leer(
            "Era de noche.\nMaría: ¿Quién está ahí?\nPEDRO (enojado): ¡Vete y no\nvuelvas!\nPedro cerró la puerta.\n\nNadie contestó.",
        );
        assert_eq!(
            textos(&g),
            [
                vec![
                    ("narrador", None, "Era de noche."),
                    ("maria", None, "¿Quién está ahí?"),
                    ("pedro", Some("enojado"), "¡Vete y no vuelvas!"),
                    ("narrador", None, "Pedro cerró la puerta."),
                ],
                vec![("narrador", None, "Nadie contestó.")]
            ]
        );
        let p: Vec<_> = g.personajes.iter().map(|p| (p.nombre.as_str(), p.mujer)).collect();
        assert_eq!(p, [("Narrador", None), ("María", Some(true)), ("Pedro", Some(false))]);
    }
    #[test]
    fn otras_formas_de_escribirlo() {
        let g = leer(
            "Parte de María:\n\nHola a todos.\n\n[Alex, mujer]\nSoy Alex.\nMucho gusto.\n\nParte de Kai (voz de mujer)\nHola.\n\n**Lucía:** ¿Qué tal?",
        );
        let p: Vec<_> = g.personajes.iter().map(|p| (p.nombre.as_str(), p.mujer)).collect();
        assert_eq!(p, [("María", Some(true)), ("Alex", Some(true)), ("Kai", Some(true)), ("Lucía", Some(true))]);
        assert_eq!(g.partes.len(), 4);
        assert_eq!(g.partes[1], [Frag { quien: "alex".into(), tono: None, texto: "Soy Alex. Mucho gusto.".into() }]);
        assert_eq!(g.partes[3][0].texto, "¿Qué tal?");
    }
    #[test]
    fn quien_habla_una_sola_vez() {
        let g = leer("Doña Rosa: ¡Qué alegría!\nKim: No grites.\nEl problema: no hay luz.\nLa niña: Tengo miedo.");
        let p: Vec<_> = g.personajes.iter().map(|p| (p.nombre.as_str(), p.mujer)).collect();
        assert_eq!(p, [("Narrador", None), ("Doña Rosa", Some(true)), ("Kim", None), ("La niña", Some(true))]);
        assert_eq!(g.partes[0][1].texto, "No grites.");
    }
    #[test]
    fn tonos_marcados() {
        let g = leer("(triste) Ya no va a volver. (enojado) ¡Y es tu culpa! (o eso creo)");
        assert_eq!(
            textos(&g),
            [[("narrador", Some("triste"), "Ya no va a volver.")], [("narrador", Some("enojado"), "¡Y es tu culpa! (o eso creo)")]]
        );
    }
    #[test]
    fn hombre_o_mujer() {
        for n in ["María", "Ana", "Carmen", "Raquel", "La doctora", "Mamá", "Abuela", "Isabel", "Niña", "Doña Rosa", "Zoe"] {
            assert_eq!(genero(n), Some(true), "{n}");
        }
        for n in ["Pedro", "Luca", "Papá", "El guardia", "José María", "Nicolás", "Don Luis", "Niño", "Señor García", "Elías"] {
            assert_eq!(genero(n), Some(false), "{n}");
        }
        assert_eq!(genero("Kim"), None);
    }
    #[test]
    fn de_que_trata() {
        assert_eq!(
            estilo("La puerta se cerró de golpe. Un susurro salió del sótano y la sombra se movió. Había sangre en el piso."),
            "Terror"
        );
        assert_eq!(
            estilo("Hoy vas a aprender un truco. Primer paso: descarga la aplicación y pulsa el botón de configuración."),
            "Enseñar"
        );
        assert_eq!(estilo("En 1908 algo explotó en el cielo de Siberia y arrasó ochenta millones de árboles."), "Historias");
        assert_eq!(estilo("Amiga, te cuento el chisme: mi suegra se cayó, jajaja, qué vergüenza"), "Redes");
    }
    fn voces() -> Vec<FichaVoz> {
        serde_json::from_slice(&std::fs::read("recursos/voces.json").unwrap()).unwrap()
    }
    fn reparto(t: &str, puestas: &HashMap<String, String>, semilla: u64) -> HashMap<String, String> {
        repartir(&leer(t), estilo(t), &voces(), puestas, &HashMap::new(), semilla)
    }
    #[test]
    fn cinco_personajes_cinco_voces() {
        let g = leer("Ana: hola\nRosa: hola\nPedro: hola\nLuis: hola\nCarmen: hola");
        let v = voces();
        let a_mano = HashMap::from([("rosa".to_string(), "mia".to_string())]);
        for s in 0..50 {
            let r = repartir(&g, "Terror", &v, &a_mano, &HashMap::new(), s);
            assert_eq!(r["rosa"], "mia");
            assert_eq!(r.values().collect::<HashSet<_>>().len(), 5);
            for p in &g.personajes {
                assert_eq!(v.iter().find(|x| x.id == r[&p.clave]).unwrap().mujer, p.mujer.unwrap(), "{}", p.nombre);
            }
        }
    }
    #[test]
    fn cada_historia_con_otras_voces() {
        let t = "Era de noche.\nMaría: ¿Quién está ahí?\nPedro: Soy yo.";
        let elencos: HashSet<Vec<String>> = (0..20)
            .map(|s| {
                let r = reparto(t, &HashMap::new(), s);
                vec![r["narrador"].clone(), r["maria"].clone(), r["pedro"].clone()]
            })
            .collect();
        assert!(elencos.len() >= 12, "solo {} elencos distintos", elencos.len());
        assert_eq!(reparto(t, &HashMap::new(), 7), reparto(t, &HashMap::new(), 7));
    }
    #[test]
    fn la_voz_de_un_personaje_no_se_mueve() {
        let t = "Era de noche.\nMaría: ¿Quién está ahí?\nPedro: Soy yo.";
        let antes = reparto(t, &HashMap::new(), 3);
        let luego = reparto(&format!("Luis: Esperen.\nAna: Hay sangre, un cadáver y un fantasma.\n{t}\nMaría: ¡Ah!"), &antes, 3);
        for (quien, voz) in &antes {
            assert_eq!(&luego[quien], voz, "{quien}");
        }
        assert_eq!(luego.values().collect::<HashSet<_>>().len(), 5);
    }
    #[test]
    fn la_voz_va_con_el_personaje() {
        let t = "El anciano rey Andrés entró en la sala.\nAndrés: Traigan mi espada.\nLa niña: Tengo sueño.";
        let g = leer(t);
        let quien = |c: &str| rasgos(&g, g.personajes.iter().find(|p| p.clave == c).unwrap());
        assert_eq!(quien("andres"), HashSet::from(["mayor", "fuerte"]));
        assert!(quien("la niña").contains("joven"), "{:?}", quien("la niña"));
        let v = voces();
        for s in 0..30 {
            let r = reparto(t, &HashMap::new(), s);
            let suya = &v.iter().find(|x| x.id == r["andres"]).unwrap().rasgos;
            assert!(suya.contains("mayor") || suya.contains("fuerte"), "{suya}");
        }
    }
    #[test]
    fn el_acento_solo_para_quien_lo_tiene() {
        for s in 0..60 {
            let r = reparto("Era de noche.\nMaría: ¿Quién está ahí?\nRosa: Soy yo.\nLa niña: Hola.", &HashMap::new(), s);
            assert!(r.values().all(|v| v != "emily"), "{r:?}");
            let r = reparto("Pedro: ¿Quién es?\nLa gringa: Me llamo Kate.\nPedro: Hola.\nLa gringa: ¡Hola!", &HashMap::new(), s);
            assert_eq!(r["la gringa"], "emily");
        }
    }
    #[test]
    fn otra_historia_o_la_misma() {
        let a = "La puerta se cerró de golpe cuando Marta llegó a la vieja casa del bosque.\nMarta: ¿Quién anda ahí?\nPedro: No abras.";
        assert!(misma_historia(a, &format!("{a}\nDe pronto alguien gritó desde el sótano oscuro.")));
        assert!(misma_historia(a, "Pasaron veinte años sobre aquel pueblo.\nMarta: Todavía sueño con aquello.\nPedro: Olvídalo."));
        assert!(!misma_historia(a, "Hoy vamos a preparar arroz con pollo, una receta sencilla para toda la familia."));
        assert!(misma_historia(a, "Hoy"));
        assert!(misma_historia("", a));
    }
}
