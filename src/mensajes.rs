//! Los fallos, explicados con palabras y con lo que se puede hacer.

/// Titulo y explicacion de un codigo de fallo.
pub fn explicar(cod: &str, apagada: bool) -> (String, String) {
    let (a, b) = match cod {
        "SIN_SESION" => ("Hay que volver a iniciar sesión", "Google cerró tu sesión. Entra otra vez; tu guion sigue aquí."),
        "SIN_DRIVE" => ("Falta activar Drive en esta cuenta", "Actívalo una sola vez y vuelve a intentarlo."),
        "LLENO" => ("Tu Google Drive está lleno", "Libera espacio y vuelve a intentarlo. Tu guion sigue aquí."),
        "LLAVERO" => ("No pude leer tu sesión guardada", "Desbloquea la cartera de contraseñas del sistema e inténtalo de nuevo."),
        "SIN_GPU" => (
            "Google no tiene tarjetas gráficas libres ahora",
            "Lo intenté 5 minutos. Pasa cuando hay mucha gente o ya usaste mucho Colab hoy. Prueba más tarde; tu guion sigue aquí.",
        ),
        "DRIVE" => ("Google Drive no respondió", "Inténtalo de nuevo en un momento. Tu guion sigue aquí."),
        "INSTALAR" => ("No se pudo preparar la máquina de Colab", "Suele ser algo pasajero de internet. Inténtalo de nuevo."),
        "MAQUINA_PERDIDA" => (
            "Google apagó la máquina antes de terminar",
            "Lo intenté varias veces. En cuentas sin créditos puede pasar. Los audios que ya estaban guardados quedan en Drive.",
        ),
        "RED" => ("Se perdió la conexión", "Revisa tu internet e inténtalo de nuevo. Tu guion sigue aquí."),
        "SIN_TEXTO" => ("El guion no tiene nada que leer", "Revisa que tenga palabras, no solo símbolos."),
        "GUARDAR" => ("Drive no confirmó todos los audios", "Revisa si te queda espacio en Drive e inténtalo de nuevo."),
        "PARADO" | "LENTO" => ("Colab dejó de responder", "Inténtalo de nuevo. Tu guion sigue aquí."),
        "MOTOR" => ("No pude iniciar la conexión con Colab", "Falta la herramienta de Colab. Vuelve a instalar la aplicación."),
        _ => (
            "Algo falló al crear los audios",
            "Inténtalo de nuevo. Si se repite, el detalle está en ultimo-error.log, en la carpeta de la aplicación.",
        ),
    };
    (a.into(), if apagada { b.into() } else { format!("{b} Ojo: no pude apagar la máquina de Colab; se apaga sola al rato.") })
}
