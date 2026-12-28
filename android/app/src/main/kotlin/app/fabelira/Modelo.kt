package app.fabelira

import android.content.Context
import android.content.SharedPreferences
import android.os.SystemClock
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.edit
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.zip.ZipFile
import kotlin.math.pow

enum class Vista { Entrar, Traer, Escribir, Revisar, Creando, Fallo, Listos }

data class Voz(val id: String, val nombre: String, val estilo: String, val detalle: String, val mujer: Boolean)
data class Personaje(val clave: String, val nombre: String, val voz: String)
data class Frase(val quien: Int, val tono: String?, val texto: String)
/** Lo que la máquina hace de una vez. Un guion largo son varias tandas seguidas. */
data class Tanda(val partes: Int, val letras: Int)
/** Un trozo que las voces no saben leer: dónde empieza y acaba en el texto, y en qué idioma está. */
data class Raro(val de: Int, val a: Int, val idioma: String)
data class Guion(
    val personajes: List<Personaje> = emptyList(), val partes: List<List<Frase>> = emptyList(), val tandas: List<Tanda> = emptyList(),
    val idiomas: List<String> = emptyList(), val raros: List<Raro> = emptyList(), val principal: String? = null,
) {
    /** Las que se hacen seguidas. Las demás esperan a que la persona siga: Google no presta una máquina gratis todo el día. */
    val ahora get() = tandas.take(SEGUIDAS)
    val letras get() = tandas.sumOf { it.letras }
}

/** Un audio ya guardado en Drive. `duda`: puede que haya dicho mal una palabra. */
data class Audio(val id: String, val nombre: String, val duda: Boolean, val seg: Float = 0f, val onda: Onda? = null) {
    /** El que junta varias partes. Las partes sueltas llevan un número, y estos un cero. */
    val completo get() = nombre.substringBefore(" - ").toIntOrNull() == 0
}

/** Un guion largo que va por tandas. Se guarda para poder seguir aunque se cierre la app o Google se quede sin máquinas. */
class Largo(val j: JSONObject) {
    val carpeta: String get() = j.getJSONObject("carpeta").getString("id")
    val nombre: String = j.getString("nombre")
    val texto: String get() = JSONObject(j.getString("encargo")).getString("texto")
    val hechas = j.getInt("hechas")
    private val tandas = j.getJSONArray("tandas").let { t -> List(t.length()) { Tanda(t.getJSONArray(it).getInt(0), t.getJSONArray(it).getInt(1)) } }
    val de = tandas.size
    val partes = tandas.sumOf { it.partes }
    val listas = tandas.take(hechas).sumOf { it.partes }
    val letras get() = tandas.drop(hechas).take(SEGUIDAS).sumOf { it.letras }
    /** El mismo encargo, desde la primera tanda que falta. */
    fun resto() = JSONObject(j.getString("encargo")).put("carpeta", j.getJSONObject("carpeta")).put("desde", hechas).toString()
}
const val SEGUIDAS = 8 // las mismas que TANDAS en el núcleo

/** El dibujo de un audio, medido en la máquina: lo fuerte que suena cada tramo (0 a 1) y quién habla en él. */
class Onda(val alto: FloatArray, val quien: IntArray, val quienes: List<String>)
/** Unos audios ya hechos. Aquí solo se guarda la lista: los audios están en el Drive de la persona. */
class Proyecto(val id: String, val nombre: String, val cuando: Long, val audios: List<Audio>, val datos: JSONObject) {
    val partes = audios.count { !it.completo }
    /** Lo que dura la historia, sin contar dos veces el audio completo. */
    val seg = audios.filter { !it.completo }.sumOf { it.seg.toDouble() }.toFloat()
    /** Con qué se dibuja: el audio completo o, si no hay, la primera parte. */
    val muestra = audios.firstOrNull { it.completo && it.onda != null } ?: audios.firstOrNull { it.onda != null }
}
data class FraseHecha(val n: Int, val parte: Int, val quien: String, val tono: String?, val texto: String, val idioma: String = "es")

