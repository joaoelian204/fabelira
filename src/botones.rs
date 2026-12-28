//! Une cada boton de la ventana con lo que hace.
use crate::{actualizar, cuenta, editor, estado::Ap, frases, puente, sistema, sonido, trabajo, Ventana};
use slint::{CloseRequestResponse, ComponentHandle};

const ACTIVAR_DRIVE: &str = "https://console.cloud.google.com/flows/enableapi?apiid=drive.googleapis.com";

pub fn conectar(a: &Ap, w: &Ventana) {
    macro_rules! al {
        ($boton:ident, |$a:ident, $w:ident $(, $p:ident)*| $hacer:expr) => {{
            let (a2, w2) = (a.clone(), w.as_weak());
            w.$boton(move |$($p),*| {
                let $a = &a2;
                if let Some(v) = w2.upgrade() { let $w = &v; $hacer; }
            });
        }};
    }
    al!(on_cambio, |a, w| {
        editor::rutas_pegadas(w);
        trabajo::revisar(a, w);
        a.borrow_mut().sucio = true;
    });
    al!(on_vaciar, |a, w| {
        w.set_guion("".into());
        w.set_nombre("".into());
        a.borrow_mut().mem.otra_historia();
        trabajo::revisar(a, w);
        trabajo::recordar(a, w);
    });
    al!(on_abrir_txt, |_a, _w| editor::abrir_txt());
    al!(on_oir, |a, w, id| sonido::oir(a, w, &id));
    al!(on_elegir_idioma, |a, w, n| {
        let mem = &mut a.borrow_mut().mem;
        mem.idioma = crate::idioma::IDIOMAS.get(n as usize - 1).map_or("", |(c, _)| c).into();
        mem.idioma_visto = crate::idioma::principal(&w.get_guion()).into();
        w.set_idioma(n);
        trabajo::revisar(a, w);
        trabajo::recordar(a, w);
    });
    al!(on_elegir_idioma_voces, |a, w, n| {
        a.borrow_mut().mem.idioma_voces = crate::idioma::IDIOMAS[n as usize].0.into();
        w.set_idioma_voces(n);
        sonido::parar(a, w);
        trabajo::recordar(a, w);
    });
    al!(on_elegir_voz, |a, w, id| {
        {
            let ap = &mut *a.borrow_mut();
            let quien = if ap.activo.is_empty() { crate::reparto::NARRADOR.into() } else { ap.activo.clone() };
            let puestas = ap.reparto.clone(); // cambiar la voz de uno no mueve la de los demas
            ap.mem.reparto.extend(puestas);
            ap.mem.reparto.insert(quien, id.into());
            ap.sucio = true;
        }
        trabajo::revisar(a, w);
    });
    al!(on_elegir_personaje, |a, w, clave| {
        a.borrow_mut().activo = clave.into();
        trabajo::revisar(a, w);
    });
    al!(on_cambiar_genero, |a, w, clave, mujer| {
        {
            let ap = &mut *a.borrow_mut();
            ap.mem.mujeres.insert(clave.to_string(), mujer);
            let puestas = ap.reparto.clone();
            ap.mem.reparto.extend(puestas);
            ap.mem.reparto.remove(clave.as_str()); // la voz de antes ya no le va
            ap.activo = clave.into();
            ap.sucio = true;
        }
        trabajo::revisar(a, w);
    });
    al!(on_oir_frase, |a, w, n| frases::oir(a, w, n));
    al!(on_repetir, |a, w, n, texto, tono| frases::repetir(a, w, n, &texto, &tono));

    al!(on_encender, |a, w| trabajo::preparar(a, w));
    al!(on_apagar, |a, w| if puente::decir(a, "apagar") {
        w.set_maquina(0);
        trabajo::revisar(a, w);
    });
    al!(on_generar, |a, w| trabajo::generar(a, w));
    al!(on_cancelar, |a, w| trabajo::cancelar(a, w));
    al!(on_otro, |a, w| {
        w.set_estado(0);
        trabajo::revisar(a, w);
    });
    al!(on_abrir_enlace, |_a, w| sistema::abrir(&w.get_enlace()));
    al!(on_abrir_raiz, |a, _w| sistema::abrir(&a.borrow().mem.raiz));

    al!(on_entrar, |a, w| cuenta::entrar(a, w));
    al!(on_entrar_abrir, |a, _w| sistema::abrir(&a.borrow().pagina));
    al!(on_entrar_cancelar, |a, w| cuenta::cancelar_entrada(a, w));
    al!(on_cambiar_cuenta, |a, w| cuenta::cambiar(a, w));
    al!(on_olvidar_cuenta, |a, w| cuenta::olvidar(a, w));
    al!(on_volver_cuenta, |a, w| {
        w.set_sincro(2);
        cuenta::mirar(a, w);
    });
    al!(on_activar_drive, |_a, w| sistema::abrir(&format!("{ACTIVAR_DRIVE}&authuser={}", w.get_correo())));
    al!(on_actualizar, |a, w| actualizar::instalar(a, w));
    al!(on_actualizar_cancelar, |a, w| actualizar::cancelar(a, w));
    al!(on_reiniciar, |a, w| {
        a.borrow_mut().reiniciar = true;
        let _ = w.hide();
    });
    al!(on_salir, |a, w| {
        trabajo::cancelar(a, w);
        let _ = w.hide();
    });
    let (a2, w2) = (a.clone(), w.as_weak());
    w.window().on_close_requested(move || match w2.upgrade() {
        Some(w) if a2.borrow().trabajo.is_some() => {
            w.set_capa(3);
            CloseRequestResponse::KeepWindowShown
        }
        _ => CloseRequestResponse::HideWindow,
    });
}
