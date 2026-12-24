//! Lo que se recuerda entre una vez y otra, en un solo archivo local.
use crate::rutas::datos;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs};

/// Cambia cuando cambia el motor de voz: los tiempos aprendidos con el anterior ya no sirven.
const MOTOR: u32 = 4;

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Memoria {
    pub nombre: String,
    pub guion: String,
    pub voz: String,
    pub completo: Option<bool>,
    /// Voces elegidas a mano para cada personaje; a los demas se las pone el programa.
    pub reparto: HashMap<String, String>,
    /// Si es mujer, cuando se corrigio a mano.
    pub mujeres: HashMap<String, bool>,
    pub emocion: Option<bool>,
    /// 0 sin subtitulos, 1 normales, 2 cortos.
    pub subtitulos: Option<i32>,
    /// Direccion de la carpeta principal en Drive.
    pub raiz: String,
    pub correo: String,
    /// La cuenta que creo las ultimas frases: solo con ella se pueden repetir.
    pub correo_frases: String,
    motor: u32,
    pub tiempos: HashMap<String, f64>,
}

impl Memoria {
    pub fn leer() -> Self {
        let mut m: Self = fs::read(datos().join("memoria.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        if m.motor != MOTOR {
            m.motor = MOTOR;
            m.tiempos.clear();
        }
        if !m.voz.is_empty() {
            let voz = std::mem::take(&mut m.voz); // hasta la 1.1 habia una sola voz para todo
            m.reparto.entry(crate::reparto::NARRADOR.into()).or_insert(voz);
        }
        m
    }
    pub fn guardar(&self) {
        let ruta = datos().join("memoria.json");
        let nueva = ruta.with_extension("tmp");
        if let Ok(j) = serde_json::to_vec(self) {
            if fs::write(&nueva, j).is_ok() {
                let _ = fs::rename(&nueva, &ruta);
            }
        }
    }
}