sealed interface Maquina {
    data object Apagada : Maquina
    data object Preparando : Maquina
    data object Trabajando : Maquina
    data object Apagando : Maquina
    /** Encendida y sin nada que hacer hasta esa hora (la del reloj). */
    data class Lista(val hasta: Long) : Maquina
}

sealed interface Hoja {
    data object Bienvenida : Hoja
    data object Opciones : Hoja
    data object Ajustes : Hoja
    data object Ayuda : Hoja
    data object Cancelar : Hoja
    data object Olvidar : Hoja
    data object Como : Hoja
    data object Nueva : Hoja
    data object AMedias : Hoja
    data object LargoAMedias : Hoja
    data object Foco : Hoja
    data class Voces(val quien: Int) : Hoja
    data class Corregir(val parte: Int) : Hoja
    data class Nombre(val p: Proyecto) : Hoja
    data class Eliminar(val p: Proyecto) : Hoja
    data class Aviso(val titulo: String, val texto: String) : Hoja
}

/** Lo que comparten las pantallas y el trabajo que sigue por detrás. Se cambia siempre desde el hilo de la pantalla. */
object Modelo {
    private lateinit var mem: SharedPreferences
    private lateinit var casa: File
    lateinit var voces: List<Voz>
        private set

    var lista by mutableStateOf(false)
        private set
    var vista by mutableStateOf(Vista.Entrar)
        private set
    var hoja by mutableStateOf<Hoja?>(null)

    /** Cerró la sesión, pero todo lo suyo sigue aquí para cuando vuelva. */
    var fuera by mutableStateOf(false)
        private set
    var correo by mutableStateOf("")
        private set
    var plan by mutableStateOf("")
        private set
    /** Ya hay una llave de Google puesta. */
    var sesion by mutableStateOf(false)

    var texto by mutableStateOf("")
        private set
    var archivo by mutableStateOf("")
        private set
    var nombre by mutableStateOf("")
        private set
    var quitado by mutableStateOf("")
    var guion by mutableStateOf(Guion())
        private set
    private var elegidas = mapOf<String, String>()

    var emocion by mutableStateOf(true)
        private set
    var junto by mutableStateOf(false)
        private set
    var preparar by mutableStateOf(true)
        private set
    var subtitulos by mutableStateOf("normales")
        private set
    /** El idioma del guion elegido a mano. Vacío: lo reconoce la app. */
    var idioma by mutableStateOf("")
        private set
    /** En cuál se oyen las muestras de las voces. */
    var idiomaVoces by mutableStateOf("es")
        private set
    var vioBienvenida = false
        private set
    var vioOpciones by mutableStateOf(false)
        private set
    var vioVoces by mutableStateOf(false)
        private set

    var maquina by mutableStateOf<Maquina>(Maquina.Apagada)
    var fallo by mutableStateOf("")
        private set

    private var ultimo by mutableStateOf<JSONObject?>(null)
    var audios by mutableStateOf<List<Audio>>(emptyList())
        private set
    var frases by mutableStateOf<List<FraseHecha>>(emptyList())
        private set
    val enlace get() = ultimo?.optString("enlace").orEmpty()
    var proyectos by mutableStateOf<List<Proyecto>>(emptyList())
        private set
    /** El proyecto de la lista que se está viendo. Null si son los audios recién hechos. */
    var abierto by mutableStateOf<Proyecto?>(null)
        private set
    val idUltimo get() = ultimo?.optJSONObject("carpeta")?.optString("id")
    /** Cómo se llama lo que se está oyendo, aunque el guion ya sea otro. */
    val nombreAudios get() = ultimo?.optJSONObject("carpeta")?.let { c -> proyectos.firstOrNull { it.id == c.optString("id") }?.nombre ?: c.optString("nombre") }.orEmpty().ifEmpty { nombre }
    /** Mientras Google manda una carpeta a la papelera. */
    var borrando by mutableStateOf(false)

    /** Las grabaciones que se le mandan a la máquina y las frases sueltas del último guion. */
    val carpeta get() = File(casa, "voces").apply { mkdirs() }
    private val zip get() = File(carpeta, "ultimo.zip")

