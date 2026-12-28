//! Lo que se ve de un trabajo: que falta para generar, avance y tiempos.
use crate::{
    estado::{Ap, App},
    guion, idioma, reparto,
    tiempos::{self, aproximado, texto, FASES, GENERANDO},
    Personaje, Renglon, Ventana,
};
use slint::Model;

/// Letras a partir de las que las voces dejan de moverse mientras se escribe.
const FIJAS: f64 = 300.0;

/// El color de cada personaje, por orden de aparicion: los mismos que en el movil.
const COLORES: [&str; 6] = ["#ffc56b", "#ff9ab8", "#8fc7ff", "#8be0b4", "#c9a6ff", "#ffae94"];

/// Quien habla en el guion y con que voz. Se rehace con cada cambio del texto.
fn mostrar_reparto(a: &Ap, w: &Ventana, g: &reparto::Guion) {
    let texto = w.get_guion();
    let estilo = reparto::estilo(&texto);
    let mut ap = a.borrow_mut();
    if !reparto::misma_historia(&ap.mem.historia, &texto) {
        ap.mem.otra_historia();
    }
    let r = reparto::repartir(g, estilo, &ap.voces, &ap.mem.reparto, &ap.mem.mujeres, ap.mem.semilla);
    // con un parrafo ya se sabe de que va: desde aqui cada personaje se queda con su voz
    if g.letras() >= FIJAS && reparto::se_puede_comparar(&texto) {
        ap.mem.reparto.extend(r.clone());
        ap.mem.historia = texto.to_string();
    }
    if !g.personajes.iter().any(|p| p.clave == ap.activo) {
        ap.activo = g.personajes.first().map_or(reparto::NARRADOR, |p| &p.clave).into();
    }
    let filas: Vec<Personaje> = g
        .personajes
        .iter()
        .zip(COLORES.iter().cycle())
        .map(|(p, tono)| {
            let v = ap.voces.iter().find(|v| Some(&v.id) == r.get(&p.clave));
            Personaje {
                clave: p.clave.as_str().into(),
                nombre: p.nombre.as_str().into(),
                voz: v.map_or("", |v| &v.nombre).into(),
                id: v.map_or("", |v| &v.id).into(),
                tono: crate::color(tono),
                genero: match ap.mem.mujeres.get(&p.clave).copied().or(p.mujer) {
                    None if p.clave == reparto::NARRADOR => 0,
                    None => 3 + i32::from(v.is_some_and(|v| !v.mujer)),
                    Some(true) => 1,
                    Some(false) => 2,
                },
            }
        })
        .collect();
    // sin guion todavia, se ve la voz que se uso la ultima vez
    let elegida = r.get(&ap.activo).or_else(|| ap.mem.reparto.get(reparto::NARRADOR)).cloned().unwrap_or_default();
    w.set_elegida(elegida.into());
    w.set_activo(ap.activo.as_str().into());
    w.set_tipo(if g.personajes.is_empty() { "" } else { estilo }.into());
    ap.reparto = r;
    drop(ap);
    // solo si cambio: rehacer la lista en cada tecla la haria parpadear
    if cambio(&w.get_personajes(), &filas) {
        w.set_personajes(crate::modelo(filas));
    }
}
fn cambio<T: PartialEq + Clone + 'static>(antes: &slint::ModelRc<T>, ahora: &[T]) -> bool {
    antes.row_count() != ahora.len() || antes.iter().zip(ahora).any(|(x, y)| x != *y)
}

/// El guion como lo entiende el programa: por partes, y cada frase con quien la dice. En rojo, lo que no se sabe leer.
fn renglones(g: &reparto::Guion, raros: &[&str]) -> Vec<Renglon> {
    let mut r = Vec::new();
    for (i, parte) in g.partes.iter().enumerate() {
        r.push(Renglon { parte: i as i32 + 1, ..Default::default() });
        for f in parte {
            let n = g.personajes.iter().position(|p| p.clave == f.quien).unwrap_or(0);
            let tono = f.tono.filter(|t| *t != "normal").map(|t| if t == "timido" { ", tímido".into() } else { format!(", {t}") });
            r.push(Renglon {
                parte: 0,
                quien: format!("{}{}", g.personajes.get(n).map_or("", |p| &p.nombre), tono.unwrap_or_default()).into(),
                tono: crate::color(COLORES[n % COLORES.len()]),
                raro: raros.iter().any(|x| f.texto.contains(x) || x.contains(f.texto.as_str())),
                texto: f.texto.as_str().into(),
            });
        }
    }
    r
}

