package app.fabelira

/** El cerebro en Rust (`android/nucleo`). Todo es JSON. Menos [llave] y [cancelar], hay que llamarlo fuera del hilo de la pantalla. */
object Nucleo {
    init { System.loadLibrary("fabelira_nucleo") }

    @JvmStatic external fun llave(t: String)
    @JvmStatic external fun cuenta(): String
    @JvmStatic external fun borrar(carpeta: String): String
    @JvmStatic external fun abrir(datos: ByteArray, md: Boolean): String
    @JvmStatic external fun leer(j: String): String
    @JvmStatic external fun raros(j: String): String
    @JvmStatic external fun preparar(emocion: Boolean): String
    @JvmStatic external fun hacer(pide: String, carpeta: String): String
    @JvmStatic external fun aviso(): String
    @JvmStatic external fun cancelar()
    @JvmStatic external fun apagar(): Boolean
}
