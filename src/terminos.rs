//! Los terminos y condiciones: se leen de TERMINOS.md, para que la ventana y el repositorio digan lo mismo.
use crate::Apartado;

const TEXTO: &str = include_str!("../TERMINOS.md");

pub fn apartados() -> Vec<Apartado> {
    let partir = |t: &str| {
        let (titulo, cuerpo) = t.split_once('\n')?;
        Some(Apartado { titulo: titulo.trim().into(), cuerpo: cuerpo.trim().into() })
    };
    TEXTO.split("\n## ").skip(1).filter_map(partir).collect()
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn todos_los_apartados_tienen_texto() {
        let a = super::apartados();
        assert_eq!(a.len(), super::TEXTO.matches("\n## ").count());
        assert!(a.len() >= 5 && a.iter().all(|x| !x.titulo.is_empty() && !x.cuerpo.is_empty()));
        // la ventana muestra texto sin formato
        assert!(a.iter().all(|x| !x.cuerpo.contains(['*', '#', '`', '['])));
    }
}
