package app.fabelira

import android.content.Context
import kotlin.math.ceil

val TONOS = listOf("normal", "alegre", "triste", "enojado", "miedo", "timido")
/** Cómo se escribe cada emoción en pantalla. */
fun tonoEscrito(t: String) = if (t == "timido") "tímido" else t
/** Los que saben hablar las voces, con el código que usa el motor. */
val IDIOMAS = listOf(
    "es" to "Español", "en" to "Inglés", "pt" to "Portugués", "fr" to "Francés", "it" to "Italiano",
    "de" to "Alemán", "ru" to "Ruso", "zh" to "Chino", "ja" to "Japonés", "ko" to "Coreano",
)
fun idiomaEscrito(id: String) = IDIOMAS.firstOrNull { it.first == id }?.second.orEmpty()
/** «español, francés e inglés» */
fun juntos(l: List<String>) = (if (l.size < 2) l.joinToString("") else l.dropLast(1).joinToString(", ") + (if (l.last().startsWith("I", true)) " e " else " y ") + l.last()).lowercase()
/** 0:42, 12:05 */
fun reloj(s: Float) = "%d:%02d".format(s.toInt() / 60, s.toInt() % 60)

/** Texto corrido, sin nombres: lo lee una sola voz. */
const val EJEMPLO_UNA = """Carla abrió la vieja casa después de ocho años. Todo seguía igual: el reloj parado, las cortinas azules, el olor a madera.

Encendió la lámpara y encontró una foto de su hermano Andrés. Detrás había una frase escrita a mano: «Sabía que volverías»."""

const val EJEMPLO = """Narrador: Carla abrió la vieja casa después de ocho años.
Carla (alegre): ¡No lo puedo creer, todo sigue igual!
Narrador: Encendió la lámpara y encontró una foto de su hermano Andrés.

Narrador: De pronto, la luz se apagó.
Carla (miedo): ¿Hola? ¿Quién está ahí?
Andrés (enojado): ¡Ocho años esperando que abrieras esa puerta!"""

const val PIDE_IA = "Escribe un guion sobre: [tu tema]. Empieza cada línea con el nombre de quien habla y dos puntos. Usa «Narrador» para la narración. " +
    "Si hace falta, pon la emoción después del nombre: Carla (miedo): ¿Quién está ahí? Usa solo normal, alegre, triste, enojado, miedo o tímido. " +
    "Deja una línea en blanco solo cuando empiece una parte nueva. No pongas títulos ni explicaciones."

/** `extra`: lo que va en un recuadro. `accion`: "ejemplo" o "copiar". */
class Pregunta(val titulo: String, val texto: String, val extra: String = "", val accion: String = "")

val PREGUNTAS = listOf(
    Pregunta("¿Cómo preparo el guion?", "Con una voz: escribe o pega el texto normal, como un cuento o un capítulo.\n\nCon varias voces: en cada línea pon quién habla, dos puntos y lo que dice. La emoción o el gesto van entre paréntesis: (triste), (se sonroja), (suspira).\n\nEn las dos, una línea en blanco empieza otra parte, y cada parte es un audio.", "Narrador: La luz se apagó.\nCarla (miedo): ¿Quién está ahí?", "ejemplo"),
    Pregunta("¿Cómo se lo pido a una IA?", "Copia este mensaje, pégalo en tu IA y cambia el tema. Guarda la respuesta como TXT o MD.", PIDE_IA, "copiar"),
    Pregunta("¿En qué idiomas puedo escribir?", "En ${juntos(IDIOMAS.map { it.second })}. La app reconoce el idioma de cada frase, así que un guion puede mezclar varios.\n\nSi una parte está en un idioma que las voces no saben leer, se marca en rojo. En Ajustes puedes elegir tú el idioma de todo el guion."),
    Pregunta("¿Cómo cambio una voz?", "Arriba del guion están tus voces. Toca una, escucha las opciones y elige la que más te guste."),
    Pregunta("¿Es gratis?", "Sí. Fabelira no cobra, no tiene anuncios y su código es público. Las voces se crean con Google Colab, que tiene un uso gratuito con tu propia cuenta."),
    Pregunta("¿Qué límites tiene?", "Los pone Google, no Fabelira. Presta sus máquinas gratis cuando hay disponibles y con un tope de uso que cambia y que no publica. Si llegas a ese tope, hay que esperar unas horas o volver otro día. Tu guion queda guardado."),
    Pregunta("¿Por qué tarda más el primer audio?", "Porque Google tiene que prestarte una máquina y ponerle las voces. Son unos dos minutos. Después queda lista ${Creador.MINUTOS} minutos, y lo que hagas en ese rato empieza enseguida."),
    Pregunta("¿Puedo salir mientras se crean?", "Sí. Puedes usar otras apps o bloquear el teléfono. Te aviso cuando terminen."),
    Pregunta("¿Gasta batería o datos?", "Muy poco. El teléfono solo pide y espera: el trabajo pesado lo hace la máquina de Google, y los audios van directo a tu Drive."),
    Pregunta("¿Qué es el audio completo?", "Es un solo audio con toda la historia seguida, además de los separados. Lo enciendes o apagas en Ajustes."),
    Pregunta("¿Dónde quedan mis audios?", "En tu Google Drive, dentro de la carpeta Fabelira. En el inicio, Proyectos recientes te deja escucharlos desde ahí sin guardar nada en el teléfono. Cada guion tiene su propia carpeta."),
    Pregunta("¿Qué pasa si falla la máquina?", "Lo intento solo, hasta 4 veces, sin que hagas nada. Si Google sigue con problemas, te aviso y tu guion queda guardado."),
    Pregunta("Una palabra sonó mal", "Toca Corregir junto al audio, elige la frase y pulsa Repetir esta frase. El resto queda igual."),
    Pregunta("¿Qué puede ver Fabelira de mi cuenta?", "Tu correo y los archivos que ella misma crea. No ve tu contraseña ni el resto de tu Drive, y no envía tus datos a nadie más. Cuando quieras, en Ajustes puedes quitarle el permiso."),
    Pregunta("¿Qué pasa si cierro la sesión?", "No se borra nada: al volver a entrar encuentras tu guion y tus proyectos. Solo se borran de este teléfono si quitas el permiso en Ajustes, o si eliminas tú un proyecto."),
)