    suspend fun cargar(c: Context) {
        if (lista) return
        mem = c.getSharedPreferences("fabelira", Context.MODE_PRIVATE)
        casa = c.filesDir
        val (t, u) = withContext(Dispatchers.IO) {
            voces = JSONArray(c.assets.open("voces.json").bufferedReader().use { it.readText() }).objetos().map {
                Voz(it.getString("id"), it.getString("nombre"), it.getString("estilo"), it.getString("detalle"), it.getBoolean("mujer"))
            }
            Tiempos.mem = mem
            File(casa, "guion.txt").leeSiHay() to File(casa, "ultimo.json").leeSiHay()
        }
        correo = mem.getString("correo", "")!!
        fuera = mem.getBoolean("fuera", false)
        plan = mem.getString("plan", "")!!
        archivo = mem.getString("archivo", "")!!
        nombre = mem.getString("nombre", "")!!
        emocion = mem.getBoolean("emocion", true)
        junto = mem.getBoolean("junto", false)
        preparar = mem.getBoolean("preparar", true)
        subtitulos = mem.getString("subtitulos", "normales")!!
        idioma = mem.getString("idioma", "")!!
        idiomaVoces = mem.getString("idiomaVoces", "es")!!
        vioBienvenida = mem.getBoolean("vioBienvenida", false)
        vioOpciones = mem.getBoolean("vioOpciones", false)
        vioVoces = mem.getBoolean("vioVoces", false)
        hecho = mem.getInt("hecho", 0)
        largo = withContext(Dispatchers.IO) { File(casa, "largo.json").leeSiHay() }?.let { runCatching { Largo(JSONObject(it)) }.getOrNull() }
        elegidas = runCatching { JSONObject(mem.getString("elegidas", "{}")!!).let { j -> j.keys().asSequence().associateWith { j.getString(it) } } }.getOrDefault(mapOf())
        runCatching { u?.let { ponUltimo(JSONObject(it)) } }
        runCatching {
            val p = withContext(Dispatchers.IO) { File(casa, "proyectos.json").leeSiHay() }
            // los audios hechos antes de que existiera la lista también entran
            proyectos = p?.let { JSONArray(it).objetos().map(::proyecto) } ?: listOfNotNull(ultimo?.let { proyecto(resumen(it, File(casa, "ultimo.json").lastModified())) })
        }
        texto = t.orEmpty()
        if (texto.isNotBlank()) leer()
        if (vista == Vista.Entrar && correo.isNotEmpty() && !fuera) {
            vista = when {
                audios.isNotEmpty() && mem.getString("vista", "") == Vista.Listos.name -> Vista.Listos
                guion.partes.isNotEmpty() && mem.getString("vista", "") != Vista.Traer.name -> Vista.Revisar
                else -> Vista.Traer
            }
        }
        lista = true
    }

    /** De dónde se vino, para que atrás regrese ahí al dejar de escribir. */
    private var antes = Vista.Traer

    /** Atrás lleva siempre hacia el inicio. Desde el inicio se sale de la app, sin cerrar la sesión. */
    fun atras() = ir(if (vista == Vista.Fallo || vista == Vista.Escribir && antes == Vista.Revisar) Vista.Revisar else Vista.Traer)

    /** Un guion de la persona que quedó a medias. No cuentan el de ejemplo ni el que ya tiene sus audios. */
    val aMedias get() = guion.partes.isNotEmpty() && texto != EJEMPLO.trim() && texto != EJEMPLO_UNA.trim() && texto.hashCode() != hecho
    private var hecho by mutableStateOf(0)
    private fun yaHecho(t: String) { hecho = t.hashCode(); mem.edit { putInt("hecho", hecho) } }

    var largo by mutableStateOf<Largo?>(null)
        private set
    /** Lo que se está creando ahora: su encargo sin más, y si es continuación de [largo]. */
    private var encargado = ""
    /** No es solo repetir una frase. */
    val creaTodo get() = encargado.isNotEmpty()
    var esDelLargo by mutableStateOf(false)
        private set

    fun ir(v: Vista) {
        antes = vista
        vista = v
        hoja = null
        Sonido.parar()
        if (v == Vista.Traer || v == Vista.Revisar || v == Vista.Listos) mem.edit { putString("vista", v.name) }
    }