/// En que idioma esta el guion y que trozo no se sabe leer. Solo se mira cuando cambia el texto o la eleccion.
fn mostrar_idiomas(a: &Ap, w: &Ventana, g: &reparto::Guion) {
    let texto = w.get_guion();
    let visto = format!("{}{texto}", w.get_idioma());
    if std::mem::replace(&mut a.borrow_mut().visto, visto.clone()) == visto {
        return;
    }
    let ahora = idioma::principal(&texto);
    if w.get_idioma() != 0 {
        let mem = &mut a.borrow_mut().mem;
        if idioma::olvidado(&mem.idioma, &mem.idioma_visto, &texto) {
            mem.idioma.clear();
            w.set_idioma(0);
        } else if ahora == mem.idioma {
            mem.idioma_visto = ahora.into();
        }
    }
    let auto = w.get_idioma() == 0;
    w.set_idioma_visto(if auto && !g.partes.is_empty() { idioma::titulo(idioma::nombre(ahora)) } else { String::new() }.into());
    let raros = if auto { idioma::extranos(&texto) } else { vec![] };
    let (trozo, cual) = raros.first().map_or((0..0, ""), |(r, c)| (r.clone(), idioma::nombre(c)));
    w.set_raro(texto[trozo.clone()].split_whitespace().collect::<Vec<_>>().join(" ").into());
    w.set_raro_idioma(cual.into());
    w.set_raros(raros.len() as i32);
    w.set_raro_desde(trozo.start as i32);
    w.set_raro_hasta(trozo.end as i32);
    let raros: Vec<&str> = raros.iter().map(|(r, _)| texto[r.clone()].trim()).filter(|x| !x.is_empty()).collect();
    let filas = renglones(g, &raros);
    if cambio(&w.get_renglones(), &filas) {
        w.set_renglones(crate::modelo(filas));
    }
}

/// Tras cada cambio: que falta para poder generar, cuantos audios saldran y cuanto tardaran.
pub fn revisar(a: &Ap, w: &Ventana) {
    let g = reparto::leer(&w.get_guion());
    mostrar_reparto(a, w, &g);
    mostrar_idiomas(a, w, &g);
    let ap = a.borrow();
    let partes = &g.partes;
    let letras = g.letras();
    let duracion = format!("≈ {}", texto(letras / 15.0));
    let voces = if g.personajes.len() > 1 { format!(" · {} voces", g.personajes.len()) } else { String::new() };
    w.set_cuenta(match partes.len() {
        0 => "".into(),
        1 => format!("1 audio{voces} · {duracion}").into(),
        n => format!("{n} audios{voces} · {duracion}").into(),
    });
    let nombre = guion::nombre_limpio(&w.get_nombre());
    let voz = ap.voces.iter().find(|v| v.id == w.get_elegida().as_str());
    w.set_voz_puesta(voz.map(|v| v.nombre.as_str()).unwrap_or_default().into());
    let (nota, avance) = match w.get_maquina() {
        1 => {
            let (falta, van) = ap.puente.as_ref().map_or((0.0, 0.0), |p| {
                let aqui = p.desde.elapsed().as_secs_f64();
                let falta = (tiempos::encender(&ap.mem, p.fase) - aqui).max(5.0);
                (falta, tiempos::encender(&ap.mem, 0) - tiempos::encender(&ap.mem, p.fase) + aqui)
            });
            (format!("Preparando la máquina en Colab · faltan unos {}", aproximado(falta)), van / (van + falta))
        }
        2 => ("Máquina lista: solo falta crear las voces · se apaga sola a los 12 min sin uso".into(), 1.0),
        _ => (String::new(), 0.0),
    };
    w.set_nota_maquina(nota.into());
    w.set_avance_maquina(avance as f32);
    let falta = if ap.voces.is_empty() {
        "Faltan las voces. Vuelve a descargar el programa."
    } else if partes.is_empty() {
        "Escribe tu guion o abre un TXT para empezar"
    } else if nombre.is_empty() {
        "Ponle un nombre al proyecto: así se llamará su carpeta en Drive"
    } else if voz.is_none() {
        "Elige una voz: escúchala y pulsa «Usar»"
    } else {
        ""
    };
    w.set_puede(falta.is_empty());
    if !falta.is_empty() {
        w.set_nota(falta.into());
        return;
    }
    let tarda = if w.get_maquina() == 2 {
        tiempos::crear(&ap.mem, letras) + tiempos::normal(&ap.mem, "guardando")
    } else {
        tiempos::total(&ap.mem, letras)
    };
    w.set_nota(match g.personajes.len() {
        1 => format!("Todo listo para narrar con {}", voz.map_or("", |v| &v.nombre)).into(),
        n => format!("Todo listo: {n} personajes, cada uno con su voz").into(),
    });
    w.set_nota_tiempo(format!("≈ {}", aproximado(tarda)).into());
    w.set_nota_destino(format!("Fabelira / {nombre}").into());
}

