package app.fabelira

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.media.MediaPlayer
import android.media.MediaDataSource
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.neverEqualPolicy
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.io.IOException
import java.io.RandomAccessFile
import java.net.HttpURLConnection
import java.net.URL
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.concurrent.thread
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.log10
import kotlin.math.pow
import kotlin.math.sin

private val TIPO = AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).setContentType(AudioAttributes.CONTENT_TYPE_SPEECH).build()
const val BANDAS = 17

/** Un solo reproductor: al tocar otro audio se calla el anterior. */
object Sonido {
    private var suena: MediaPlayer? = null
    private var soltar: (() -> Unit)? = null
    /** Qué está sonando, para dibujar la pausa en su botón. */
    var cual by mutableStateOf("")
        private set
    var cargando by mutableStateOf(false)
        private set

    /** Está en pausa, pero recuerda por dónde iba. */
    var pausado by mutableStateOf(false)
        private set
    /** Por dónde va y cuánto dura, en segundos. */
    var va by mutableFloatStateOf(0f)
        private set
    var dura by mutableFloatStateOf(0f)
        private set
    /** Lo que suena en este instante, de los graves a los agudos, de 0 a 1. Cambia 30 veces por segundo. */
    var bandas by mutableStateOf(FloatArray(BANDAS), neverEqualPolicy())
        private set
    val oyendo get() = cual.isNotEmpty() && !cargando && !pausado

    private val alcance = MainScope()
    private var sigue: Job? = null
    private var abriendo: Job? = null
    private var puente: Puente? = null

    fun parar() {
        abriendo?.cancel()
        abriendo = null
        sigue?.cancel()
        bandas = FloatArray(BANDAS)
        pausado = false
        va = 0f
        dura = 0f
        puente?.close()
        puente = null
        suena?.release()
        suena = null
        soltar?.invoke()
        soltar = null
        cual = ""
        cargando = false
    }

    /** Pausa si se puede seguir después; lo demás son frases cortas y se paran. */
    fun descansa() {
        val m = suena
        if (puente == null || m == null || cargando) return parar()
        if (pausado) return
        runCatching { m.pause() }
        pausado = true
    }

    private fun continua() {
        runCatching { suena?.start() }
        pausado = false
    }

    /** Salta a otro momento. `parte`: de 0 a 1. */
    fun salta(id: String, parte: Float) {
        val m = suena ?: return
        if (cual != id || cargando || puente == null) return
        runCatching { m.seekTo((parte.coerceIn(0f, .995f) * m.duration).toLong(), MediaPlayer.SEEK_CLOSEST) }
        va = parte * dura
    }

    /** Mientras suena, mira por dónde va y qué frecuencias tiene la voz en ese punto. No usa el micrófono: lee el propio audio. */
    private fun sigue(p: Puente) {
        val m = suena ?: return
        dura = runCatching { m.duration / 1000f }.getOrDefault(0f)
        sigue = alcance.launch {
            val oido = Espectro()
            while (suena === m) {
                val ahora = runCatching { m.currentPosition / 1000f }.getOrDefault(va)
                if (!pausado) va = ahora
                val nuevas = if (pausado) null else withContext(Dispatchers.IO) { p.trozo(ahora, oido.muestras)?.let(oido::mide) }
                bandas = FloatArray(BANDAS) {
                    val x = nuevas?.get(it) ?: 0f
                    // sube rápido y baja con suavidad, como los medidores de sonido
                    if (x > bandas[it]) bandas[it] + (x - bandas[it]) * .65f else bandas[it] + (x - bandas[it]) * .22f
                }
                if (pausado && bandas.all { it < .01f }) { snapshotFlow { pausado }.first { !it } }
                delay(33)
            }
        }
    }

    private fun toca(c: Context, id: String, mal: () -> Unit, pone: MediaPlayer.() -> Unit) {
        val habia = cual
        parar()
        if (habia == id) return
        val m = MediaPlayer()
        suena = m
        cual = id
        cargando = true
        fun fallo() { if (suena === m) { parar(); mal() } }
        runCatching {
            m.setAudioAttributes(TIPO)
            m.pone()
            m.setOnPreparedListener { cargando = false; it.start(); puente?.let(::sigue) }
            m.setOnCompletionListener { if (suena === m) parar() }
            m.setOnErrorListener { _, _, _ -> fallo(); true }
            m.prepareAsync()
        }.onFailure { return fallo() }
        pideFoco(c.applicationContext)
    }

