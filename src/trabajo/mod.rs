//! Crear los audios de un guion: el encargo, empezar, cancelar y preparar la maquina.
mod pantalla;
mod sucesos;
use crate::{
    estado::{Ap, FichaVoz, Trabajo},
    guion, idioma, puente, reparto, rutas, sonido,
    tiempos::GENERANDO,
    Ventana,
};
use serde_json::{json, Map, Value};
use slint::{ComponentHandle, TimerMode};
use std::{
    fs,
    time::{Duration, Instant},
};

pub use pantalla::{pintar, revisar};
pub use sucesos::{fallo, suceso};

/// Guarda el borrador en esta computadora. Las voces elegidas a mano se guardan al elegirlas.
pub fn recordar(a: &Ap, w: &Ventana) {
    let mut ap = a.borrow_mut();
    let m = &mut ap.mem;
    m.nombre = w.get_nombre().into();
    m.guion = w.get_guion().into();
    m.completo = Some(w.get_completo());
    m.emocion = Some(w.get_emocion());
    m.subtitulos = Some(w.get_subtitulos());
    m.guardar();
    ap.sucio = false;
}

/// Lo que el motor necesita de una voz: sus grabaciones (la de siempre y las de cada emocion) y su ritmo.
pub fn ficha(v: &FichaVoz, con_emocion: bool, refs: &mut Map<String, Value>) -> Value {
    let mut trae = |nombre: String| {
        let archivo = format!("voz-{nombre}");
        let ruta = rutas::recurso("voces").join(&nombre);
        refs.insert(archivo.clone(), ruta.to_string_lossy().into());
        archivo
    };
    let (ritmo, pausa) = v.ritmo();
    let referencia = trae(format!("{}.wav", v.id));
    let tonos: Map<String, Value> = v
        .tonos
        .iter()
        .filter(|_| con_emocion)
        .map(|(t, dice)| (t.clone(), json!({ "ref": trae(format!("{}-{t}.ogg", v.id)), "texto": dice })))
        .collect();
    json!({ "ref": referencia, "texto": v.texto, "ritmo": ritmo, "pausa": pausa, "tonos": tonos })
}

fn encargo(a: &Ap, w: &Ventana, g: &reparto::Guion) -> Option<Value> {
    let ap = a.borrow();
    // si se marco algun tono a mano, tambien hacen falta las grabaciones con emocion
    let con_emocion = w.get_emocion() || g.partes.iter().flatten().any(|f| f.tono.is_some());
    let (mut voces, mut refs) = (Map::new(), Map::new());
    for p in &g.personajes {
        let v = ap.voces.iter().find(|v| Some(&v.id) == ap.reparto.get(&p.clave))?;
        voces.insert(v.id.clone(), ficha(v, con_emocion, &mut refs));
    }
    let nombre = |clave: &str| g.personajes.iter().find(|p| p.clave == clave).map_or("", |p| p.nombre.as_str());
    let (fijo, base) = (idioma::elegido(&ap.mem.idioma), idioma::principal(&w.get_guion()));
    let ancho = g.partes.len().to_string().len().max(2);
    let lista: Vec<Value> = g
        .partes
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let frases: Vec<Value> = p
                .iter()
                .flat_map(|f| idioma::frases(&f.texto, fijo, base).into_iter().map(move |x| (f, x)))
                .map(|(f, (id, t))| json!({ "texto": t, "quien": nombre(&f.quien), "voz": ap.reparto[&f.quien], "tono": f.tono, "idioma": id }))
                .collect();
            let titulo = guion::titulo(p.first().map_or("", |f| &f.texto));
            json!({ "archivo": format!("{:0ancho$} - {titulo}", i + 1), "frases": frases })
        })
        .collect();
    let mut j = json!({
        "nombre": guion::nombre_limpio(&w.get_nombre()),
        "texto": w.get_guion().as_str(),
        "estilo": reparto::estilo(&w.get_guion()),
        "emocion": w.get_emocion(),
        "voces": voces,
        "refs": refs,
        "partes": lista,
    });
    if let Some(s) = [None, Some("normales"), Some("cortos")].get(w.get_subtitulos() as usize).copied().flatten() {
        j["subtitulos"] = s.into();
    }
    if w.get_completo() && g.partes.len() > 1 {
        j["completo"] = format!("{:0ancho$} - Todo junto", 0).into();
    }
    Some(j)
}

pub fn generar(a: &Ap, w: &Ventana) {
    if a.borrow().trabajo.is_some() || !w.get_puede() || w.get_sincro() != 2 {
        return;
    }
    {
        let ap = &mut *a.borrow_mut(); // tambien en un guion corto: lo que ya sono no cambia de voz
        ap.mem.reparto.extend(ap.reparto.clone());
        ap.mem.historia = w.get_guion().into();
    }
    recordar(a, w);
    sonido::parar(a, w);
    w.set_repitiendo(-1);
    let g = reparto::leer(&w.get_guion());
    let Some(j) = encargo(a, w, &g) else { return };
    enviar(a, w, &j, g.letras(), g.partes.len());
}

/// Manda un encargo a la maquina, encendiendola si hace falta, y empieza a contar.
pub fn enviar(a: &Ap, w: &Ventana, j: &Value, letras: f64, partes: usize) {
    let ruta = rutas::datos().join("trabajo.json");
    if fs::write(&ruta, j.to_string()).is_err() {
        return fallo(a, w, "OTRO", true);
    }
    let ruta = ruta.to_string_lossy();
    let enviado = a.borrow().puente.is_some() && puente::decir(a, &format!("generar {ruta}"));
    if !enviado {
        puente::soltar(a, w);
        if !puente::abrir(a, w, &ruta) {
            return;
        }
    }
    let ya = Instant::now();
    let (fase, fase_desde) = if w.get_maquina() == 2 {
        (GENERANDO, ya)
    } else {
        a.borrow().puente.as_ref().map_or((0, ya), |p| (p.fase.min(GENERANDO), p.desde))
    };
    a.borrow_mut().trabajo = Some(Trabajo {
        inicio: ya,
        fase,
        fase_desde,
        letras,
        hecho: 0.0,
        hecho_en: ya,
        total: 0.0,
        parte: 0,
        partes: partes as i64,
        avance: 0.0,
        sin_red: false,
        cancelando: false,
        repite: false,
        espera: 0,
        pausa: false,
        frase: j.get("repetir").is_some(),
    });
    w.set_avance(0.0);
    w.set_estado(1);
    crate::estado::cerrar_pregunta(w);
    pintar(a, w);
    reloj(a, w);
}

fn reloj(a: &Ap, w: &Ventana) {
    let (a2, w2) = (a.clone(), w.as_weak());
    a.borrow().reloj.start(TimerMode::Repeated, Duration::from_secs(1), move || {
        let Some(w) = w2.upgrade() else { return };
        if a2.borrow().trabajo.is_some() {
            pintar(&a2, &w);
        } else {
            revisar(&a2, &w);
        }
    });
}

/// «Dejar todo listo»: prepara la maquina mientras se escribe, para que despues solo falte crear las voces.
pub fn preparar(a: &Ap, w: &Ventana) {
    if a.borrow().puente.is_none() && puente::abrir(a, w, "preparar") {
        revisar(a, w);
        reloj(a, w);
    }
}

pub fn cancelar(a: &Ap, w: &Ventana) {
    puente::decir(a, "cancelar");
    if let Some(t) = &mut a.borrow_mut().trabajo {
        t.cancelando = true;
    }
    crate::estado::cerrar_pregunta(w);
    pintar(a, w);
}
