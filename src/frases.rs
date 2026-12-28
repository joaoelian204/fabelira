//! Las frases del ultimo guion: escucharlas sueltas y repetir solo la que no gusto.
use crate::{
    estado::{Ap, Frase},
    idioma, modelo, rutas, sonido, trabajo, FrasePuesta, Ventana,
};
use serde_json::{json, Map, Value};
use std::{fs, path::PathBuf};

fn carpeta() -> PathBuf {
    rutas::datos().join("ultimo")
}
fn leer() -> Option<Value> {
    serde_json::from_slice(&fs::read(carpeta().join("ultimo.json")).ok()?).ok()
}
pub fn cargar(a: &Ap, w: &Ventana) {
    let suyas = a.borrow().mem.correo == a.borrow().mem.correo_frases;
    let u = leer().filter(|_| suyas).unwrap_or_default();
    let frases: Vec<Frase> = serde_json::from_value(u["frases"].clone()).unwrap_or_default();
    w.set_frases_de(u["carpeta"]["nombre"].as_str().unwrap_or("").into());
    w.set_frases(modelo(
        frases
            .iter()
            .map(|f| FrasePuesta {
                parte: f.parte as i32 + 1,
                dice: f.dice.as_str().into(),
                quien: f.quien.as_str().into(),
                tono: f.tono.as_deref().unwrap_or("normal").into(),
                dudosa: f.fid.unwrap_or(1.0) < 0.9,
            })
            .collect(),
    ));
    a.borrow_mut().frases = frases;
}
/// Ya estan en esta computadora. Si se repitio una, se vuelve a la lista para escucharla.
pub fn llegaron(a: &Ap, w: &Ventana) {
    {
        let mem = &mut a.borrow_mut().mem;
        mem.correo_frases = mem.correo.clone();
        mem.guardar();
    }
    cargar(a, w);
    if w.get_repitiendo() >= 0 && w.get_estado() == 2 && w.get_capa() == 0 {
        w.set_capa(8);
    }
}
pub fn borrar(a: &Ap, w: &Ventana) {
    let _ = fs::remove_dir_all(carpeta());
    cargar(a, w);
}
pub fn oir(a: &Ap, w: &Ventana, n: i32) {
    sonido::tocar(a, w, &format!("frase-{n}"), &carpeta().join(format!("{n:04}.wav")));
}
pub fn repetir(a: &Ap, w: &Ventana, n: i32, texto: &str, tono: &str) {
    if a.borrow().trabajo.is_some() || w.get_sincro() != 2 {
        return;
    }
    let (Some(u), Some(f)) = (leer(), a.borrow().frases.get(n as usize).cloned()) else { return };
    sonido::parar(a, w);
    let e = &u["encargo"];
    let (mut voces, mut refs) = (Map::new(), Map::new());
    for id in e["voces"].as_object().into_iter().flat_map(|v| v.keys()) {
        let ap = a.borrow();
        let Some(v) = ap.voces.iter().find(|v| v.id == *id) else { return };
        voces.insert(id.clone(), trabajo::ficha(v, true, &mut refs));
    }
    let texto = if texto.trim().is_empty() { &f.dice } else { texto.trim() };
    let j = json!({
        "carpeta": u["carpeta"], "voces": voces, "refs": refs, "partes": e["partes"],
        "completo": e["completo"], "subtitulos": e["subtitulos"],
        "repetir": { "n": n, "parte": f.parte, "texto": texto, "tono": tono, "idioma": idioma::sola(texto, &f.idioma) },
    });
    w.set_repitiendo(n);
    trabajo::enviar(a, w, &j, texto.chars().count() as f64, 1);
}
