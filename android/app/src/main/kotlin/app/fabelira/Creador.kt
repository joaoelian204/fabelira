package app.fabelira

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.drawable.Icon
import android.os.Build
import android.os.PowerManager
import android.text.format.DateFormat
import android.util.Log
import android.widget.RemoteViews
import androidx.core.content.edit
import androidx.core.graphics.ColorUtils
import androidx.core.graphics.drawable.toBitmap
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.cancel
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.File
import java.util.Date
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin

/** Mantiene vivo el trabajo con la pantalla apagada. Solo existe mientras hay una máquina encendida. */
class Creador : Service() {
    private val alcance = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val avisos by lazy { getSystemService(NotificationManager::class.java) }
    private val despierto by lazy { getSystemService(PowerManager::class.java).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "fabelira:crear").apply { setReferenceCounted(false) } }
    private var tarea: Job? = null
    private var espera: Job? = null
    private var llaves: Job? = null
    private var preparando = false
    private var cerrando = false
    private var cancelado = false
    private var caliente = false

    override fun onBind(i: Intent?) = null

    override fun onStartCommand(i: Intent?, f: Int, id: Int): Int {
        avisos.createNotificationChannel(NotificationChannel(TRABAJO, "Mientras se crean", NotificationManager.IMPORTANCE_LOW))
        avisos.createNotificationChannel(NotificationChannel(LISTO, "Cuando terminan", NotificationManager.IMPORTANCE_DEFAULT))
        frente(if (i?.action == APAGAR) "Apagando tu máquina" else if (encargo != null) "Creando tus audios" else "Preparando tu máquina")
        when (i?.action) {
            // si la máquina se está preparando, el encargo espera a que esté lista
            CREAR -> if (libre()) trabaja()
            PREPARAR -> if (libre()) { if (Modelo.maquina is Maquina.Apagada) { preparando = true; trabaja() } else esperar() }
            APAGAR -> {
                encargo = null
                cancelado = true
                Nucleo.cancelar()
                if (Modelo.vista == Vista.Creando) Modelo.volver()
                if (Modelo.maquina !is Maquina.Apagada) Modelo.maquina = Maquina.Apagando
                if (libre()) { espera?.cancel(); alcance.launch { cerrar() } }
            }
            else -> if (libre()) cerrarYa()
        }
        return START_NOT_STICKY
    }

    private fun libre() = tarea?.isActive != true && !cerrando

    private fun trabaja() {
        espera?.cancel()
        getSystemService(AlarmManager::class.java).cancel(enPunto)
        cancelado = false
        avisos.cancel(2) // el aviso de los audios anteriores
        Modelo.maquina = if (preparando) Maquina.Preparando else Maquina.Trabajando
        alarma(this, null)
        despierto.acquire(3 * 60 * 60 * 1000L)
        if (llaves?.isActive != true) llaves = alcance.launch {
            // la llave de Google dura una hora
            while (true) { delay(40 * 60 * 1000L); runCatching { Cuenta.llave(this@Creador, nueva = true) } }
        }
        tarea = alcance.launch {
            getSharedPreferences("fabelira", MODE_PRIVATE).edit { putBoolean(PENDIENTE, true) }
            var seguir = true
            if (preparando) {
                preparando = false
                val r = pide { Nucleo.preparar(Modelo.emocion) }
                if (!cancelado) Modelo.maquina = Maquina.Trabajando
                seguir = !r.has("fallo")
                caliente = seguir
            }
            while (true) {
                val e = encargo ?: break
                encargo = null
                cancelado = false
                Modelo.maquina = Maquina.Trabajando
                frente("Creando tus audios")
                seguir = crear(e)
                caliente = seguir
            }
            if (seguir) esperar() else cerrar()
        }
    }

    private suspend fun crear(e: String): Boolean {
        val j = JSONObject(e)
        val repite = j.has("repetir")
        withContext(Dispatchers.IO) { ponVoces(j) }
        val muestra = alcance.launch { mostrarAvance() }
        val r = try { pide { Nucleo.hacer(e, Modelo.carpeta.path) } } finally { muestra.cancel() }
        withContext(Dispatchers.IO) { Modelo.carpeta.listFiles().orEmpty().forEach { if (it.name != "ultimo.zip") it.delete() } }
        // si ya canceló, da igual con qué error terminó lo que estaba en marcha
        val cod = if (cancelado && r.has("fallo")) "CANCELADO" else r.optString("fallo")
        when (cod) {
            "" -> Modelo.termino(r, repite)
            "CANCELADO" -> {} // la pantalla ya volvió al guion
            else -> Modelo.fallo(cod)
        }
        if (!Principal.aLaVista && cod != "CANCELADO") {
            val bien = cod.isEmpty()
            avisos.notify(2, nota(if (bien) "Tus audios están listos" else "No se pudieron crear los audios", LISTO, bien)
                .setContentText(if (bien) "Toca para escucharlos" else "Toca para ver qué pasó").setAutoCancel(true).build())
        }
        return cod.isEmpty()
    }

    /** Saca de la app solo las grabaciones de las voces que se van a usar. */
    private fun ponVoces(j: JSONObject) {
        val ids = j.getJSONObject("voces").let { v -> if (j.has("repetir")) v.keys().asSequence().toSet() else v.keys().asSequence().map { v.getString(it) }.toSet() }
        for (n in assets.list("").orEmpty()) {
            if (n.substringBefore('.').substringBefore('-') in ids) assets.open(n).use { e -> File(Modelo.carpeta, n).outputStream().use { e.copyTo(it) } }
        }
    }

    /** Pide algo al cerebro y va pasando sus avisos a la pantalla hasta que termina. */
    private suspend fun pide(que: () -> String): JSONObject = try {
        Avance.limpia(caliente)
        Cuenta.llave(this, nueva = true)
        if (cancelado) JSONObject().put("fallo", "CANCELADO") else coroutineScope {
            val r = async(Dispatchers.IO) { JSONObject(que()) }
            while (true) {
                val a = withContext(Dispatchers.IO) { Nucleo.aviso() }
                if (a.isEmpty()) { if (r.isCompleted) break else continue }
                val j = JSONObject(a)
                if (j.getString("ev") == "fin") break
                if (j.has("porque")) Log.i("Fabelira", "Google no da máquina: ${j.getString("porque")}")
                if (j.getString("ev") == "tanda") Modelo.tanda(j) else Avance.aviso(j)
            }
            r.await()
        }
    } catch (e: Exception) {
        JSONObject().put("fallo", if (e is Cuenta.FaltaPermiso || e is Cuenta.Rechazado) "SIN_SESION" else "RED")
    }

    /** La máquina queda lista un rato para el siguiente audio. El teléfono solo espera: no pregunta nada por internet. */
    private fun esperar() {
        if (espera?.isActive == true) return
        val hasta = System.currentTimeMillis() + ESPERA
        Modelo.maquina = Maquina.Lista(hasta)
        Avance.limpia(true)
        llaves?.cancel()
        // el teléfono puede dormir: la alarma lo despierta para apagar
        if (despierto.isHeld) despierto.release()
        alarma(this, hasta)
        getSystemService(AlarmManager::class.java).setExact(AlarmManager.RTC_WAKEUP, hasta, "fabelira:apagar", enPunto, null)
        val apaga = PendingIntent.getService(this, 1, Intent(this, Creador::class.java).setAction(APAGAR), PendingIntent.FLAG_IMMUTABLE)
        avisos.notify(1, nota("Tu máquina está lista", TRABAJO).setOngoing(true).setContentText("Se apaga sola a las ${hora(this, hasta)}")
            .addAction(Notification.Action.Builder(Icon.createWithResource(this, R.drawable.ic_apagar), "Apagar ahora", apaga).build()).build())
        espera = alcance.launch { delay(ESPERA + 5000); vencio() }
    }

    /** La hora justa, mientras el servicio vive. No pide ningún permiso; la otra alarma es el respaldo. */
    private val enPunto = AlarmManager.OnAlarmListener { alcance.launch { vencio() } }

    /** La alarma puede sonar un poco antes o después. */
    private suspend fun vencio() {
        val hasta = (Modelo.maquina as? Maquina.Lista)?.hasta ?: return
        if (System.currentTimeMillis() < hasta - 60_000) return
        if (!cerrando) alcance.launch { cerrar() }.join()
    }

    private suspend fun cerrar() {
        if (cerrando) return
        cerrando = true
        getSystemService(AlarmManager::class.java).cancel(enPunto)
        despierto.acquire(60_000)
        caliente = false
        Modelo.maquina = Maquina.Apagada
        Avance.limpia(false)
        if (withContext(Dispatchers.IO) { Nucleo.apagar() }) apagada(this) else alarma(this, System.currentTimeMillis() + 60_000)
        cerrando = false
        // mientras se apagaba pudo llegar otro encargo
        if (encargo != null) trabaja() else cerrarYa()
    }

    private fun cerrarYa() {
        if (despierto.isHeld) despierto.release()
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    private fun frente(t: String) {
        val n = nota(t, TRABAJO).setOngoing(true).build()
        if (Build.VERSION.SDK_INT >= 29) startForeground(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC) else startForeground(1, n)
    }

    /** El porcentaje en la notificación. Solo la cambia cuando sube el número y hay alguien que pueda verla. */
    private suspend fun mostrarAvance() {
        val pantalla = getSystemService(PowerManager::class.java)
        var antes = -1
        while (true) {
            val p = (Avance.parte() * 100).roundToInt()
            if (cancelado) return
            if (p != antes && pantalla.isInteractive) {
                antes = p
                val dibujo = onda(p / 100f)
                fun vista(cual: Int) = RemoteViews(packageName, cual).apply {
                    setTextViewText(R.id.titulo, "Creando tus audios, $p %")
                    setImageViewBitmap(R.id.onda, dibujo)
                }
                avisos.notify(1, nota("Creando tus audios, $p %", TRABAJO).setOngoing(true).setOnlyAlertOnce(true).setStyle(Notification.DecoratedCustomViewStyle())
                    .setCustomContentView(vista(R.layout.aviso_corto))
                    .setCustomBigContentView(vista(R.layout.aviso_largo).apply { setTextViewText(R.id.falta, cuantoFalta(Avance.falta())) }).build())
            }
            delay(2000)
        }
    }

    /** La misma onda de la app, llena hasta donde va. Cada vez sale un poco distinta, como una voz. */
    private fun onda(parte: Float): Bitmap {
        val b = Bitmap.createBitmap(600, 60, Bitmap.Config.ARGB_8888)
        val c = Canvas(b)
        val pinta = Paint(Paint.ANTI_ALIAS_FLAG)
        val n = 60
        for (i in 0 until n) {
            val f = (i + .5f) / n
            val lleno = f <= parte
            val forma = .2f + .6f * abs(sin(i * .9f)) * abs(cos(i * .31f)) + .2f * abs(sin(i * 1.7f))
            val alto = 60 * (forma * if (lleno) 1 + .35f * sin(parte * 100 * 1.9f + i * 53 % 17) else .7f).coerceIn(.1f, 1f)
            pinta.color = if (lleno) ColorUtils.blendARGB(0xFFFFC56B.toInt(), 0xFFFF6B57.toInt(), f) else 0x668A8FA3
            c.drawRoundRect(i * 10 + 2f, (60 - alto) / 2, i * 10 + 8f, (60 + alto) / 2, 3f, 3f, pinta)
        }
        return b
    }

    private val logo by lazy { getDrawable(R.drawable.logo_app)!!.toBitmap(144, 144) }

    private fun nota(t: String, canal: String, audios: Boolean = false): Notification.Builder {
        val abre = PendingIntent.getActivity(this, if (audios) 1 else 0, Intent(this, Principal::class.java).putExtra(VER_AUDIOS, audios), PendingIntent.FLAG_IMMUTABLE)
        return Notification.Builder(this, canal).setSmallIcon(R.drawable.ic_marca).setLargeIcon(logo).setColor(0xFFFFC56B.toInt()).setContentTitle(t).setContentIntent(abre)
    }

    /** Android deja un máximo de seis horas al día: se corta con orden, apagando la máquina. */
    override fun onTimeout(id: Int, tipo: Int) {
        encargo = null
        Nucleo.cancelar()
        alarma(this, System.currentTimeMillis() + 1000)
        stopSelf()
    }

    override fun onCreate() { activo = this }

    override fun onDestroy() {
        activo = null
        Nucleo.cancelar()
        alcance.cancel()
        Modelo.maquina = Maquina.Apagada
        if (despierto.isHeld) despierto.release()
    }

    companion object {
        const val VER_AUDIOS = "audios"
        private const val TRABAJO = "crear"
        private const val LISTO = "listo"
        private const val CREAR = "crear"
        private const val PREPARAR = "preparar"
        private const val APAGAR = "apagar"
        private const val PENDIENTE = "pendiente"
        const val MINUTOS = 15
        private const val ESPERA = MINUTOS * 60 * 1000L
        @Volatile private var encargo: String? = null
        private var pedido: Pair<String, Int>? = null
        private var activo: Creador? = null

        fun crear(c: Context, e: String, letras: Int) {
            encargo = e
            pedido = e to letras
            Modelo.empezo(letras, e)
            manda(c, CREAR)
        }

        /** Lo que quedó pendiente de un guion largo. */
        fun seguir(c: Context) = Modelo.largo?.let { crear(c, it.resto(), it.letras) }

        /** Lo mismo que falló. Si era un guion largo, desde donde se quedó. */
        fun reintentar(c: Context) = if (Modelo.esDelLargo) seguir(c) else pedido?.let { crear(c, it.first, it.second) } ?: Modelo.volver()

        fun preparar(c: Context) { if (Modelo.maquina is Maquina.Apagada) manda(c, PREPARAR) }
        /** También sirve para cancelar lo que se esté haciendo. */
        fun apagar(c: Context) = manda(c, APAGAR)
        private fun manda(c: Context, que: String) { runCatching { c.startForegroundService(Intent(c, Creador::class.java).setAction(que)) } }

        /** Por si Android cierra la app con la máquina encendida: a esa hora se apaga igual. */
        private fun alarma(c: Context, cuando: Long?) {
            val p = PendingIntent.getBroadcast(c, 0, Intent(c, Apagador::class.java), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
            val a = c.getSystemService(AlarmManager::class.java)
            if (cuando == null) a.cancel(p) else a.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, cuando, p)
        }

        private fun apagada(c: Context) {
            c.getSharedPreferences("fabelira", MODE_PRIVATE).edit { remove(PENDIENTE) }
            alarma(c, null)
        }

        /** Apaga la que quedó de una vez anterior, si quedó alguna. */
        suspend fun repasa(c: Context) {
            activo?.let { if (Modelo.maquina is Maquina.Lista) it.vencio(); return }
            if (Modelo.maquina !is Maquina.Apagada || encargo != null || !c.getSharedPreferences("fabelira", MODE_PRIVATE).getBoolean(PENDIENTE, false)) return
            if (withContext(Dispatchers.IO) { Nucleo.apagar() }) apagada(c)
        }

        fun hora(c: Context, t: Long): String = DateFormat.getTimeFormat(c).format(Date(t))
    }
}

/** El apagado de respaldo. Android lo despierta aunque la app ya no esté abierta. */
class Apagador : BroadcastReceiver() {
    override fun onReceive(c: Context, i: Intent) {
        val fin = goAsync()
        CoroutineScope(Dispatchers.Main).launch {
            runCatching { Cuenta.llave(c.applicationContext); Creador.repasa(c.applicationContext) }
            fin.finish()
        }
    }
}
