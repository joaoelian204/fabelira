//! Windows abre la ventana con su tamaño aunque no quepa: en pantallas pequeñas se encoge y se centra.
use crate::Ventana;
use slint::{winit_030::WinitWindowAccessor, ComponentHandle};

/// Lo que ocupan la barra de tareas y el titulo de la ventana, y un respiro a los lados.
const BARRAS: f64 = 88.0;
const LADOS: f64 = 16.0;

/// Cuanto debe medir para caber, sin crecer nunca.
fn cabe(ventana: (f64, f64), pantalla: (f64, f64)) -> (f64, f64) {
    (ventana.0.min(pantalla.0 - LADOS), ventana.1.min(pantalla.1 - BARRAS))
}

/// Se hace en cuanto la ventana existe: antes de abrirse no se sabe en que pantalla esta.
pub fn ajustar(w: &Ventana) {
    if !cfg!(windows) {
        return; // en Linux ya lo hace el escritorio
    }
    let w = w.as_weak();
    let _ = slint::spawn_local(async move {
        let Some(w) = w.upgrade() else { return };
        let Ok(v) = w.window().winit_window().await else { return };
        let Some(pantalla) = v.current_monitor() else { return };
        let e = v.scale_factor();
        let (p, t) = (pantalla.size().to_logical::<f64>(e), v.inner_size().to_logical::<f64>(e));
        let (ancho, alto) = cabe((t.width, t.height), (p.width, p.height));
        if (ancho, alto) != (t.width, t.height) {
            let o = pantalla.position().to_logical::<f64>(e);
            w.window().set_size(slint::LogicalSize::new(ancho as f32, alto as f32));
            w.window().set_position(slint::LogicalPosition::new((o.x + (p.width - ancho) / 2.0) as f32, o.y as f32));
        }
    });
}

#[cfg(test)]
mod pruebas {
    use super::cabe;
    #[test]
    fn cabe_en_pantallas_pequenas() {
        assert_eq!(cabe((1120.0, 760.0), (1920.0, 1080.0)), (1120.0, 760.0));
        assert_eq!(cabe((1120.0, 760.0), (1366.0, 768.0)), (1120.0, 680.0));
        assert_eq!(cabe((1120.0, 760.0), (1024.0, 768.0)), (1008.0, 680.0));
    }
}