    fun entro(c: String, p: String) {
        correo = c
        plan = p
        sesion = true
        val vuelve = fuera
        fuera = false
        mem.edit { putString("correo", c).putString("plan", p).remove("fuera") }
        if (vista == Vista.Entrar) {
            // quien vuelve encuentra el inicio como lo dejó, con sus proyectos
            ir(if (vuelve || guion.partes.isEmpty()) Vista.Traer else Vista.Revisar)
            if (!vioBienvenida) hoja = Hoja.Bienvenida
        }
    }

    /** Cerrar la sesión no borra nada: el guion y los proyectos esperan en el teléfono. */
    fun salio() {
        sesion = false
        fuera = true
        mem.edit { putBoolean("fuera", true) }
        ir(Vista.Entrar)
    }

    /** Al quitar el permiso sí se borra todo lo de la persona. Lo de su Drive no se toca. */
    suspend fun olvido() {
        withContext(Dispatchers.IO) { listOf("guion.txt", "ultimo.json", "proyectos.json", "largo.json").forEach { File(casa, it).delete() }; carpeta.deleteRecursively() }
        sesion = false
        fuera = false
        correo = ""
        texto = ""
        guion = Guion()
        ultimo = null
        audios = emptyList()
        frases = emptyList()
        proyectos = emptyList()
        largo = null
        abierto = null
        elegidas = mapOf()
        mem.edit { listOf("correo", "plan", "fuera", "archivo", "nombre", "elegidas", "vista", "hecho").forEach { remove(it) } }
        ir(Vista.Entrar)
    }

    private suspend fun leer(previo: String = "") {
        val pide = JSONObject().put("texto", texto).put("antes", previo).put("voces", JSONObject(elegidas)).put("idioma", idioma).put("visto", mem.getString("idiomaVisto", "")).toString()
        val j = withContext(Dispatchers.Default) { JSONObject(Nucleo.leer(pide)) }
        guion = Guion(
            j.getJSONArray("personajes").objetos().map { Personaje(it.getString("clave"), it.getString("nombre"), it.getString("voz")) },
            j.getJSONArray("partes").let { p ->
                List(p.length()) { i -> p.getJSONArray(i).objetos().map { Frase(it.getInt("quien"), it.siHay("tono"), it.getString("texto")) } }
            },
            j.getJSONArray("tandas").let { t -> List(t.length()) { Tanda(t.getJSONArray(it).getInt(0), t.getJSONArray(it).getInt(1)) } },
            j.getJSONArray("idiomas").let { t -> List(t.length()) { t.getString(it) } },
            raros(j.getJSONArray("raros")), j.siHay("principal"),
        )
        // un guion en otro idioma suelta el que se eligió a mano: se habría quedado puesto por olvido
        if (idioma.isNotEmpty()) {
            if (j.getBoolean("suelta")) idioma("")
            else if (guion.principal == idioma) idioma(idioma)
        }
        // desde aquí cada personaje se queda con su voz, aunque el guion se corrija
        elegidas = elegidas + guion.personajes.associate { it.clave to it.voz }
        if (nombre.isEmpty()) nombre = j.getString("nombre")
    }

    private fun raros(t: JSONArray) = List(t.length()) { t.getJSONArray(it).let { r -> Raro(r.getInt(0), r.getInt(1), r.getString(2)) } }

    /** Lo que las voces no saben leer, mientras se escribe. Si el idioma se eligió a mano, manda la persona. */
    suspend fun raros(t: String): List<Raro> = if (idioma.isNotEmpty()) emptyList() else withContext(Dispatchers.Default) { raros(JSONArray(Nucleo.raros(JSONObject().put("texto", t).toString()))) }

    fun idioma(id: String) {
        idioma = id
        mem.edit { putString("idioma", id).putString("idiomaVisto", guion.principal.orEmpty()) }
    }

    fun idiomaVoces(id: String) {
        idiomaVoces = id
        mem.edit { putString("idiomaVoces", id) }
    }

