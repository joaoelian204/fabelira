//! Una sesión de trabajo: enciende la máquina, le manda los encargos y la apaga. El teléfono solo pide y espera; no genera nada.

use crate::colab::{apagar, Maquina};
use crate::drive;
use crate::encargo::{tandas, TANDAS};
use crate::red::{fallo, Fallo, Red, Res};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::path::Path;
use std::time::{Duration, Instant};

/// Lo que se ejecuta dentro de Colab: los mismos archivos que usa la versión de escritorio.
macro_rules! parte {
    ($n:literal) => {
        ($n, include_bytes!(concat!("../../../motor/colab/", $n)) as &[u8])
    };
}
const PARTES: [(&str, &[u8]); 9] = [
    parte!("audio.py"),
    parte!("bajar.py"),
    parte!("director.py"),
    parte!("identidad.py"),
    parte!("idiomas.py"),
    parte!("montaje.py"),
    parte!("subida.py"),
    parte!("subtitulos.py"),
    parte!("texto.py"),
];

fn cambia(s: String, a: &str, b: &str) -> String {
    assert_eq!(s.matches(a).count(), 1, "cambió en el escritorio: {a}");
    s.replace(a, b)
}

/// El trabajador del escritorio, que además conoce la timidez y manda el dibujo de cada audio (`onda`, en `movil.py`).
pub fn trabajador_py() -> String {
    let s = include_str!("../../../motor/colab/trabajador.py");
    let s = cambia(s.into(), "RITMO = {", "RITMO = {\"timido\": 0.92, ");
    let s = cambia(s, "FUERZA = {", "FUERZA = {\"timido\": -1.0, ");
    cambia(s, "\"seg\": round(dura, 1),", "\"seg\": round(dura, 1), \"onda\": onda(w, P, sr),")
}

/// La preparación es la del escritorio con dos cambios: carga más cosas a la vez (`movil.py`) y solo baja lo que lee las emociones
/// cuando hacen falta. Son 3,9 GB menos.
pub fn preparar_sh() -> String {
    let s = include_str!("../../../motor/colab/preparar.sh");
    let s = cambia(s.into(), "-u trabajador.py >", "-u movil.py >");
    cambia(
        s,
        "  python3 bajar.py modelos director=",
        "  while [ ! -e con-emocion ]; do sleep 0.5; done\n  python3 bajar.py modelos director=",
    )
}