    /** Pide silencio a las demás apps mientras suena. */
    private fun pideFoco(c: Context) {
        soltar?.invoke()
        val a = c.getSystemService(AudioManager::class.java)
        val pide = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT).setAudioAttributes(TIPO)
            .setOnAudioFocusChangeListener { if (it < 0) descansa() }.build()
        a.requestAudioFocus(pide)
        soltar = { a.abandonAudioFocusRequest(pide) }
    }

    /** La misma muestra que en las computadoras y en la página web, en el idioma elegido. */
    fun voz(c: Context, voz: String) = toca(c, "voz-$voz", {}) { c.assets.openFd("$voz-${Modelo.idiomaVoces}.ogg").use { setDataSource(it.fileDescriptor, it.startOffset, it.length) } }

    fun archivo(c: Context, id: String, ruta: String, mal: () -> Unit) = toca(c, id, mal) { setDataSource(ruta) }

    /** Suena desde el Drive de la persona a medida que llega. Lo que ya llegó queda un tiempo en la memoria temporal, por si lo repite. */
    fun drive(c: Context, id: String, mal: () -> Unit) {
        val app = c.applicationContext
        if (cual == id && puente != null && !cargando) { if (pausado) { pideFoco(app); continua() } else descansa(); return }
        if (cual == id) return parar()
        parar()
        cual = id
        cargando = true
        abriendo = alcance.launch {
            val f = runCatching { Puente.abre(app, id) }.getOrElse {
                if (it is CancellationException) throw it
                parar()
                return@launch mal()
            }
            cual = ""
            toca(app, id, mal) { puente = f; setDataSource(f) }
        }
    }
}

/**
 * Entrega al reproductor un audio de Drive mientras todavía está llegando. Lo que llega pasa por un archivo sin nombre: Android
 * lo borra solo al dejar de usarlo, aunque la app se cierre de golpe. En el teléfono no queda ninguna copia.
 */
private class Puente(archivo: File, private val total: Long, red: HttpURLConnection) : MediaDataSource() {
    private val candado = Object()
    private var llego = 0L
    @Volatile private var fin = false
    private var cerrado = false
    private val lee = RandomAccessFile(archivo, "rw").also { archivo.delete() }

    init {
        thread(name = "drive") {
            runCatching {
                red.inputStream.use { e ->
                    val b = ByteArray(64 * 1024)
                    while (!fin) {
                        val n = e.read(b)
                        if (n < 0) break
                        synchronized(candado) {
                            if (!cerrado) {
                                lee.seek(llego)
                                lee.write(b, 0, n)
                                llego += n
                            }
                            candado.notifyAll()
                        }
                    }
                }
            }
            red.disconnect()
            synchronized(candado) { fin = true; candado.notifyAll() }
        }
    }

    override fun getSize() = total

    private var empieza = 0L // donde acaban los datos del WAV y empieza el sonido
    private var porSegundo = 48000

    /** Las muestras que suenan justo en ese segundo, si ya llegaron. Los audios son siempre WAV de un canal y 16 bits. */
    fun trozo(seg: Float, en: FloatArray): FloatArray? = synchronized(candado) {
        runCatching {
            if (empieza == 0L) {
                val b = ByteArray(minOf(4096, llego).toInt())
                lee.seek(0)
                lee.readFully(b)
                val i = String(b, Charsets.ISO_8859_1).indexOf("data")
                if (i < 0) return null
                empieza = i + 8L
                porSegundo = ByteBuffer.wrap(b).order(ByteOrder.LITTLE_ENDIAN).getInt(24)
            }
            val b = ByteArray(en.size * Espectro.SALTO * 2)
            val desde = (empieza + (seg * porSegundo).toLong() * 2 - b.size / 2).coerceAtLeast(empieza)
            if (desde + b.size > llego) return null
            lee.seek(desde - (desde - empieza) % 2)
            lee.readFully(b)
            val s = ByteBuffer.wrap(b).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer()
            for (i in en.indices) {
                var x = 0f
                for (k in 0 until Espectro.SALTO) x += s.get(i * Espectro.SALTO + k)
                en[i] = x / Espectro.SALTO / 32768
            }
            en
        }.getOrNull()
    }

