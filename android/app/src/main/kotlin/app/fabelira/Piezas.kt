package app.fabelira

import android.provider.Settings
import androidx.annotation.DrawableRes
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.delay
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin

val Fondo = Color(0xFF10121A)
val Panel = Color(0xFF181B26)
val Hondo = Color(0xFF151823)
val Alto = Color(0xFF222635)
val Encima = Color(0xFF2C3145)
val Texto = Color(0xFFF6F1E7)
val Suave = Color(0xFFA5AABD)
val Ambar = Color(0xFFFFC56B)
val Coral = Color(0xFFFF7A5C)
val Verde = Color(0xFF63D9A6)
val Rojo = Color(0xFFFF8D85)
val Tinta = Color(0xFF24100A)
val Elegido = Color(0xFF33262A)
private val Calor = Color(0xFF4A3430)
val DeVoz = Brush.linearGradient(listOf(Ambar, Coral))
private val COLORES = listOf(Ambar, Color(0xFFFF9AB8), Color(0xFF8FC7FF), Color(0xFF8BE0B4), Color(0xFFC9A6FF), Color(0xFFFFAE94))
fun colorDe(quien: Int) = COLORES[quien.coerceAtLeast(0) % COLORES.size]

// Un archivo por grosor: los teléfonos Xiaomi ignoran el grosor de las fuentes variables y salen todas las letras finas
val Manrope = FontFamily(Font(R.font.manrope_normal, FontWeight.Normal), Font(R.font.manrope_negrita, FontWeight.Bold))

fun letra(tam: Int, fuerte: Boolean = false, color: Color = Texto, centro: Boolean = false) = TextStyle(
    color, tam.sp, if (fuerte) FontWeight.Bold else FontWeight.Normal, fontFamily = Manrope,
    lineHeight = (tam * if (tam > 20) 1.2 else 1.4).sp, textAlign = if (centro) TextAlign.Center else TextAlign.Unspecified,
)

@Composable
fun Letra(t: String, tam: Int = 16, m: Modifier = Modifier, fuerte: Boolean = false, color: Color = Texto, centro: Boolean = false, lineas: Int = Int.MAX_VALUE) =
    BasicText(t, m, letra(tam, fuerte, color, centro), maxLines = lineas, overflow = TextOverflow.Ellipsis)

@Composable
fun Icono(@DrawableRes cual: Int, color: Color = Texto, tam: Dp = 22.dp, m: Modifier = Modifier) =
    Image(painterResource(cual), null, m.size(tam), colorFilter = ColorFilter.tint(color))

@Composable
fun Boton(t: String, m: Modifier = Modifier, icono: Int? = null, debajo: String = "", fuerte: Boolean = false, plano: Boolean = false, color: Color = Texto, activo: Boolean = true, toca: () -> Unit) {
    val forma = RoundedCornerShape(20.dp)
    val tinta = if (fuerte) Tinta else color
    val fondo = if (fuerte) Modifier.background(DeVoz, alpha = if (activo) 1f else .5f) else if (plano) Modifier else Modifier.background(Alto)
    Row(
        m.fillMaxWidth().heightIn(min = if (plano) 48.dp else 56.dp).clip(forma).then(fondo).clickable(activo, role = Role.Button, onClick = toca).padding(14.dp, 8.dp),
        Arrangement.spacedBy(10.dp, Alignment.CenterHorizontally), Alignment.CenterVertically,
    ) {
        if (icono != null) Icono(icono, tinta)
        Column {
            Letra(t, 16, fuerte = true, color = tinta, centro = debajo.isEmpty())
            if (debajo.isNotEmpty()) Letra(debajo, 13, color = tinta)
        }
    }
}

/** Un botón redondo con solo un icono. Se toca en 48 dp aunque se dibuje más pequeño. */
@Composable
fun Redondo(icono: Int, dice: String, m: Modifier = Modifier, color: Color = Texto, fondo: Color = Alto, toca: () -> Unit) = Box(
    m.size(48.dp).clip(CircleShape).background(fondo).clickable(role = Role.Button, onClick = toca).semantics { contentDescription = dice }, Alignment.Center,
) { Icono(icono, color) }

