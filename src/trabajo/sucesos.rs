//! Lo que va contando el puente mientras trabaja, y como termina.
use super::{pintar, revisar};
use crate::{
    cuenta,
    estado::{Ap, App},
    frases, mensajes, puente,
    sistema::notificar,
    tiempos::{self, texto, FASES, GENERANDO},
    Ventana,
};
use serde_json::Value;
use std::time::Instant;

fn cambiar_fase(a: &Ap, w: &Ventana, n: usize) {
    {
        let mut ap = a.borrow_mut();
        let App { trabajo, mem, .. } = &mut *ap;
        let Some(t) = trabajo else { return };
        if n <= t.fase {
            return;
        }
        let duro = t.fase_desde.elapsed().as_secs_f64();
        if n == t.fase + 1 && !t.pausa && duro > 0.5 {
            if t.fase != GENERANDO {
                tiempos::aprender(mem, FASES[t.fase].0, duro);
            } else if t.total > 20.0 && !t.frase {
                tiempos::aprender(mem, "tanda", duro / tiempos::tandas(t.total));
            }
        }
        t.fase = n;
        t.fase_desde = Instant::now();
        t.pausa = false;
    }
    pintar(a, w);
}

fn terminar(a: &Ap) {
    let mut ap = a.borrow_mut();
    ap.reloj.stop();
    ap.trabajo = None;
}

pub fn fallo(a: &Ap, w: &Ventana, cod: &str, apagada: bool) {
    terminar(a);
    puente::soltar(a, w);
    let (titulo, detalle) = mensajes::explicar(cod, apagada);
    crate::estado::cerrar_pregunta(w);
    w.set_fase(titulo.as_str().into());
    w.set_detalle(detalle.into());
    w.set_estado(3);
    match cod {
        "SIN_SESION" => {
            w.set_correo("".into());
            cuenta::inicio(w);
        }
        "SIN_DRIVE" => cuenta::falta_drive(a, w),
        _ => {}
    }
    revisar(a, w);
    notificar("No se pudieron crear los audios", &titulo);
}

/// Lo que va contando el puente.
pub fn suceso(a: &Ap, w: &Ventana, num: u64, v: Option<Value>) {
    if a.borrow().puente.as_ref().is_none_or(|p| p.num != num) {
        return; // de un puente que ya se solto
    }
    let Some(v) = v else {
        // termino sin despedirse: si habia algo en marcha, es un fallo
        if a.borrow().trabajo.is_some() || w.get_maquina() == 1 {
            fallo(a, w, "OTRO", false);
        } else {
            puente::soltar(a, w);
            revisar(a, w);
        }
        return;
    };
    let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let apagada = v["apagada"].as_bool().unwrap_or(true);
    match v["ev"].as_str().unwrap_or("") {
        "fase" => {
            let Some(n) = tiempos::posicion(&s("fase")) else { return };
            {
                let App { puente, mem, trabajo, .. } = &mut *a.borrow_mut();
                if let Some(p) = puente.as_mut().filter(|p| n > p.fase) {
                    if trabajo.is_none() && n == p.fase + 1 {
                        tiempos::aprender(mem, FASES[p.fase].0, p.desde.elapsed().as_secs_f64());
                    }
                    p.fase = n;
                    p.desde = Instant::now();
                }
            }
            cambiar_fase(a, w, n);
        }
        "de-nuevo" => {
            // algo fallo y se empieza solo con otra maquina
            w.set_maquina(1);
            let ya = Instant::now();
            {
                let App { puente, trabajo, .. } = &mut *a.borrow_mut();
                if let Some(p) = puente {
                    p.fase = 0;
                    p.desde = ya;
                }
                if let Some(t) = trabajo {
                    t.fase = 0;
                    t.fase_desde = ya;
                    (t.avance, t.hecho, t.total) = (0.0, 0.0, 0.0);
                    t.pausa = true;
                    t.repite = true;
                }
            }
            pintar(a, w);
        }
        "maquina" => {
            if v["lista"] == true {
                w.set_maquina(2);
                a.borrow().reloj.stop();
            } else {
                puente::soltar(a, w);
                if !apagada {
                    notificar("No pude apagar la máquina de Colab", "Se apaga sola al rato.");
                }
            }
            revisar(a, w);
        }
        "espera" => {
            if let Some(t) = &mut a.borrow_mut().trabajo {
                t.espera = v["intento"].as_i64().unwrap_or(2);
            }
            pintar(a, w);
        }
        "red" => {
            if let Some(t) = &mut a.borrow_mut().trabajo {
                t.sin_red = !v["bien"].as_bool().unwrap_or(true);
            }
            pintar(a, w);
        }
        "avance" => {
            let n = tiempos::posicion(&s("fase")).unwrap_or(GENERANDO);
            cambiar_fase(a, w, n);
            if let Some(t) = a.borrow_mut().trabajo.as_mut().filter(|_| n == GENERANDO) {
                let hecho = v["hecho"].as_f64().unwrap_or(0.0);
                if hecho != t.hecho || t.total < 1.0 {
                    t.hecho_en = Instant::now();
                }
                t.hecho = hecho;
                t.total = v["total"].as_f64().unwrap_or(1.0);
                t.parte = v["parte"].as_i64().unwrap_or(0);
                t.partes = v["partes"].as_i64().unwrap_or(0);
            }
        }
        "apagando" => {
            if let Some(t) = &mut a.borrow_mut().trabajo {
                t.cancelando = true;
            }
            crate::estado::cerrar_pregunta(w);
            pintar(a, w);
        }
        "cancelado" => {
            let habia = a.borrow().trabajo.is_some();
            terminar(a);
            puente::soltar(a, w);
            crate::estado::cerrar_pregunta(w);
            if habia {
                w.set_estado(0);
            }
            revisar(a, w);
            if !apagada {
                notificar("No pude apagar la máquina de Colab", "Se apaga sola al rato.");
            }
        }
        "error" => fallo(a, w, &s("cod"), apagada),
        "listo" => listo(a, w, &v),
        "frases" => frases::llegaron(a, w),
        _ => {}
    }
}

