//! Fabelira: ventana ligera que manda guiones a Google Colab y deja los audios en Google Drive.
//! En esta computadora solo corre la ventana: ni modelos de voz ni procesado de audio.
#![deny(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")] // sin consola negra detras
slint::include_modules!();
mod actualizar;
mod botones;
mod cuenta;
mod editor;
mod estado;
mod frases;
mod guion;
mod idioma;
#[cfg(not(windows))]
mod integracion;
mod memoria;
mod mensajes;
mod puente;
mod reparto;
mod rutas;
mod sistema;
mod sonido;
mod tamano;
mod terminos;
mod tiempos;
mod trabajo;

use estado::{Ap, App, FichaVoz};
use memoria::Memoria;
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::{cell::RefCell, fs, rc::Rc, time::Duration};

fn color(s: &str) -> slint::Color {
    let n = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0xffb65c);
    slint::Color::from_rgb_u8((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
fn modelo<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(v)))
}

/// Una sola ventana a la vez: dos se pelearian por la misma maquina de Colab.
/// Si se acaba de cerrar, puede que la anterior aun este apagando la suya: se le da un momento.
fn cerrojo() -> std::io::Result<Option<fs::File>> {
    let f = fs::File::create(rutas::datos().join("abierta.lock"))?;
    for _ in 0..40 {
        if f.try_lock().is_ok() {
            return Ok(Some(f));
        }
        if !rutas::datos().join("cerrando").exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Ok(None)
}

fn llenar(w: &Ventana, voces: &[FichaVoz], mem: &Memoria) {
    let ficha = |v: &FichaVoz| Voz {
        id: v.id.as_str().into(),
        nombre: v.nombre.as_str().into(),
        detalle: v.detalle.as_str().into(),
        estilo: v.estilo.as_str().into(),
        mujer: v.mujer,
        tono: color(&v.tono),
    };
    w.set_voces(modelo(voces.iter().map(ficha).collect()));
    let mut estilos: Vec<SharedString> = Vec::new();
    for v in voces {
        if !estilos.iter().any(|e| e.as_str() == v.estilo) {
            estilos.push(v.estilo.as_str().into());
        }
    }
    w.set_estilos(modelo(estilos));
    w.set_nombre(mem.nombre.as_str().into());
    w.set_guion(mem.guion.as_str().into());
    w.set_completo(mem.completo.unwrap_or(true));
    w.set_emocion(mem.emocion.unwrap_or(true));
    w.set_subtitulos(mem.subtitulos.unwrap_or(1));
    let cual = |c: &str| idioma::IDIOMAS.iter().position(|(x, _)| *x == c);
    let idiomas: Vec<SharedString> = idioma::IDIOMAS.iter().map(|(_, n)| idioma::titulo(n).into()).collect();
    w.set_idiomas_guion(modelo(std::iter::once("Automático".into()).chain(idiomas.iter().cloned()).collect()));
    w.set_idiomas(modelo(idiomas));
    w.set_idioma(cual(&mem.idioma).map_or(0, |i| i as i32 + 1));
    w.set_idioma_voces(cual(&mem.idioma_voces).unwrap_or(0) as i32);
    w.set_hay_raiz(!mem.raiz.is_empty());
    w.set_correo(mem.correo.as_str().into());
    w.set_sincro(if mem.correo.is_empty() { 0 } else { 2 });
    w.set_version(env!("CARGO_PKG_VERSION").into());
    w.set_terminos(modelo(terminos::apartados()));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("Fabelira {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    fs::create_dir_all(rutas::datos())?;
    let Some(cerrojo) = cerrojo()? else {
        sistema::notificar("Fabelira ya está abierto", "Búscalo en la barra de tareas.");
        return Ok(());
    };
    let cerrando = rutas::datos().join("cerrando");
    let _ = fs::remove_file(&cerrando);

    #[cfg(not(windows))] // en Windows, los accesos directos los pone el instalador
    integracion::registrar();

    let voces: Vec<FichaVoz> =
        fs::read(rutas::recurso("voces.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let mem = Memoria::leer();
    let w = Ventana::new()?;
    if let Err(e) = slint::set_xdg_app_id("fabelira") {
        eprintln!("icono: {e}");
    }
    llenar(&w, &voces, &mem);
    let a: Ap = Rc::new(RefCell::new(App {
        voces,
        mem,
        sucio: false,
        visto: String::new(),
        activo: String::new(),
        reparto: Default::default(),
        frases: Vec::new(),
        trabajo: None,
        puente: None,
        num: 0,
        sonido: None,
        conectar: None,
        pagina: String::new(),
        num_cuenta: 0,
        descarga: None,
        num_descarga: 0,
        reiniciar: false,
        reloj: Timer::default(),
    }));
    estado::registrar(&a, w.as_weak());
    botones::conectar(&a, &w);
    trabajo::revisar(&a, &w);
    frases::cargar(&a, &w);

    // El borrador se guarda solo, como mucho cada 5 segundos y solo si cambio.
    let borrador = Timer::default();
    let (a2, w2) = (a.clone(), w.as_weak());
    borrador.start(TimerMode::Repeated, Duration::from_secs(5), move || {
        if a2.borrow().sucio {
            if let Some(w) = w2.upgrade() {
                trabajo::recordar(&a2, &w);
            }
        }
    });
    // Mira si la cuenta sigue conectada y apaga una maquina que hubiera quedado de un cierre brusco.
    cuenta::mirar(&a, &w);
    actualizar::buscar();
    tamano::ajustar(&w);
    w.run()?;

    let _ = fs::write(&cerrando, "");
    trabajo::recordar(&a, &w);
    sonido::parar(&a, &w);
    let puente = a.borrow_mut().puente.take();
    if let Some(mut p) = puente {
        drop(p.entrada.take());
        let _ = p.hijo.wait(); // espera a que la maquina quede apagada
    }
    let _ = fs::remove_file(&cerrando);
    drop(cerrojo);
    actualizar::terminar(&w, a.borrow().reiniciar);
    Ok(())
}