@Composable
fun Oir(id: String, dice: String, color: Color = Ambar, toca: () -> Unit) {
    val suena = Sonido.cual == id && !Sonido.pausado
    Redondo(if (suena) R.drawable.ic_pausa else R.drawable.ic_oir, if (suena) "Pausar" else dice, color = if (suena && Sonido.cargando) Suave else color, fondo = Encima, toca = toca)
}

@Composable
fun Enlace(t: String, m: Modifier = Modifier, color: Color = Ambar, toca: () -> Unit) =
    Box(m.heightIn(min = 48.dp).clip(RoundedCornerShape(16.dp)).clickable(role = Role.Button, onClick = toca).padding(horizontal = 10.dp), Alignment.Center) { Letra(t, 15, fuerte = true, color = color) }

/** Icono en su cuadrito cálido, como el del archivo. */
@Composable
fun Sello(icono: Int, forma: Shape = RoundedCornerShape(14.dp), color: Color = Ambar) =
    Box(Modifier.size(44.dp).background(Calor, forma), Alignment.Center) { Icono(icono, color) }

@Composable
fun Tarjeta(m: Modifier = Modifier, fondo: Color = Alto, dentro: @Composable ColumnScope.() -> Unit) =
    Column(m.fillMaxWidth().clip(RoundedCornerShape(24.dp)).background(fondo).padding(16.dp, 6.dp), content = dentro)

@Composable
fun Interruptor(t: String, explica: String, icono: Int, puesto: Boolean, cambia: () -> Unit) = Row(
    Modifier.fillMaxWidth().heightIn(min = 64.dp).toggleable(puesto, role = Role.Switch) { cambia() }.padding(vertical = 9.dp),
    Arrangement.spacedBy(14.dp), Alignment.CenterVertically,
) {
    Icono(icono, if (puesto) Ambar else Suave)
    Column(Modifier.weight(1f)) {
        Letra(t, 16, fuerte = true)
        Letra(explica, 13, color = Suave)
    }
    val x by animateDpAsState(if (puesto) 22.dp else 0.dp, label = "")
    Box(Modifier.size(56.dp, 34.dp).clip(CircleShape).then(if (puesto) Modifier.background(DeVoz) else Modifier.background(Encima)).padding(4.dp)) {
        Box(Modifier.offset { androidx.compose.ui.unit.IntOffset(x.roundToPx(), 0) }.size(26.dp).background(if (puesto) Texto else Suave, CircleShape))
    }
}

/** Varias opciones de las que solo vale una. */
@Composable
fun Elegir(opciones: List<Pair<String, String>>, puesta: String, fondo: Color = Fondo, elige: (String) -> Unit) = Row(Modifier.fillMaxWidth().background(fondo, RoundedCornerShape(20.dp)).padding(4.dp)) {
    for ((id, t) in opciones) {
        val si = id == puesta
        Box(
            Modifier.weight(1f).heightIn(min = 48.dp).clip(RoundedCornerShape(17.dp)).background(if (si) Encima else Color.Transparent).selectable(si, role = Role.RadioButton) { elige(id) },
            Alignment.Center,
        ) { Letra(t, 15, fuerte = true, color = if (si) Ambar else Suave, centro = true) }
    }
}

@Composable
fun Ficha(t: String, puesta: Boolean, elige: () -> Unit) = Box(
    Modifier.heightIn(min = 48.dp).clip(CircleShape).background(if (puesta) Texto else Encima).selectable(puesta, role = Role.RadioButton, onClick = elige).padding(horizontal = 17.dp),
    Alignment.Center,
) { Letra(t, 15, color = if (puesta) Fondo else Texto) }