    /** Un guion nuevo, o el mismo ya editado. Dice si había algo que leer. */
    suspend fun poner(t: String, deArchivo: String? = null, titulo: String = "", sinLeer: String = ""): Boolean {
        val antes = Triple(texto, guion, nombre)
        if (deArchivo != null) {
            elegidas = mapOf()
            nombre = titulo.ifEmpty { deArchivo.substringBeforeLast('.').replace(Regex("[-_]+"), " ").trim().replaceFirstChar { it.uppercase() } }
        }
        texto = t.trim()
        leer(antes.first)
        if (guion.partes.isEmpty()) {
            texto = antes.first
            guion = antes.second
            nombre = antes.third
            return false
        }
        if (deArchivo != null) archivo = deArchivo
        quitado = sinLeer
        hecho = 0
        guardarGuion()
        ir(Vista.Revisar)
        return true
    }

    /** Vacía el guion. Los audios que ya están en Drive no se tocan. */
    suspend fun otro() {
        texto = ""
        archivo = ""
        nombre = ""
        quitado = ""
        guion = Guion()
        elegidas = mapOf()
        guardarGuion()
        ir(Vista.Traer)
    }

    /** Lo que se está escribiendo, por si Android cierra la app. */
    fun borrador(t: String) = File(casa, "guion.txt").writeText(t.trim())

    private suspend fun guardarGuion() {
        mem.edit { putString("archivo", archivo).putString("nombre", nombre).putString("elegidas", JSONObject(elegidas).toString()) }
        val t = texto
        withContext(Dispatchers.IO) { File(casa, "guion.txt").writeText(t) }
    }

    fun voz(id: String) = voces.first { it.id == id }

    fun usar(quien: Int, voz: String) {
        val p = guion.personajes[quien]
        elegidas = elegidas + (p.clave to voz)
        guion = guion.copy(personajes = guion.personajes.map { if (it.clave == p.clave) it.copy(voz = voz) else it })
        mem.edit { putString("elegidas", JSONObject(elegidas).toString()) }
    }

    fun cambia(op: String) {
        when (op) {
            "emocion" -> emocion = !emocion
            "junto" -> junto = !junto
            else -> preparar = !preparar
        }
        mem.edit { putBoolean("emocion", emocion).putBoolean("junto", junto).putBoolean("preparar", preparar) }
    }

    fun subtitulos(s: String) {
        subtitulos = s
        mem.edit { putString("subtitulos", s) }
    }

    fun vio(que: String) {
        when (que) {
            "vioBienvenida" -> vioBienvenida = true
            "vioOpciones" -> vioOpciones = true
            else -> vioVoces = true
        }
        mem.edit { putBoolean(que, true) }
    }

    /** Los audios que saldrán ahora. En un guion largo, cada tanda lleva su propio audio completo. */
    fun cuantos() = guion.ahora.sumOf { it.partes } + if (junto) guion.ahora.count { it.partes > 1 } else 0

    /** Lo que se le pide al cerebro. Las voces van todas escritas: así salen las mismas que se ven en pantalla. */
    fun encargo(): String = JSONObject().put("texto", texto).put("nombre", nombre).put("emocion", emocion).put("junto", junto)
        .put("subtitulos", subtitulos).put("idioma", idioma).put("voces", JSONObject(guion.personajes.associate { it.clave to it.voz })).toString()

    /** Repetir una sola frase del último guion. */
    fun arreglo(f: FraseHecha, texto: String, tono: String): String? {
        val u = ultimo ?: return null
        val j = JSONObject(u.getJSONObject("encargo").toString())
        return j.put("carpeta", u.getJSONObject("carpeta"))
            .put("repetir", JSONObject().put("n", f.n).put("parte", f.parte).put("texto", texto.ifBlank { f.texto }).put("tono", tono).put("idioma", f.idioma)).toString()
    }

    fun empezo(letras: Int, e: String = "") {
        val j = if (e.isEmpty()) JSONObject() else JSONObject(e)
        esDelLargo = j.has("desde")
        encargado = if (j.has("repetir")) "" else e
        fallo = ""
        Avance.empieza(letras)
        ir(Vista.Creando)
    }

