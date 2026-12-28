package app.fabelira

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.os.Build
import android.os.SystemClock
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import org.json.JSONObject

/**
 * Versiones nuevas, publicadas en GitHub. No manda ningún dato: solo lee una ficha pública. La app se cambia a sí misma, sin perder la cuenta
 * ni los proyectos. Android rechaza el archivo si no lleva la misma firma, así que nadie puede colar una versión falsa.
 */
object Actualizar {
    class Nueva(val version: String, val sha: String, val bytes: Long, val novedades: List<String>) {
        val megas get() = "${(bytes + 500_000) / 1_000_000} MB"
    }

    var nueva by mutableStateOf<Nueva?>(null)
        private set
    /** De 0 a 1 mientras se descarga; 1 mientras Android la instala. */
    var va by mutableStateOf<Float?>(null)
        private set
    var fallo by mutableStateOf("")
    enum class Estado { Mirando, AlDia, SinSaber }
    var estado by mutableStateOf(Estado.Mirando)
        private set
    private var miro = 0L

    /** Al abrir la app y, si se queda abierta, cada seis horas. La de pruebas no tiene sitio donde mirar. */
    suspend fun buscar(ya: Boolean = false) {
        val ahora = SystemClock.elapsedRealtime()
        if (BuildConfig.SITIO.isEmpty() || va != null || !ya && miro != 0L && ahora - miro < 6 * 3_600_000) return
        miro = ahora
        estado = Estado.Mirando
        try {
            val j = withContext(Dispatchers.IO) {
                val r = abre("${BuildConfig.SITIO}/latest/download/Fabelira-android.json")
                try { JSONObject(r.inputStream.use { it.readBytes().decodeToString() }) } finally { r.disconnect() }
            }
            val n = j.getJSONArray("novedades")
            nueva = if (j.getLong("codigo") <= BuildConfig.VERSION_CODE) null
            else Nueva(j.getString("version"), j.getString("sha256"), j.getLong("bytes"), List(n.length()) { n.getString(it) })
            estado = Estado.AlDia
        } catch (e: CancellationException) {
            estado = Estado.SinSaber
            miro = 0
            throw e
        } catch (_: Exception) {
            estado = Estado.SinSaber
            miro = 0 // sin internet no pasa nada: se mira la próxima vez
        }
    }

    suspend fun instalar(c: Context) {
        val n = nueva ?: return
        if (va != null) return
        va = 0f
        fallo = ""
        val instalador = c.packageManager.packageInstaller
        var sesion = 0
        try {
            // al instalarse, la app se cierra: no puede quedar una máquina encendida
            if (Modelo.maquina !is Maquina.Apagada) {
                Creador.apagar(c)
                withTimeoutOrNull(30_000) { while (Modelo.maquina !is Maquina.Apagada) delay(200) } ?: throw IOException("la máquina no se apagó")
            }
            withContext(Dispatchers.IO) {
                instalador.mySessions.forEach { runCatching { instalador.abandonSession(it.sessionId) } } // descargas a medias de otras veces
                sesion = instalador.createSession(PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL).apply {
                    setAppPackageName(c.packageName)
                    setSize(n.bytes)
                    if (Build.VERSION.SDK_INT >= 31) setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
                })
                instalador.openSession(sesion).use { s ->
                    val resumen = MessageDigest.getInstance("SHA-256")
                    val r = abre("${BuildConfig.SITIO}/download/v${n.version}/Fabelira-android.apk")
                    try {
                        s.openWrite("fabelira", 0, n.bytes).use { sale ->
                            r.inputStream.use { entra ->
                                val b = ByteArray(64 * 1024)
                                var lleva = 0L
                                while (true) {
                                    ensureActive()
                                    val k = entra.read(b)
                                    if (k < 0) break
                                    lleva += k
                                    if (lleva > n.bytes) throw IOException("pesa más de lo anunciado")
                                    sale.write(b, 0, k)
                                    resumen.update(b, 0, k)
                                    va = lleva * .99f / n.bytes
                                }
                            }
                            s.fsync(sale)
                        }
                    } finally {
                        r.disconnect()
                    }
                    if (resumen.digest().joinToString("") { "%02x".format(it) } != n.sha) throw IOException("llegó dañado")
                    va = 1f
                    // Android rellena la respuesta, así que tiene que poder cambiarse; solo llega a esta app
                    val cambia = if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0
                    s.commit(PendingIntent.getBroadcast(c, sesion, Intent(c, Instalada::class.java), cambia or PendingIntent.FLAG_UPDATE_CURRENT).intentSender)
                }
            }
        } catch (e: Exception) {
            runCatching { instalador.abandonSession(sesion) }
            va = null
            if (e is CancellationException) throw e
            fallo = "No se pudo descargar. Revisa tu internet y vuelve a intentarlo."
        }
    }

    /** Lo que contesta Android. Si se instaló, la app ya se cerró y esto no llega a verse. */
    class Instalada : BroadcastReceiver() {
        override fun onReceive(c: Context, i: Intent) {
            when (i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
                PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                    @Suppress("DEPRECATION") val pregunta = i.getParcelableExtra<Intent>(Intent.EXTRA_INTENT)
                    if (pregunta != null) c.startActivity(pregunta.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) else va = null
                }
                PackageInstaller.STATUS_SUCCESS, PackageInstaller.STATUS_FAILURE_ABORTED -> va = null
                PackageInstaller.STATUS_FAILURE_STORAGE -> { va = null; fallo = "No hay espacio en el teléfono. Libera un poco y vuelve a intentarlo." }
                else -> { va = null; fallo = "Android no pudo instalarla. Vuelve a intentarlo." }
            }
        }
    }

    private fun abre(u: String): HttpURLConnection {
        val r = URL(u).openConnection() as HttpURLConnection
        r.connectTimeout = 15_000
        r.readTimeout = 30_000
        if (r.responseCode == 200) return r
        r.disconnect()
        throw IOException("GitHub ${r.responseCode}")
    }
}