@Composable
fun sinMovimiento(): Boolean {
    val c = LocalContext.current
    return remember { Settings.Global.getFloat(c.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f }
}

/**
 * La onda de voz. Se mueve mientras se ve, con más fuerza si suena un audio, y se detiene al salir de la app o apagar la pantalla.
 * Solo se vuelve a dibujar ella, a 30 veces por segundo, no la pantalla.
 */
@Composable
fun Ola(m: Modifier = Modifier, colores: List<Color> = COLORES.take(3)) {
    val fase = remember { mutableFloatStateOf(0f) }
    val fuerza = remember { mutableFloatStateOf(.45f) }
    val suena = Sonido.oyendo
    val real = suena && Sonido.dura > 0 // los audios de Drive; las muestras cortas solo la agitan
    val quieta = sinMovimiento()
    val vida = LocalLifecycleOwner.current
    LaunchedEffect(suena) {
        if (!quieta) vida.repeatOnLifecycle(Lifecycle.State.RESUMED) {
            while (true) {
                fuerza.floatValue += ((if (suena) 1f else .7f) - fuerza.floatValue) * .07f
                fase.floatValue += if (suena) .13f else .08f
                delay(33)
            }
        }
    }
    Canvas(m.fillMaxWidth()) {
        if (size.height < 36.dp.toPx()) return@Canvas
        val n = 34
        val hueco = size.width / n
        val ancho = (hueco * .55f).coerceAtMost(7.dp.toPx())
        for (i in 0 until n) {
            val alto = (22 + 70 * abs(sin(i * .55f)) * abs(cos(i * .17f + .4f)) + 8 * (i % 3)).coerceAtMost(96f) / 100
            val late = .59f + .41f * sin(fase.floatValue * (.8f + (i * 37 % 11) / 14f) + i * 53 % 17)
            val h = if (real) {
                // los graves en el centro y los agudos hacia los lados
                val b = (abs(i - (n - 1) / 2f)).toInt().coerceAtMost(BANDAS - 1)
                size.height * (.07f + .93f * Sonido.bandas[b])
            } else size.height * alto * (.25f + .75f * late * fuerza.floatValue)
            val lado = abs(i - (n - 1) / 2f) / (n / 2f)
            drawRoundRect(if (real) porTono(lado) else colores[i * colores.size / n], Offset(hueco * i + (hueco - ancho) / 2, (size.height - h) / 2), Size(ancho, h), CornerRadius(ancho / 2), alpha = if (real) 1f else .75f)
        }
    }
}

/** De los graves, cálidos, a los agudos, fríos. */
private fun porTono(x: Float) = if (x < .5f) lerp(Coral, Ambar, x * 2) else lerp(Ambar, COLORES[2], x * 2 - 1)

/** El mismo color para cada personaje en todos los audios de un proyecto. */
@Composable
fun coloresDe(l: List<Audio>) = remember(l) { l.sortedBy { it.nombre }.flatMap { it.onda?.quienes.orEmpty() }.distinct().withIndex().associate { it.value to it.index } }

/** Solo la forma, quieta y en pequeño. */
@Composable
fun Dibujo(o: Onda, m: Modifier) = Canvas(m) {
    val n = o.alto.size
    val paso = size.width / n
    val ancho = paso * .55f
    for (i in 0 until n) {
        val h = (size.height * o.alto[i]).coerceIn(ancho, size.height)
        drawRoundRect(colorDe(o.quien[i]), Offset(i * paso + (paso - ancho) / 2, (size.height - h) / 2), Size(ancho, h), CornerRadius(ancho / 2), alpha = .85f)
    }
}

/** La forma real de un audio, con el color de quien habla. Se enciende hasta donde va, y al tocarla salta a ese punto. */
@Composable
fun Franja(a: Audio, color: Map<String, Int>) {
    val este = Sonido.cual == a.id
    val dura = if (este && Sonido.dura > 0) Sonido.dura else a.seg
    if (dura <= 0) return
    val barras = remember(a) { a.onda?.let { o -> List(o.alto.size) { colorDe(color[o.quienes[o.quien[it]]] ?: 0) } } }
    Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        Canvas(
            Modifier.weight(1f).height(40.dp)
                .semantics { if (este) progressBarRangeInfo = ProgressBarRangeInfo(Sonido.va / dura, 0f..1f) }
                .pointerInput(este) {
                    if (este) detectTapGestures { Sonido.salta(a.id, it.x / size.width) }
                }
                .pointerInput(este) { if (este) detectHorizontalDragGestures { c, _ -> Sonido.salta(a.id, c.position.x / size.width) } },
        ) {
            val n = a.onda?.alto?.size ?: 64
            val paso = size.width / n
            val ancho = paso * .6f
            val va = if (este) Sonido.va / dura else 0f
            val fuerte = if (este) Sonido.bandas.max() else 0f
            for (i in 0 until n) {
                val x = (i + .5f) / n
                val cerca = if (este) (1 - abs(x - va) * n / 2.5f).coerceAtLeast(0f) else 0f
                val h = (size.height * ((a.onda?.alto?.get(i) ?: .12f) * .8f + cerca * fuerte * .3f)).coerceIn(ancho, size.height)
                drawRoundRect(barras?.get(i) ?: Ambar, Offset(i * paso + (paso - ancho) / 2, (size.height - h) / 2), Size(ancho, h), CornerRadius(ancho / 2), alpha = if (este && x <= va) 1f else .38f)
            }
        }
        Tiempo(este, dura)
    }
}