    /** Una tanda más ya está en Drive. Desde aquí se puede seguir aunque todo lo demás falle. */
    suspend fun tanda(v: JSONObject) {
        val l = largo.takeIf { esDelLargo }
        val j = l?.j?.let { JSONObject(it.toString()) } ?: JSONObject().put("encargo", encargado).put("nombre", nombre).put("archivos", JSONArray())
            .put("tandas", JSONArray(guion.tandas.map { JSONArray(listOf(it.partes, it.letras)) }))
        val nuevos = v.getJSONArray("archivos").objetos()
        val nombres = nuevos.map { it.getString("nombre") }
        val todos = j.getJSONArray("archivos").objetos().filter { it.getString("nombre") !in nombres } + nuevos
        j.put("archivos", JSONArray(todos)).put("hechas", v.getInt("hechas")).put("carpeta", v.getJSONObject("carpeta")).put("enlace", v.getString("enlace"))
        val t = j.toString()
        withContext(Dispatchers.IO) { File(casa, "largo.json").writeText(t) }
        largo = Largo(j)
        esDelLargo = true
        yaHecho(largo!!.texto)
        ponProyecto(j)
    }

    /** Deja de recordar lo que falta. Los audios ya hechos siguen en Drive y en la lista. */
    suspend fun dejarLargo() {
        largo = null
        esDelLargo = false
        withContext(Dispatchers.IO) { File(casa, "largo.json").delete() }
    }

    fun volver() = ir(if (audios.isNotEmpty() && mem.getString("vista", "") == Vista.Listos.name) Vista.Listos else Vista.Revisar)

    fun fallo(cod: String) {
        fallo = cod
        ir(Vista.Fallo)
    }

    /** Terminó bien. Si solo se repitió una frase, los demás audios siguen siendo los de antes. */
    suspend fun termino(r: JSONObject, repite: Boolean) {
        if (repite) {
            val nuevos = r.getJSONArray("archivos").objetos().associateBy { it.getString("nombre") }
            val todos = ultimo!!.getJSONArray("archivos").objetos().map { nuevos[it.getString("nombre")] ?: it }
            r.put("archivos", JSONArray(todos)).put("encargo", ultimo!!.getJSONObject("encargo"))
        }
        if (r.has("quedan")) {
            r.put("archivos", largo!!.j.getJSONArray("archivos"))
            if (r.getInt("quedan") == 0) dejarLargo()
        }
        if (encargado.isNotEmpty()) yaHecho(JSONObject(encargado).getString("texto"))
        withContext(Dispatchers.IO) { File(casa, "ultimo.json").writeText(r.toString()) }
        abierto = null
        ponUltimo(r)
        ponProyecto(r)
        ir(Vista.Listos)
    }

    private suspend fun ponProyecto(r: JSONObject) {
        val j = resumen(r, System.currentTimeMillis())
        // si le cambió el nombre y luego corrige una frase, el nombre se queda
        proyectos.firstOrNull { it.id == j.getJSONObject("carpeta").getString("id") }?.datos?.siHay("titulo")?.let { j.put("titulo", it) }
        val p = proyecto(j)
        guardarProyectos((listOf(p) + proyectos.filter { it.id != p.id }).take(40))
    }

    private fun resumen(r: JSONObject, cuando: Long) = JSONObject().put("carpeta", r.getJSONObject("carpeta")).put("enlace", r.optString("enlace"))
        .put("archivos", r.getJSONArray("archivos")).put("cuando", cuando)

    private fun proyecto(j: JSONObject) = j.getJSONObject("carpeta").let { Proyecto(it.getString("id"), j.siHay("titulo") ?: it.getString("nombre"), j.getLong("cuando"), losAudios(j), j) }

    private suspend fun guardarProyectos(l: List<Proyecto>) {
        proyectos = l
        val t = JSONArray(l.map { it.datos }).toString()
        withContext(Dispatchers.IO) { File(casa, "proyectos.json").writeText(t) }
    }

    /** Cambia solo el título que se ve en Fabelira. La carpeta de Drive se queda como está. */
    suspend fun renombrar(p: Proyecto, titulo: String) {
        val t = titulo.trim().take(80)
        if (t.isEmpty()) return
        guardarProyectos(proyectos.map { if (it.id == p.id) proyecto(JSONObject(it.datos.toString()).put("titulo", t)) else it })
    }

