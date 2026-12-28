package app.fabelira

import android.Manifest
import android.annotation.SuppressLint
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings
import android.provider.OpenableColumns
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.IntentSenderRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.core.net.toUri
import androidx.lifecycle.lifecycleScope
import com.google.android.gms.common.api.ApiException
import com.google.android.gms.common.api.CommonStatusCodes
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject

class Principal : ComponentActivity(), Manos {
    override var conectando by mutableStateOf(false)
        private set
    private var aviso by mutableStateOf("")
    /** Lo que se quería hacer antes de que Google o Android preguntaran algo. */
    private var luego: (() -> Unit)? = null
    private var trasNotas: (() -> Unit)? = null
    private var trasPermiso = false

    private val ventana = registerForActivityResult(ActivityResultContracts.StartIntentSenderForResult()) { r ->
        lifecycleScope.launch {
            Modelo.cargar(applicationContext)
            runCatching { Cuenta.respuesta(this@Principal, r.data) }.onSuccess { mirarCuenta(false) }.onFailure { seNego(motivo(it)) }
        }
    }
    private val notas = registerForActivityResult(ActivityResultContracts.RequestPermission()) { trasNotas?.invoke(); trasNotas = null }
    private val archivos = registerForActivityResult(ActivityResultContracts.OpenDocument()) { if (it != null) leer(it) }

    override fun onNewIntent(i: Intent) {
        super.onNewIntent(i)
        lifecycleScope.launch { Modelo.cargar(applicationContext); desdeAviso(i) }
    }