    override fun readAt(desde: Long, b: ByteArray, en: Int, n: Int): Int {
        if (desde >= total) return -1
        synchronized(candado) {
            while (!fin && llego <= desde) candado.wait()
            if (cerrado || llego <= desde) return -1
            lee.seek(desde)
            return lee.read(b, en, minOf(n.toLong(), llego - desde).toInt())
        }
    }

    /** Suelta a quien esté esperando datos. Hay que llamarlo antes de soltar el reproductor, o este espera a la red. */
    override fun close() {
        synchronized(candado) {
            fin = true
            cerrado = true
            lee.close()
            candado.notifyAll()
        }
    }

    companion object {
        suspend fun abre(c: Context, id: String): Puente = withContext(Dispatchers.IO) {
            File(c.cacheDir, "oidos").deleteRecursively() // las copias que guardaban las versiones anteriores
            var r = pide(id)
            if (r.responseCode == 401 || r.responseCode == 403) {
                // la llave pudo caducar: se renueva y se prueba una vez más
                r.disconnect()
                Cuenta.llave(c, nueva = true)
                r = pide(id)
            }
            if (r.responseCode != 200 || r.contentLengthLong <= 0) { r.disconnect(); throw IOException("Drive ${r.responseCode}") }
            Puente(File.createTempFile("oir", null, c.cacheDir), r.contentLengthLong, r)
        }

        private fun pide(id: String) = (URL("https://www.googleapis.com/drive/v3/files/$id?alt=media").openConnection() as HttpURLConnection).apply {
            connectTimeout = 15_000
            readTimeout = 30_000
            setRequestProperty("Authorization", "Bearer ${Cuenta.llave}")
            setRequestProperty("Accept-Encoding", "identity")
        }
    }
}

/** Separa un instante de voz en graves, medios y agudos (transformada rápida de Fourier). */
class Espectro {
    val muestras = FloatArray(N)
    private val re = FloatArray(N)
    private val im = FloatArray(N)
    private val ventana = FloatArray(N) { .5f - .5f * cos(2 * PI * it / N).toFloat() }

    fun mide(x: FloatArray): FloatArray {
        for (i in 0 until N) { // en el orden que pide la transformada
            val j = Integer.reverse(i) ushr (32 - LOG)
            re[j] = x[i] * ventana[i]
            im[j] = 0f
        }
        var largo = 2
        while (largo <= N) {
            val mitad = largo / 2
            for (k in 0 until mitad) {
                val a = -2 * PI * k / largo
                val c = cos(a).toFloat()
                val s = sin(a).toFloat()
                for (i in k until N step largo) {
                    val r = re[i + mitad] * c - im[i + mitad] * s
                    val m = re[i + mitad] * s + im[i + mitad] * c
                    re[i + mitad] = re[i] - r
                    im[i + mitad] = im[i] - m
                    re[i] += r
                    im[i] += m
                }
            }
            largo *= 2
        }
        return FloatArray(BANDAS) { b ->
            val desde = borde(b)
            val hasta = maxOf(borde(b + 1), desde + 1)
            var mayor = 0f
            for (i in desde until hasta) mayor = maxOf(mayor, re[i] * re[i] + im[i] * im[i])
            // cada tono se compara con lo fuerte que suele sonar en una voz (medido en audios reales); los agudos son mucho más flojos
            val suele = if (b < 3) -14 + b * .7f else if (b < 8) -12 - (b - 3) * 2f else -22 - (b - 8) * 1.75f
            val db = 10 * log10(mayor / (N * N / 16f) + 1e-9f) - suele
            ((db + 30) / 30).coerceIn(0f, 1f).pow(1.5f)
        }
    }

    companion object {
        private const val LOG = 9
        private const val N = 1 shl LOG
        /** Se promedian de 4 en 4: para dibujar la voz bastan 12.000 muestras por segundo. */
        const val SALTO = 4
        /** De 80 a 5.200 Hz, en pasos iguales para el oído. */
        private fun borde(b: Int) = (80 * (5200f / 80).pow(b / BANDAS.toFloat()) / (12_000f / N)).toInt().coerceIn(1, N / 2)
    }
}