    /** Lo saca de la lista. `deDrive`: su carpeta ya está en la papelera, así que tampoco se puede volver a ella desde aquí. */
    suspend fun quitar(p: Proyecto, deDrive: Boolean) {
        guardarProyectos(proyectos.filter { it.id != p.id })
        if (!deDrive) return
        withContext(Dispatchers.IO) {
            val f = File(casa, "ultimo.json")
            val suyo = runCatching { JSONObject(f.readText()).getJSONObject("carpeta").getString("id") == p.id }.getOrDefault(false)
            if (suyo) { f.delete(); zip.delete() }
        }
        if (largo?.carpeta == p.id) dejarLargo()
        if (ultimo?.optJSONObject("carpeta")?.optString("id") == p.id) {
            ultimo = null
            audios = emptyList()
            frases = emptyList()
        }
    }

    /** Abre uno de la lista. Las frases sueltas, para corregir, solo están las del último que se hizo. */
    suspend fun abrir(p: Proyecto) {
        val u = withContext(Dispatchers.IO) { File(casa, "ultimo.json").leeSiHay() }?.let { runCatching { JSONObject(it) }.getOrNull() }
        ponUltimo(if (u?.optJSONObject("carpeta")?.optString("id") == p.id) u else p.datos)
        ir(Vista.Listos)
        abierto = p
        mem.edit { putString("vista", Vista.Traer.name) }
    }

    /** Los audios que se acaban de hacer. */
    suspend fun verUltimo() {
        if (correo.isEmpty() || fuera || vista == Vista.Creando || vista == Vista.Listos && abierto == null) return
        val u = withContext(Dispatchers.IO) { File(casa, "ultimo.json").leeSiHay() } ?: return
        abierto = null
        ponUltimo(JSONObject(u))
        ir(Vista.Listos)
    }

    private suspend fun ponUltimo(r: JSONObject) {
        val hechas = if (!r.optBoolean("frases")) emptyList() else withContext(Dispatchers.IO) {
            runCatching {
                val j = ZipFile(zip).use { z -> JSONObject(z.getInputStream(z.getEntry("frases.json")).bufferedReader().readText()) }
                j.getJSONArray("frases").objetos().mapIndexed { n, f -> FraseHecha(n, f.getInt("parte"), f.getString("quien"), f.siHay("tono"), f.getString("dice"), f.siHay("idioma") ?: "es") }
            }.getOrDefault(emptyList())
        }
        ultimo = r
        frases = hechas
        audios = losAudios(r)
    }

    private fun losAudios(r: JSONObject) = r.getJSONArray("archivos").objetos().filter { it.getString("nombre").endsWith(".wav") }
            .map { Audio(it.getString("id"), it.getString("nombre").removeSuffix(".wav"), it.optDouble("fid", 1.0) < 0.9, it.optDouble("seg", 0.0).toFloat(), it.optJSONObject("onda")?.let(::onda)) }

    private fun onda(j: JSONObject) = runCatching {
        val v = j.getString("v")
        val q = j.getString("q")
        val n = j.getJSONArray("quienes")
        val h = FloatArray(q.length) { v.substring(it * 2, it * 2 + 2).toInt(16) / 255f }
        // en un audio largo todos los tramos suenan parecido: se estira la diferencia para que se vea
        val menor = h.min()
        val resto = (h.max() - menor).coerceAtLeast(.05f)
        Onda(FloatArray(h.size) { .14f + .86f * ((h[it] - menor) / resto).pow(1.3f) }, IntArray(q.length) { q[it].digitToInt(36) }, List(n.length()) { n.getString(it) })
    }.getOrNull()

    /** Saca una frase suelta para escucharla. */
    suspend fun frase(n: Int, c: Context): File? = withContext(Dispatchers.IO) {
        runCatching {
            File(c.cacheDir, "frase.wav").also { f -> ZipFile(zip).use { z -> z.getInputStream(z.getEntry("%04d.wav".format(n))).use { e -> f.outputStream().use { e.copyTo(it) } } } }
        }.getOrNull()
    }
}

