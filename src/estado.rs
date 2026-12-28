//! El estado vivo de la aplicacion y como llegar a el desde otros hilos.
use crate::{memoria::Memoria, Ventana};
use serde::Deserialize;
use slint::{Timer, Weak};
use std::{
    cell::RefCell,
    collections::HashMap,
    process::{Child, ChildStdin},
    rc::Rc,
    time::Instant,
};

#[derive(Deserialize)]
pub struct FichaVoz {
    pub id: String,
    pub nombre: String,
    pub detalle: String,
    pub estilo: String,
    pub mujer: bool,
    /// Como es: «mayor fuerte». Ayuda a darle un personaje que se le parezca.
    #[serde(default)]
    pub rasgos: String,
    pub tono: String,
    /// Lo que dice el audio de referencia: ayuda al motor a copiar la voz.
    #[serde(default)]
    pub texto: String,
    /// La misma voz grabada con cada emocion: que dice en cada grabacion.
    #[serde(default)]
    pub tonos: HashMap<String, String>,
}
impl FichaVoz {
    /// Letras por segundo y pausa mas larga (en segundos) que le van bien a cada estilo.
    pub fn ritmo(&self) -> (f64, f64) {
        match self.estilo.as_str() {
            "Terror" => (13.0, 0.7),
            "Drama" | "Tráiler" => (13.5, 0.6),
            "Redes" => (16.0, 0.42),
            _ => (15.0, 0.42),
        }
    }
}

/// Una frase ya grabada del ultimo guion, que se puede repetir sola.
#[derive(Deserialize, Clone)]
pub struct Frase {
    pub parte: usize,
    pub dice: String,
    pub quien: String,
    pub tono: Option<String>,
    #[serde(default)]
    pub idioma: String,
    #[serde(default)]
    pub fid: Option<f64>,
}

/// Un guion que se esta convirtiendo en audios.
pub struct Trabajo {
    pub inicio: Instant,
    pub fase: usize,
    pub fase_desde: Instant,
    pub letras: f64,
    pub hecho: f64,
    pub hecho_en: Instant,
    pub total: f64,
    pub parte: i64,
    pub partes: i64,
    pub avance: f32,
    pub sin_red: bool,
    pub cancelando: bool,
    pub repite: bool,
    pub espera: i64,
    pub pausa: bool,
    /// Solo se repite una frase: tarda distinto, no se aprende de ella.
    pub frase: bool,
}

/// El programa que habla con Colab. Vive mientras la maquina esta encendida.
pub struct Puente {
    pub hijo: Child,
    pub entrada: Option<ChildStdin>,
    pub num: u64,
    pub fase: usize,
    pub desde: Instant,
}

pub struct App {
    pub voces: Vec<FichaVoz>,
    pub mem: Memoria,
    /// Hay cambios en el borrador sin guardar.
    pub sucio: bool,
    /// El personaje al que se le esta eligiendo voz.
    /// El guion al que ya se le miraron los idiomas.
    pub visto: String,
    pub activo: String,
    /// La voz que tiene ahora cada personaje.
    pub reparto: HashMap<String, String>,
    pub frases: Vec<Frase>,
    pub trabajo: Option<Trabajo>,
    pub puente: Option<Puente>,
    pub num: u64,
    pub sonido: Option<Child>,
    /// Inicio de sesion en marcha; al soltarlo se cancela.
    pub conectar: Option<ChildStdin>,
    pub pagina: String,
    pub num_cuenta: u64,
    /// Descarga de una version nueva en marcha; al soltarla se cancela.
    pub descarga: Option<ChildStdin>,
    pub num_descarga: u64,
    pub reiniciar: bool,
    pub reloj: Timer,
}
pub type Ap = Rc<RefCell<App>>;

thread_local! { static APP: RefCell<Option<(Ap, Weak<Ventana>)>> = const { RefCell::new(None) }; }

pub fn registrar(a: &Ap, w: Weak<Ventana>) {
    APP.with(|x| *x.borrow_mut() = Some((a.clone(), w)));
}
/// Ejecuta algo en el hilo de la ventana.
pub fn en_ui(f: impl FnOnce(&Ap, &Ventana) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some((a, w)) = APP.with(|x| x.borrow().clone()) {
            if let Some(w) = w.upgrade() {
                f(&a, &w);
            }
        }
    });
}
/// Quita la pregunta que ya no viene al caso. Los terminos (6) y la actualizacion (7) los cierra solo la persona.
pub fn cerrar_pregunta(w: &Ventana) {
    if w.get_capa() < 6 {
        w.set_capa(0);
    }
}