/// Cuántas veces empieza de nuevo sola antes de pedir ayuda.
const INTENTOS: u32 = 4;
/// Las frases sueltas del último guion.
const FRASES: &str = "ultimo.zip";
const CARPETA: &str = "import os; os.makedirs('/content/fabelira', exist_ok=True); print('@@bien@@')";
const PREPARAR: &str = "import subprocess, os
m = '/content/fabelira/.lanzado'
if not os.path.exists(m):
    open(m, 'w').close()
    subprocess.Popen('cd /content/fabelira; bash preparar.sh > preparar.log 2>&1', shell=True, executable='/bin/bash',
                     start_new_session=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
print('@@bien@@')";

pub type Avisa<'a> = dyn FnMut(Value) + 'a;

/// La máquina y lo que ya tiene. Se guarda entre un audio y el siguiente para no empezar de cero.
pub struct Sesion {
    red: Red,
    maquina: Option<Maquina>,
    num: u64,
    emocion: bool,
    /// Las grabaciones que ya tiene la máquina.
    voces: HashSet<String>,
    /// De qué carpeta de Drive son las frases que recuerda.
    frases_de: String,
}

impl Sesion {
    pub fn nueva(red: Red) -> Self {
        Self { red, maquina: None, num: 0, emocion: false, voces: HashSet::new(), frases_de: String::new() }
    }

    pub fn apagar(&mut self) -> bool {
        self.maquina = None;
        apagar(&self.red)
    }

    /// Enciende la máquina y la deja preparándose, sin esperar.
    fn lanzar(&mut self, emocion: bool, avisa: &mut Avisa) -> Res<()> {
        let red = self.red.clone();
        avisa(json!({ "ev": "fase", "fase": "maquina" }));
        drive::correo(&red)?; // antes de encender nada
        let mut m = Maquina::encender(&red, &mut |n, p| avisa(json!({ "ev": "espera", "intento": n, "porque": p })))?;
        (self.num, self.emocion) = (0, emocion);
        self.voces.clear();
        self.frases_de.clear();
        avisa(json!({ "ev": "fase", "fase": "instalando" }));
        remoto(&red, &mut m, CARPETA)?;
        for (n, b) in PARTES {
            m.subir(n, b)?;
        }
        m.subir("trabajador.py", trabajador_py().as_bytes())?;
        m.subir("movil.py", include_bytes!("movil.py"))?;
        m.subir("preparar.sh", preparar_sh().as_bytes())?;
        if emocion {
            m.subir("con-emocion", b"1")?;
        }
        remoto(&red, &mut m, PREPARAR)?;
        avisa(json!({ "ev": "fase", "fase": "modelos" }));
        self.maquina = Some(m);
        Ok(())
    }

    /// ¿Sigue encendida y sin problemas? Colab puede cerrarla cuando quiera.
    fn viva(&mut self) -> bool {
        let Some(m) = &mut self.maquina else { return false };
        let e = m.leer("estado.json").ok().flatten().and_then(|t| serde_json::from_str::<Value>(&t).ok());
        e.is_some_and(|e| matches!(e["fase"].as_str(), Some("libre" | "hecho")))
    }

    /// Deja la máquina lista mientras la persona escribe. Si algo falla, la apaga.
    pub fn preparar(&mut self, emocion: bool, avisa: &mut Avisa) -> Res<Value> {
        if self.viva() {
            return Ok(json!({ "lista": true }));
        }
        let r = self.lanzar(emocion, avisa).and_then(|()| self.seguir(0, avisa));
        if r.is_err() {
            avisa(json!({ "ev": "apagando" }));
            self.apagar();
        }
        r.map(|_| json!({ "lista": true }))
    }

    /// Hace un encargo de principio a fin. `voces` es la carpeta con las grabaciones. Si sale bien, la máquina queda encendida
    /// para el siguiente; si no, queda apagada. Un guion largo va en tandas, todas a la misma carpeta de Drive, y avisa al guardar
    /// cada una. `desde`: las tandas que ya estaban hechas. `quedan`: las que esperan a que la persona siga.
    pub fn hacer(&mut self, encargo: &Value, voces: &Path, avisa: &mut Avisa) -> Res<Value> {
        let ya = &encargo["carpeta"];
        let mut carpeta = ya["id"].as_str().map(|id| drive::Carpeta { id: id.into(), nombre: ya["nombre"].as_str().unwrap_or("").into() });
        let partes = encargo["partes"].as_array().cloned().unwrap_or_default();
        let letras = |p: &Value| {
            let f = p["frases"].as_array().into_iter().flatten();
            f.map(|f| f["texto"].as_str().map_or(0, |t| t.chars().count())).sum()
        };
        let todas = tandas(&partes.iter().map(letras).collect::<Vec<usize>>());
        if todas.len() < 2 || encargo["repetir"].is_object() {
            return self.una(encargo, voces, &mut carpeta, avisa);
        }
        let desde = encargo["desde"].as_u64().unwrap_or(0) as usize;
        let hoy: Vec<_> = todas.iter().enumerate().skip(desde).take(TANDAS).collect();
        let total = hoy.iter().map(|(_, (_, l))| l).sum::<usize>().max(1) as f64;
        let (mut antes, mut archivos, mut r) = (0.0, vec![], Value::Null);
        for (i, (cuales, l)) in &hoy {
            let ultima = *i == hoy[hoy.len() - 1].0;
            let mut j = encargo.clone();
            j["partes"] = partes[cuales.clone()].into();
            j["tanda"] = true.into();
            if *i > 0 {
                j["texto"] = Value::Null; // el guion ya se guardó con la primera
            }
            if cuales.len() < 2 {
                j["completo"] = Value::Null;
            } else if let Some(c) = encargo["completo"].as_str() {
                j["completo"] = format!("{c} {} de {}", i + 1, todas.len()).into();
            }
            r = self.una(&j, voces, &mut carpeta, &mut |mut v| {
                if v["ev"] == "avance" {
                    let va = v["hecho"].as_f64().unwrap_or(0.0) / v["total"].as_f64().unwrap_or(1.0).max(1.0);
                    (v["hecho"], v["total"]) = (json!(antes + va * *l as f64), json!(total));
                }
                if ultima || v["fase"] != "guardando" {
                    avisa(v);
                }
            })?;
            antes += *l as f64;
            avisa(
                json!({ "ev": "tanda", "hechas": i + 1, "de": todas.len(), "carpeta": r["carpeta"], "enlace": r["enlace"], "archivos": r["archivos"] }),
            );
            archivos.extend(r["archivos"].as_array().cloned().unwrap_or_default());
        }
        if r.is_null() {
            return fallo("SIN_TEXTO", "ya estaban todas");
        }
        r["archivos"] = archivos.into();
        r["quedan"] = (todas.len() - desde - hoy.len()).into();
        Ok(r)
    }

    /// Una tanda, empezando otra vez si algo falla.
    fn una(&mut self, encargo: &Value, voces: &Path, carpeta: &mut Option<drive::Carpeta>, avisa: &mut Avisa) -> Res<Value> {
        let mut vez = 1;
        loop {
            match self.intento(encargo, voces, carpeta, avisa) {
                Ok(v) => return Ok(v),
                Err(e) => {
                    avisa(json!({ "ev": "apagando" }));
                    self.apagar();
                    if vez == INTENTOS || !se_arregla_sola(&e) {
                        return Err(e);
                    }
                    self.red.cancelado()?;
                    vez += 1;
                    avisa(json!({ "ev": "de-nuevo", "intento": vez }));
                }
            }
        }
    }

    fn intento(&mut self, encargo: &Value, voces: &Path, carpeta: &mut Option<drive::Carpeta>, avisa: &mut Avisa) -> Res<Value> {
        let red = self.red.clone();
        let emocion = encargo["emocion"] == true;
        if self.maquina.is_some() && !self.viva() {
            self.apagar();
        }
        if self.maquina.is_none() {
            self.lanzar(emocion, avisa)?;
        }
        if carpeta.is_none() {
            *carpeta = Some(drive::carpeta(&red, encargo["nombre"].as_str().filter(|n| !n.is_empty()).unwrap_or("Sin nombre"))?);
        }
        let (Some(c), Some(m)) = (carpeta.as_ref(), self.maquina.as_mut()) else { return fallo("INTERNO", "") };
        if emocion && !self.emocion {
            m.subir("con-emocion", b"1")?;
            self.emocion = true;
        }
        for n in encargo["refs"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if !self.voces.contains(n) {
                let b = std::fs::read(voces.join(n)).map_err(|_| Fallo { cod: "INTERNO", det: format!("falta {n}") })?;
                m.subir(&format!("voz-{n}"), &b)?;
                self.voces.insert(n.into());
            }
        }
        let mut j = encargo.clone();
        let Some(o) = j.as_object_mut() else { return fallo("INTERNO", "encargo") };
        for k in ["nombre", "refs", "carpeta", "letras", "desde", "tanda"] {
            o.remove(k);
        }
        let texto = o.remove("texto");
        let mut subir = drive::direcciones(&red, &c.id, &nombres(encargo, ".wav"), "audio/x-wav")?;
        if encargo["subtitulos"].is_string() {
            subir.extend(drive::direcciones(&red, &c.id, &nombres(encargo, ".srt"), "application/x-subrip")?);
        }
        o.insert("subir".into(), subir.into());
        self.num += 1;
        o.insert("num".into(), self.num.into());
        // repetir una frase en una máquina nueva: le hacen falta las demás, que están en el teléfono
        if encargo["repetir"].is_object() && self.frases_de != c.id {
            let b = std::fs::read(voces.join(FRASES)).map_err(|_| Fallo { cod: "SIN_FRASES", det: String::new() })?;
            m.subir(FRASES, &b)?;
            o.insert("traido".into(), true.into());
        }
        self.frases_de.clear();
        m.subir("trabajo.json", j.to_string().as_bytes())?;

        let e = self.seguir(self.num, avisa)?;
        avisa(json!({ "ev": "fase", "fase": "guardando" }));
        self.frases_de = c.id.clone();
        if let Some(t) = texto.as_ref().and_then(Value::as_str) {
            drive::subir_texto(&red, &c.id, "Guion.txt", t)?;
        }
        // lo que Drive dice que tiene, no lo que creemos
        let hay = drive::lista(&red, &format!("'{}' in parents and trashed = false", c.id))?;
        let hechos = e["archivos"].as_array().cloned().unwrap_or_default();
        let falta = hechos.iter().any(|a| !hay.iter().any(|x| x["id"] == a["id"] && x["md5Checksum"] == a["md5"]));
        if falta || hechos.is_empty() {
            return fallo("GUARDAR", "");
        }
        // las frases sueltas, para poder escucharlas y repetir una. Si no llegan, los audios ya están en Drive.
        // las de un guion largo ocuparían cientos de megas en el teléfono: no se bajan
        let frases = encargo["tanda"] != true && self.maquina.as_mut().is_some_and(|m| m.bajar(FRASES, &voces.join(FRASES)).is_ok());
        Ok(json!({
            "carpeta": { "id": c.id, "nombre": c.nombre }, "enlace": format!("https://drive.google.com/drive/folders/{}", c.id),
            "archivos": hechos, "frases": frases,
        }))
    }
}

fn se_arregla_sola(e: &Fallo) -> bool {
    matches!(e.cod, "RED" | "GOOGLE" | "COLAB" | "PARADO" | "INSTALAR" | "GENERAR" | "GUARDAR" | "MAQUINA_PERDIDA")
}

fn nombres(j: &Value, fin: &str) -> Vec<String> {
    let sola = j["repetir"]["parte"].as_u64(); // al repetir una frase solo cambia el audio donde sale
    let partes = j["partes"].as_array().into_iter().flatten().enumerate();
    let partes = partes.filter(|(i, _)| sola.is_none_or(|s| s == *i as u64)).filter_map(|(_, p)| p["archivo"].as_str());
    partes.chain(j["completo"].as_str()).map(|n| format!("{n}{fin}")).collect()
}

fn remoto(red: &Red, m: &mut Maquina, codigo: &str) -> Res<()> {
    red.reintenta(|| match m.ejecutar(codigo, Duration::from_secs(60))?.contains("@@bien@@") {
        true => Ok(()),
        false => fallo("GOOGLE", "la máquina no contestó"),
    })
}

impl Sesion {
    /// Mira cómo va la máquina hasta que termine el encargo `num`, o hasta que esté lista si es 0. Pregunta menos seguido mientras se prepara: así gasta menos batería y datos.
    fn seguir(&mut self, num: u64, avisa: &mut Avisa) -> Res<Value> {
        let red = &self.red;
        let Some(m) = self.maquina.as_mut() else { return fallo("INTERNO", "") };
        let (mut antes, mut cambio) = (Value::Null, Instant::now());
        let mut corte: Option<Instant> = None;
        loop {
            let generando = antes["fase"] == "generando";
            red.esperar(if generando { 2.0 } else { 4.0 })?;
            let r = m.leer("estado.json").and_then(|e| match e {
                None if m.leer("preparado.mal")?.is_some() => fallo("INSTALAR", ""),
                e => Ok(e),
            });
            let e: Value = match r {
                // a medio escribir: se mira en la siguiente
                Ok(t) => t.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null),
                // sin internet, o mientras se renueva la llave, el trabajo sigue allá: se vuelve a preguntar
                Err(e) if matches!(e.cod, "RED" | "GOOGLE" | "SIN_SESION") => {
                    let d = *corte.get_or_insert_with(|| {
                        avisa(json!({ "ev": "red", "bien": false }));
                        Instant::now()
                    });
                    if d.elapsed() > red.segundo * 600 {
                        return Err(e);
                    }
                    continue;
                }
                Err(e) => return Err(e),
            };
            if corte.take().is_some() {
                avisa(json!({ "ev": "red", "bien": true }));
            }
            if e == antes {
                if cambio.elapsed() > red.segundo * 480 {
                    return fallo("PARADO", "");
                }
                continue;
            }
            cambio = Instant::now();
            match e["fase"].as_str() {
                Some("error") if e["num"] == 0 || e["num"] == num => {
                    let t = e["error"].as_str().unwrap_or("");
                    let c = ["SIN_TEXTO", "SIN_GPU", "LLENO"].into_iter().find(|c| t.contains(c)).unwrap_or("GENERAR");
                    return fallo(c, t);
                }
                Some("libre" | "hecho") if num == 0 => return Ok(e),
                Some("cargando") => avisa(json!({ "ev": "fase", "fase": "cargando" })),
                Some("generando" | "hecho") if num > 0 && e["num"] == num => {
                    let mut a = Map::from_iter([("ev".to_string(), json!("avance"))]);
                    for k in ["hecho", "total", "parte", "partes"] {
                        a.insert(k.into(), e[k].clone());
                    }
                    avisa(a.into());
                    if e["fase"] == "hecho" {
                        return Ok(e);
                    }
                }
                _ => {}
            }
            antes = e;
        }
    }
}