/** Cuánto falta. Empieza con lo medido en máquinas reales y aprende de cada trabajo de este teléfono. */
object Tiempos {
    lateinit var mem: SharedPreferences
    private val FASES = linkedMapOf("maquina" to 10f, "instalando" to 12f, "modelos" to 60f, "cargando" to 45f)
    fun de(fase: String) = mem.getFloat("t-$fase", FASES[fase] ?: if (fase == "tanda") 40f else 6f)
    fun aprende(fase: String, s: Float) = mem.edit { putFloat("t-$fase", de(fase) * .6f + s.coerceIn(1f, 600f) * .4f) }
    fun tandas(letras: Int) = ((letras + 1199) / 1200).coerceAtLeast(1)
    fun crear(letras: Int) = tandas(letras) * de("tanda") + de("guardando")
    fun desde(fase: String) = FASES.keys.dropWhile { it != fase }.sumOf { de(it).toDouble() }.toFloat()
    fun encender() = desde("maquina")
}

/** Por dónde va lo que está haciendo la máquina. */
object Avance {
    private val ahora get() = SystemClock.elapsedRealtime() / 1000f
    private var inicio = 0f
    private var desde = 0f
    private var letras = 0
    private var hecho = 0f
    private var tope = 0f
    var fase = ""
        private set
    var intento by mutableStateOf(1)
        private set
    var nota by mutableStateOf("")
        private set

    /** La máquina ya está encendida y lista: no hay que contar ese rato. */
    private var caliente = false

    fun limpia(lista: Boolean) { caliente = lista; fase = ""; intento = 1; nota = "" }

    fun empieza(n: Int) {
        letras = n
        inicio = ahora
        hecho = 0f
        tope = 0f
        intento = 1
        nota = ""
    }

    fun aviso(j: JSONObject) {
        when (j.getString("ev")) {
            "fase" -> pasa(j.getString("fase"))
            "avance" -> {
                if (fase != "generando") pasa("generando")
                hecho = (j.optDouble("hecho") / j.optDouble("total").coerceAtLeast(1.0)).toFloat()
            }
            "espera" -> nota = "Google no tiene máquinas libres ahora. Sigo buscando."
            "de-nuevo" -> { intento = j.getInt("intento"); caliente = false; fase = ""; tope = 0f; inicio = ahora; hecho = 0f }
            "red" -> nota = if (j.getBoolean("bien")) "" else "Se fue el internet. Tus audios se siguen creando."
        }
    }

    private fun pasa(f: String) {
        val t = ahora - desde
        when (fase) {
            "" -> {}
            "generando" -> if (f == "guardando") Tiempos.aprende("tanda", t / Tiempos.tandas(letras))
            else -> Tiempos.aprende(fase, t)
        }
        if (nota.startsWith("Google")) nota = ""
        fase = f
        desde = ahora
    }

    /** Segundos que faltan, contando la fase de ahora y las que vienen. */
    fun falta(conAudio: Boolean = true): Float {
        val t = ahora - desde
        val crear = if (conAudio) Tiempos.crear(letras) else 0f
        return when (fase) {
            "" -> crear + if (caliente) 0f else Tiempos.encender()
            "guardando" -> (Tiempos.de("guardando") - t).coerceAtLeast(1f)
            "generando" -> (crear * (1 - hecho)).let { (it - if (hecho == 0f) t else 0f).coerceAtLeast(it * .15f) }
            else -> crear + Tiempos.desde(fase) - t.coerceAtMost(Tiempos.de(fase) * .92f)
        }
    }

    /** De 0 a 1. Nunca retrocede. */
    fun parte(): Float {
        val va = ahora - inicio
        tope = maxOf(tope, (va / (va + falta())).coerceIn(0f, .99f))
        return tope
    }
}

fun JSONArray.objetos() = List(length()) { getJSONObject(it) }
private fun JSONObject.siHay(k: String) = if (isNull(k)) null else getString(k)
private fun File.leeSiHay() = if (isFile) runCatching { readText() }.getOrNull() else null