fn listo(a: &Ap, w: &Ventana, v: &Value) {
    let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let mut archivos = v["archivos"].as_array().cloned().unwrap_or_default();
    archivos.retain(|x| x["nombre"].as_str().is_some_and(|n| n.ends_with(".wav"))); // los subtitulos no se cuentan
    let repetida = v["repetida"] == true;
    let van = {
        let mut ap = a.borrow_mut();
        let App { trabajo, mem, .. } = &mut *ap;
        let Some(t) = trabajo else { return };
        if FASES[t.fase].0 == "guardando" {
            tiempos::aprender(mem, "guardando", t.fase_desde.elapsed().as_secs_f64());
        }
        if !s("raiz").is_empty() {
            mem.raiz = s("raiz");
        }
        mem.guardar();
        t.inicio.elapsed().as_secs_f64()
    };
    terminar(a);
    // los que no quedaron clavados al texto se dicen, para que se escuchen antes de usarlos
    let dudosos: Vec<String> = archivos
        .iter()
        .filter(|x| x["fid"].as_f64().unwrap_or(1.0) < 0.9)
        .map(|x| x["nombre"].as_str().unwrap_or("").split(" - ").next().unwrap_or("").to_string())
        .collect();
    let aviso = if dudosos.is_empty() {
        String::new()
    } else {
        format!("Escucha con atención el audio {}: puede haber dicho mal alguna palabra", dudosos.join(", "))
    };
    let cuantos = if archivos.len() == 1 { "1 audio".into() } else { format!("{} audios", archivos.len()) };
    w.set_fase(if repetida {
        "Frase repetida: tus audios ya la llevan".into()
    } else {
        format!("¡Listo! {cuantos} en «{}»", s("carpeta")).into()
    });
    w.set_detalle(format!("Creados en {}", texto(van)).into());
    w.set_enlace(s("enlace").into());
    w.set_aviso_listo(aviso.into());
    w.set_copiado(false);
    w.set_hay_raiz(!a.borrow().mem.raiz.is_empty());
    crate::estado::cerrar_pregunta(w);
    w.set_estado(2);
    notificar(
        if repetida { "Tu frase está lista" } else { "Tus audios están listos" },
        &format!("Están en tu Drive, en la carpeta «{}»", s("carpeta")),
    );
}
