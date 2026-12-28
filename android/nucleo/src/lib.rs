//! El cerebro de Fabelira para el móvil. No sabe nada de pantallas: recibe un encargo y va contando cómo va.

pub mod colab;
pub mod drive;
pub mod encargo;
pub mod red;
pub mod trabajo;

/// Leer el guion y repartir las voces es lo mismo que en el escritorio: son sus mismos archivos.
#[allow(dead_code)]
#[path = "../../../src/guion.rs"]
pub mod guion;
#[allow(dead_code)]
#[path = "../../../src/idioma.rs"]
pub mod idioma;
#[allow(dead_code)]
#[path = "../../../src/reparto.rs"]
pub mod reparto;
pub mod estado {
    pub use crate::encargo::FichaVoz;
}

#[cfg(target_os = "android")]
mod android;