/** Título y explicación de cada fallo, en palabras de todos los días. */
fun mal(cod: String): Pair<String, String> = when (cod) {
    "RED" -> "No hay internet" to "Revisa tu conexión y vuelve a intentarlo."
    "SIN_SESION" -> "Hay que conectar tu cuenta otra vez" to "Google cerró la sesión de Fabelira. Conéctala y sigue donde estabas."
    "FALTA_PERMISO" -> "Falta un permiso" to "Fabelira necesita los dos permisos: usar tu Colab y guardar sus audios en tu Drive. Márcalos en la ventana de Google."
    "SIN_GPU" -> "Google no te presta máquinas ahora" to "Puede que no queden libres o que ya usaras lo gratuito de hoy. Prueba en unas horas."
    "LLENO" -> "Tu Drive está lleno" to "Libera un poco de espacio en Google Drive y vuelve a intentarlo."
    "SIN_API" -> "Google todavía no reconoce a Fabelira" to "Falta terminar su registro en Google Cloud."
    "SIN_FRASES" -> "Ya no puedo repetir esa frase" to "Las grabaciones de ese guion no están en el teléfono. Genera los audios otra vez para poder corregirlos."
    "SIN_TEXTO" -> "No hay nada que leer" to "Escribe tu guion o elige otro archivo."
    "GUARDAR" -> "No se guardaron en tu Drive" to "Los audios se crearon, pero Drive no los recibió. Vuelve a intentarlo."
    "RECHAZADO" -> "Google no aceptó el pedido" to "Tu cuenta no puede usar Colab en este momento. Prueba más tarde."
    else -> "Google Colab tiene problemas ahora" to "Lo intenté varias veces y no se pudo. Prueba más tarde o vuelve a intentarlo."
}

fun queHace(fase: String) = when (fase) {
    "maquina" -> "Pidiendo una máquina a Google"
    "instalando" -> "Preparando la máquina"
    "modelos" -> "Poniendo las voces en la máquina"
    "cargando" -> "Probando las voces"
    "generando" -> "Grabando tus audios"
    "guardando" -> "Guardando en tu Drive"
    else -> "Empezando"
}

fun cuantoFalta(s: Float) = when {
    s < 8 -> "Casi listo"
    s < 55 -> "Falta menos de un minuto"
    else -> ceil(s / 60).toInt().let { if (it == 1) "Falta cerca de un minuto" else "Faltan unos $it minutos" }
}

fun audios(n: Int) = if (n == 1) "1 audio" else "$n audios"
fun listaHasta(c: Context, m: Maquina.Lista) = "Máquina lista hasta las ${Creador.hora(c, m.hasta)}"

/** «Hoy», «Ayer» o «12 dic». */
fun dia(t: Long): String {
    val z = java.time.ZoneId.systemDefault()
    val d = java.time.Instant.ofEpochMilli(t).atZone(z).toLocalDate()
    return when (java.time.temporal.ChronoUnit.DAYS.between(d, java.time.LocalDate.now(z))) {
        0L -> "Hoy"
        1L -> "Ayer"
        else -> d.format(java.time.format.DateTimeFormatter.ofPattern("d MMM", java.util.Locale.forLanguageTag("es")))
    }
}
fun partes(n: Int) = if (n == 1) "1 parte" else "$n partes"