    /** Al tocar «Tus audios están listos» se abren esos audios, aunque la app se hubiera quedado en otra pantalla. */
    private suspend fun desdeAviso(i: Intent) { if (i.getBooleanExtra(Creador.VER_AUDIOS, false)) Modelo.verUltimo() }

    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        enableEdgeToEdge(SystemBarStyle.dark(0), SystemBarStyle.dark(0))
        setContent { App() }
        lifecycleScope.launch {
            Modelo.cargar(applicationContext)
            if (b == null) desdeAviso(intent)
            // si ya había entrado, se conecta sola y sin tapar la pantalla
            if (b == null && Modelo.correo.isNotEmpty() && !Modelo.fuera && !Modelo.sesion) conectar(callado = true)
        }
    }

    override fun onStart() {
        super.onStart()
        aLaVista = true
        lifecycleScope.launch { Actualizar.buscar() }
        if (trasPermiso && packageManager.canRequestPackageInstalls()) actualizar()
        trasPermiso = false
    }
    override fun onStop() { aLaVista = false; Sonido.descansa(); super.onStop() }

    @Composable
    private fun App() = Box(Modifier.fillMaxSize().background(Fondo)) {
        if (Modelo.lista) {
            BackHandler(Modelo.hoja != null || Modelo.vista !in listOf(Vista.Entrar, Vista.Traer), ::atras)
            Crossfade(Modelo.vista, Modifier.fillMaxSize().safeDrawingPadding().padding(16.dp, 4.dp, 16.dp, 12.dp).widthIn(max = 1180.dp).align(Alignment.TopCenter), tween(160), "") {
                when (it) {
                    Vista.Entrar -> Entrar(this@Principal, aviso)
                    Vista.Traer -> Traer(this@Principal)
                    Vista.Escribir -> Escribir(this@Principal)
                    Vista.Revisar -> Revisar(this@Principal)
                    Vista.Creando -> Creando(this@Principal)
                    Vista.Fallo -> Fallo(this@Principal)
                    Vista.Listos -> Listos(this@Principal)
                }
            }
            Hojas(this@Principal)
        }
    }

    private fun atras() {
        when {
            Modelo.hoja != null -> { Sonido.parar(); Modelo.hoja = null }
            Modelo.vista == Vista.Creando -> moveTaskToBack(true)
            else -> Modelo.atras()
        }
    }

    // la cuenta

    override fun conectar() = conectar(callado = false)

    /** `callado`: al abrir la app solo entra si ya había permiso; nunca salta una ventana sola. */
    private fun conectar(callado: Boolean) {
        if (conectando) return
        conectando = true
        aviso = ""
        lifecycleScope.launch {
            try {
                Cuenta.llave(this@Principal)
                mirarCuenta(callado)
            } catch (e: Cuenta.FaltaPermiso) {
                if (callado) conectando = false else ventana.launch(IntentSenderRequest.Builder(e.ventana.intentSender).build())
            } catch (e: Exception) {
                if (callado) conectando = false else seNego(motivo(e))
            }
        }
    }

    private suspend fun mirarCuenta(callado: Boolean) {
        val j = withContext(Dispatchers.IO) { JSONObject(Nucleo.cuenta()) }
        conectando = false
        if (j.has("fallo")) {
            if (!callado) seNego(mal(j.getString("fallo")).let { "${it.first}. ${it.second}" })
            return
        }
        Modelo.entro(j.getString("correo"), j.getString("plan"))
        luego?.invoke()
        luego = null
        Creador.repasa(applicationContext)
    }

    private fun seNego(t: String) {
        conectando = false
        luego = null
        if (Modelo.vista == Vista.Entrar) aviso = t else Modelo.hoja = Hoja.Aviso("No se conectó tu cuenta", t)
    }

    /** Por qué Google no conectó la cuenta. El número ayuda a encontrar la causa si no es una de las conocidas. */
    private fun motivo(e: Throwable): String {
        if (e is Cuenta.Rechazado) return mal("FALTA_PERMISO").second
        val api = e as? ApiException ?: return "Inténtalo otra vez."
        val sinRegistro = mal("SIN_API").let { "${it.first}. ${it.second}" }
        if ("UNREGISTERED_ON_API_CONSOLE" in api.status.statusMessage.orEmpty()) return sinRegistro
        return when (api.statusCode) {
            CommonStatusCodes.CANCELED -> "Se cerró la ventana de Google antes de terminar."
            CommonStatusCodes.NETWORK_ERROR -> mal("RED").let { "${it.first}. ${it.second}" }
            CommonStatusCodes.DEVELOPER_ERROR -> sinRegistro
            else -> "Google respondió ${api.statusCode}: ${api.status.statusMessage ?: "sin detalle"}."
        }
    }

    override fun salir(olvidar: Boolean) {
        lifecycleScope.launch {
            runCatching {
                if (Modelo.maquina !is Maquina.Apagada) {
                    Nucleo.cancelar()
                    withContext(Dispatchers.IO) { Nucleo.apagar() }
                    Creador.apagar(this@Principal)
                }
                if (olvidar) Cuenta.olvidar(this@Principal, Modelo.correo) else Cuenta.salir()
            }.onSuccess { aviso = ""; if (olvidar) Modelo.olvido() else Modelo.salio() }.onFailure { Modelo.hoja = Hoja.Aviso("No se cerró la sesión", "Revisa tu internet y vuelve a intentarlo.") }
        }
    }

    private fun conCuenta(que: () -> Unit) {
        if (Modelo.sesion) return que()
        luego = que
        conectar(callado = false)
    }

    // el guion

    override fun abrir() = archivos.launch(arrayOf("text/*", "application/octet-stream"))

    private fun leer(u: Uri) {
        lifecycleScope.launch {
            Modelo.cargar(applicationContext)
            val (nombre, datos) = withContext(Dispatchers.IO) {
                runCatching {
                    val n = contentResolver.query(u, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { if (it.moveToFirst()) it.getString(0) else null }
                    n.orEmpty() to contentResolver.openInputStream(u)?.use { e -> e.readNBytesHasta(TOPE + 1) }
                }.getOrDefault("" to null)
            }
            val md = nombre.endsWith(".md", true) || nombre.endsWith(".markdown", true)
            fun no(t: String, d: String) { Modelo.hoja = Hoja.Aviso(t, d) }
            if (!md && !nombre.endsWith(".txt", true)) return@launch no("No pude abrir este archivo", "«$nombre» no es TXT ni MD.")
            if (datos == null) return@launch no("No pude abrir este archivo", "Si está en la nube, descárgalo primero a tu teléfono.")
            if (datos.size > TOPE) return@launch no("El archivo es muy grande", "Puede pesar hasta 2 MB.")
            val j = withContext(Dispatchers.Default) { JSONObject(Nucleo.abrir(datos, md)) }
            if (j.has("fallo")) return@launch no("No pude leer este archivo", "Por dentro no es texto. Guárdalo otra vez como TXT.")
            val titulo = j.getString("quitado")
            if (Modelo.poner(j.getString("texto"), nombre, titulo.take(60), titulo)) adelantar() else no("Este archivo está vacío", "Elige otro o escribe el guion aquí.")
        }
    }

    override fun escrito(t: String) {
        if (t.isBlank()) return Modelo.ir(Vista.Traer)
        val cambio = t.trim() != Modelo.texto
        lifecycleScope.launch { if (Modelo.poner(t) && cambio) adelantar() }
    }

    override fun escribir() {
        lifecycleScope.launch {
            if (!Modelo.aMedias) Modelo.otro() // que no aparezca escrito el guion de ejemplo
            Modelo.ir(Vista.Escribir)
        }
    }

    override fun ejemplo(unaVoz: Boolean) {
        lifecycleScope.launch { if (unaVoz) Modelo.poner(EJEMPLO_UNA, "Ejemplo, la casa", "La casa") else Modelo.poner(EJEMPLO, "Ejemplo, la foto", "La foto") }
    }
    override fun abrirProyecto(p: Proyecto) { lifecycleScope.launch { Modelo.abrir(p) } }

    override fun borrarDeDrive(p: Proyecto) = conCuenta {
        if (Modelo.borrando) return@conCuenta
        Modelo.borrando = true
        lifecycleScope.launch {
            val cod = try {
                Cuenta.llave(this@Principal)
                withContext(Dispatchers.IO) { JSONObject(Nucleo.borrar(p.id)) }.optString("fallo")
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                when {
                    e is Cuenta.FaltaPermiso || e is Cuenta.Rechazado -> "FALTA_PERMISO"
                    (e as? ApiException)?.statusCode == CommonStatusCodes.NETWORK_ERROR -> "RED"
                    else -> "SIN_SESION"
                }
            } finally {
                Modelo.borrando = false
            }
            if (cod.isEmpty()) {
                Modelo.quitar(p, deDrive = true)
                if (Modelo.hoja == Hoja.Eliminar(p)) Modelo.hoja = null
            } else {
                if (cod in listOf("SIN_SESION", "FALTA_PERMISO")) Modelo.sesion = false
                val (t, d) = if (cod in listOf("RED", "SIN_SESION", "FALTA_PERMISO")) mal(cod) else "Drive no la pudo eliminar" to "La carpeta sigue en tu Drive y el proyecto en tu lista. Prueba otra vez en un rato."
                Modelo.hoja = Hoja.Aviso(t, d)
            }
        }
    }

    override fun otro() { lifecycleScope.launch { Modelo.otro() } }

    /** Enciende la máquina mientras la persona revisa las voces. Solo con un guion suyo recién puesto. */
    private fun adelantar() { if (Modelo.preparar && Modelo.sesion && Modelo.vioBienvenida) Creador.preparar(this) }

    // crear

    override fun seguirLargo() = conCuenta { conNotas { Creador.seguir(this) } }

    override fun generar() {
        if (Modelo.largo?.texto == Modelo.texto && Modelo.hoja != Hoja.LargoAMedias) { Modelo.hoja = Hoja.LargoAMedias; return }
        if (!Modelo.vioOpciones && Modelo.hoja != Hoja.Opciones) { Modelo.hoja = Hoja.Opciones; return }
        val primera = !Modelo.vioOpciones
        Modelo.vio("vioOpciones")
        Modelo.hoja = null
        conCuenta {
            conNotas {
                Creador.crear(this, Modelo.encargo(), Modelo.guion.ahora.sumOf { it.letras })
                if (primera) Modelo.hoja = Hoja.Foco
            }
        }
    }

    override fun sigueAlSalir() = getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(packageName)

    /** Abre la pregunta de Android. Se pide aquí y no al entrar, que es cuando se entiende para qué sirve. */
    @SuppressLint("BatteryLife") // hace falta para que el trabajo no se congele al salir
    override fun seguirAlSalir() {
        val pide = Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, "package:$packageName".toUri())
        if (runCatching { startActivity(pide) }.isFailure) runCatching { startActivity(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS)) }
    }

    /** Para avisar al terminar. Si dice que no, los audios se crean igual. */
    private fun conNotas(que: () -> Unit) {
        if (Build.VERSION.SDK_INT < 33 || checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED) return que()
        trasNotas = que
        notas.launch(Manifest.permission.POST_NOTIFICATIONS)
    }

    override fun reintentar() {
        if (Modelo.fallo in listOf("SIN_SESION", "FALTA_PERMISO")) Modelo.sesion = false
        conCuenta { Creador.reintentar(this) }
    }

    override fun repetir(f: FraseHecha, texto: String, tono: String) {
        val e = Modelo.arreglo(f, texto, tono) ?: return
        conCuenta { Creador.crear(this, e, texto.length) }
    }

    override fun apagar() = Creador.apagar(this)

    /** La primera vez hay que darle permiso a Fabelira para instalar su propia versión nueva. */
    override fun actualizar() {
        if (!packageManager.canRequestPackageInstalls()) {
            trasPermiso = true // al volver sigue sola
            runCatching { startActivity(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, "package:$packageName".toUri())) }
            return
        }
        MainScope().launch { Actualizar.instalar(applicationContext) } // sigue aunque se gire la pantalla o se salga un momento
    }

    // los audios

    /** Abre la carpeta en la app de Drive con la misma cuenta de Fabelira, sin preguntar cuál. Si no está esa app, en el navegador. */
    override fun drive() {
        val i = Intent(Intent.ACTION_VIEW, Modelo.enlace.toUri())
        runCatching { startActivity(Intent(i).setPackage("com.google.android.apps.docs").putExtra("accountName", Modelo.correo)) }
            .recoverCatching { startActivity(i) }
    }
    override fun enlace() = copiar(Modelo.enlace)
    override fun copiar(t: String) = getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("Fabelira", t))

    override fun oirAudio(a: Audio) = Sonido.drive(this, a.id) { Modelo.hoja = Hoja.Aviso("No pude reproducirlo", "Revisa tu internet o ábrelo en Drive.") }

    override fun oirFrase(f: FraseHecha) {
        if (Sonido.cual == "frase-${f.n}") return Sonido.parar()
        lifecycleScope.launch { Modelo.frase(f.n, this@Principal)?.let { Sonido.archivo(this@Principal, "frase-${f.n}", it.path) {} } }
    }

    companion object {
        private const val TOPE = 2_000_000
        @Volatile var aLaVista = false
    }
}

/** Lee como mucho `n` bytes: un archivo enorme no llena la memoria. */
private fun java.io.InputStream.readNBytesHasta(n: Int): ByteArray {
    val s = java.io.ByteArrayOutputStream()
    val b = ByteArray(64 * 1024)
    while (s.size() < n) { val k = read(b, 0, minOf(b.size, n - s.size())); if (k < 0) break; s.write(b, 0, k) }
    return s.toByteArray()
}