/** Va aparte para que el reloj no obligue a dibujar otra vez toda la tarjeta. */
@Composable
private fun Tiempo(este: Boolean, dura: Float) {
    val s by remember(este) { derivedStateOf { if (este) Sonido.va.toInt() else 0 } }
    Letra(if (este) "${reloj(s.toFloat())} / ${reloj(dura)}" else reloj(dura), 13, color = if (este) Ambar else Suave, lineas = 1)
}

/**
 * El aro de barras que se va llenando. Las que ya se llenaron suben y bajan como una voz, sobre todo en la punta; las que faltan
 * apenas respiran. Solo se redibuja el aro, 20 veces por segundo, y se detiene al salir de la pantalla.
 */
@Composable
fun Aro(parte: Float, m: Modifier = Modifier) {
    val p = (parte * 100).roundToInt()
    val meta = rememberUpdatedState(parte)
    val fase = remember { mutableFloatStateOf(0f) }
    var va by remember { mutableFloatStateOf(parte) }
    val quieta = sinMovimiento()
    val vida = LocalLifecycleOwner.current
    LaunchedEffect(quieta) {
        if (!quieta) vida.repeatOnLifecycle(Lifecycle.State.RESUMED) {
            while (true) {
                va += (meta.value - va) * .12f
                fase.floatValue += .16f
                delay(50)
            }
        }
    }
    Box(m.semantics(mergeDescendants = true) { contentDescription = "$p por ciento" }, Alignment.Center) {
        Canvas(Modifier.fillMaxSize()) {
            val u = size.minDimension / 280
            val lleno = if (quieta) meta.value else va
            for (i in 0 until 72) {
                val f = i / 72f
                val forma = (14 + 26 * abs(sin(i * .9f)) * abs(cos(i * .31f)) + 8 * abs(sin(i * 1.7f)))
                // cada barra a su ritmo, para que parezca una voz y no una ola
                val late = sin(fase.floatValue * (.8f + (i * 37 % 11) / 12f) + i * 53 % 17)
                val punta = (1 - abs(f - lleno) * 9).coerceAtLeast(0f)
                val l = if (quieta) forma else (forma * (1 + late * if (f < lleno) .34f else .08f) + punta * 9 * (1 + late)).coerceIn(6f, 48f)
                rotate(i * 5f) {
                    drawRoundRect(if (f < lleno) lerp(Ambar, Coral, f) else Encima, Offset(center.x - 2.5f * u, center.y + (-92 - l) * u), Size(5 * u, l * u), CornerRadius(2.5f * u))
                }
            }
        }
        Letra("$p%", 46, fuerte = true, color = Ambar)
    }
}

/** Un borde ámbar que late tres veces para señalar algo nuevo, y se apaga. */
@Composable
fun latido(activo: Boolean): State<Float> {
    val f = remember { mutableFloatStateOf(0f) }
    val quieta = sinMovimiento()
    LaunchedEffect(activo) {
        if (activo && !quieta) {
            delay(500)
            for (i in 0..90) { f.floatValue = sin(i / 90f * 3 * PI.toFloat()).let { it * it }; delay(33) }
        }
        f.floatValue = 0f
    }
    return f
}