/// Una vez por segundo mientras trabaja: textos, avance y tiempo que falta.
pub fn pintar(a: &Ap, w: &Ventana) {
    let mut ap = a.borrow_mut();
    let App { trabajo, mem, .. } = &mut *ap;
    let Some(t) = trabajo else { return };
    let van = t.inicio.elapsed().as_secs_f64();
    let aqui = t.fase_desde.elapsed().as_secs_f64();
    let fase = FASES[t.fase].0;
    let crear = tiempos::crear(mem, t.letras);
    let mut falta = if t.fase != GENERANDO {
        let n = tiempos::normal(mem, fase);
        (n - aqui).max(n * 0.08).max(2.0)
    } else if t.hecho > 0.0 {
        // con alguna tanda hecha se sabe el ritmo real; antes, lo aprendido de otras veces
        let ritmo = (t.hecho_en - t.fase_desde).as_secs_f64() / t.hecho;
        (ritmo * (t.total - t.hecho) - t.hecho_en.elapsed().as_secs_f64()).max(3.0)
    } else {
        (crear - aqui).max(crear * 0.08)
    };
    for (n, _) in &FASES[t.fase + 1..] {
        falta += if *n == "generando" { crear } else { tiempos::normal(mem, n) };
    }
    t.avance = t.avance.max(((van / (van + falta)) as f32).min(0.99));

    let buscando = t.fase == 0 && t.espera > 0;
    let (titulo, detalle) = match fase {
        "maquina" => ("Buscando una máquina en Google Colab", "Suele tardar unos segundos".to_string()),
        "instalando" => ("Preparando la máquina", "Todo se instala en Colab, nada en tu computadora".into()),
        "modelos" => ("Trayendo las voces", "Se descargan en Colab, no en tu computadora".into()),
        "cargando" => ("Calentando la voz", "Ya casi empieza a hablar".into()),
        "generando" if t.frase => ("Repitiendo la frase", "Cuatro tomas nuevas, se queda la mejor".into()),
        "generando" if t.partes > 1 => {
            ("Creando tus audios", format!("Audio {} de {} · dos tomas por frase, se queda la mejor", t.parte.max(1), t.partes))
        }
        "generando" => ("Creando tu audio", "Dos tomas por frase, se queda la mejor".into()),
        _ => ("Guardando en tu Drive", "Comprobando que cada audio llegó completo".into()),
    };
    let detalle = if t.sin_red {
        "Sin conexión. Tus audios se siguen creando; sigo en cuanto vuelva internet".into()
    } else if buscando {
        format!("Google no tiene máquinas gratis ahora mismo. Sigo buscando, intento {}", t.espera)
    } else if t.repite {
        "Colab falló y empecé de nuevo con otra máquina. No tienes que hacer nada".into()
    } else {
        detalle
    };
    let faltan = if t.sin_red {
        "Esperando internet".into()
    } else if buscando {
        "Esperando a Google".into()
    } else if falta < 8.0 {
        "Casi listo".into()
    } else {
        format!("Faltan unos {}", aproximado(falta))
    };
    if t.cancelando {
        w.set_fase("Cancelando".into());
        w.set_detalle("Apagando la máquina de Colab".into());
        w.set_faltan("".into());
    } else {
        w.set_fase(titulo.into());
        w.set_detalle(detalle.into());
        w.set_faltan(faltan.into());
    }
    w.set_llevas(texto(van).into());
    w.set_etapa(tiempos::etapa(t.fase));
    w.set_avance(t.avance);
}
