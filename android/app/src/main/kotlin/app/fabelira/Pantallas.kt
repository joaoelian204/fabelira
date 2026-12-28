package app.fabelira

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch

/** Lo que las pantallas le piden a la app. */
interface Manos {
    val conectando: Boolean
    fun conectar()
    fun abrir()
    fun ejemplo(unaVoz: Boolean)
    fun escribir()
    fun escrito(t: String)
    fun generar()
    fun reintentar()
    fun seguirLargo()
    fun repetir(f: FraseHecha, texto: String, tono: String)
    fun otro()
    fun sigueAlSalir(): Boolean
    fun seguirAlSalir()
    fun abrirProyecto(p: Proyecto)
    fun borrarDeDrive(p: Proyecto)
    fun drive()
    fun enlace()
    fun copiar(t: String)
    fun oirAudio(a: Audio)
    fun oirFrase(f: FraseHecha)
    fun apagar()
    fun salir(olvidar: Boolean)
    fun actualizar()
}

/** Dónde está el botón de Ajustes, para poder señalarlo. */
val botonAjustes = mutableStateOf(Rect.Zero)

@Composable
private fun Cabeza(t: String) = Row(Modifier.fillMaxWidth().heightIn(min = 60.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
    Image(painterResource(R.drawable.logo_app), null, Modifier.size(38.dp))
    Letra(t, 21, Modifier.weight(1f).semantics { heading() }, fuerte = true, lineas = 1)
    Box(Modifier.heightIn(min = 48.dp).clip(CircleShape).background(Alto).clickable(role = Role.Button) { Modelo.hoja = Hoja.Ayuda }.padding(horizontal = 18.dp), Alignment.Center) { Letra("Ayuda", 16, fuerte = true, color = Ambar) }
    Redondo(R.drawable.ic_ajustes, "Ajustes", Modifier.onGloballyPositioned { botonAjustes.value = it.boundsInRoot() }) { Modelo.hoja = Hoja.Ajustes }
}

/** El contenido arriba y los botones al alcance del pulgar. Con el teléfono acostado, los botones van al lado. */
@Composable
private fun Marco(titulo: String?, pie: @Composable ColumnScope.() -> Unit, cuerpo: @Composable ColumnScope.() -> Unit) = Column(Modifier.fillMaxSize()) {
    if (titulo != null) Cabeza(titulo)
    BoxWithConstraints(Modifier.weight(1f)) {
        if (maxWidth > maxHeight * 1.5f && maxHeight < 440.dp) Row(horizontalArrangement = Arrangement.spacedBy(20.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f).fillMaxHeight(), content = cuerpo)
            Column(Modifier.weight(.7f).verticalScroll(rememberScrollState()), Arrangement.spacedBy(10.dp), content = pie)
        } else Column {
            Column(centrado.weight(1f), content = cuerpo)
            Column(centrado.padding(top = 12.dp), Arrangement.spacedBy(10.dp), content = pie)
        }
    }
}

/** Cuántos dp de alto tiene la pantalla, descontando lo que crece la letra. Con poco alto, lo decorativo cede el sitio. */
@Composable
private fun alto() = LocalConfiguration.current.let { it.screenHeightDp / it.fontScale.coerceAtLeast(1f) }

private val centrado = Modifier.fillMaxWidth().wrapContentWidth().widthIn(max = 560.dp)

@Composable
fun Entrar(m: Manos, aviso: String) = Marco(null, {
    HayNueva()
    if (aviso.isNotEmpty()) Letra(aviso, 15, Modifier.fillMaxWidth().semantics { liveRegion = LiveRegionMode.Polite }, color = Rojo, centro = true)
    val vuelve = Modelo.fuera
    Boton(if (m.conectando) "Conectando" else if (vuelve) "Volver a entrar" else "Entrar con Google", debajo = if (vuelve && !m.conectando) Modelo.correo else "", fuerte = true, activo = !m.conectando) { m.conectar() }
    Letra(if (vuelve) "Tu guion y tus proyectos siguen aquí." else "Es gratis y usa tu propia cuenta. Fabelira no ve tu contraseña.", 13, Modifier.fillMaxWidth(), color = Suave, centro = true)
    if (vuelve) Boton("Usar otra cuenta", plano = true, color = Ambar, activo = !m.conectando) { Modelo.hoja = Hoja.Olvidar }
    else Boton("Cómo funciona", plano = true, color = Ambar) { Modelo.hoja = Hoja.Bienvenida }
}) {
    val poco = alto() < 640
    Column(Modifier.weight(3f).fillMaxWidth().verticalScroll(rememberScrollState()), Arrangement.spacedBy(10.dp, Alignment.CenterVertically), Alignment.CenterHorizontally) {
        Image(painterResource(R.drawable.logo_app), null, Modifier.size(if (poco) 84.dp else 112.dp))
        Letra("Fabelira", 34, Modifier.semantics { heading() }, fuerte = true)
        Letra("Convierte tu guion en audios con voces distintas.", 18, color = Suave, centro = true)
    }
    Ola(Modifier.weight(if (poco) .9f else 2f).heightIn(max = 260.dp))
}

/** Solo aparece cuando hay una versión nueva. */
@Composable
fun HayNueva() {
    val n = Actualizar.nueva ?: return
    Row(Modifier.fillMaxWidth().padding(vertical = 4.dp).background(Alto, RoundedCornerShape(18.dp)).padding(start = 16.dp, end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        Letra("Ya salió Fabelira ${n.version}", 15, Modifier.weight(1f).padding(vertical = 8.dp), fuerte = true)
        Enlace("Actualizar") { Modelo.hoja = Hoja.Nueva }
    }
}

@Composable
fun Traer(m: Manos) = Column(Modifier.fillMaxSize()) {
    Cabeza("Fabelira")
    val hechos = Modelo.proyectos
    val largo = Modelo.largo
    val cabeOla = alto() > 560
    var suelto by remember { mutableStateOf<String?>(null) }
    LazyColumn(centrado.weight(1f)) {
        item {
            Column(Modifier.padding(4.dp, 18.dp, 4.dp, 18.dp), Arrangement.spacedBy(6.dp)) {
                Letra("Trae tu guion", 32, Modifier.semantics { heading() }, fuerte = true)
                Letra("Abre un TXT o MD, o escríbelo aquí.", 17, color = Suave)
            }
        }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Boton("Abrir archivo", Modifier.weight(1.25f), fuerte = true) { m.abrir() }
                Boton("Escribir", Modifier.weight(1f)) { m.escribir() }
            }
        }
        item { Enlace("Cómo escribir un guion", Modifier.padding(top = 4.dp).offset(x = (-6).dp), color = Suave) { Modelo.hoja = Hoja.Como } }
        item { EstadoMaquina(m) }
        item { HayNueva() }
        if (hechos.isEmpty() && largo == null && !Modelo.aMedias) {
            if (cabeOla) item { Ola(Modifier.padding(top = 56.dp).height(170.dp)) }
        } else item { Letra("Proyectos recientes", 19, Modifier.padding(4.dp, 26.dp, 4.dp, 10.dp).semantics { heading() }, fuerte = true) }
        if (largo != null) item { Pendiente(largo.nombre, "Van ${largo.listas} de ${largo.partes} partes") { Modelo.hoja = Hoja.LargoAMedias } }
        if (Modelo.aMedias) item { Pendiente(Modelo.nombre.ifEmpty { "Tu guion" }, "Sin terminar") { Modelo.hoja = Hoja.AMedias } }
        items(hechos, key = { it.id }) { p -> UnProyecto(p, suelto == p.id, { suelto = if (it) p.id else null }) { m.abrirProyecto(p) } }
    }
}

/** Algo que la persona dejó a medias. Al tocarlo se le pregunta si sigue o lo descarta. */
@Composable
private fun Pendiente(nombre: String, como: String, toca: () -> Unit) = Column(
    Modifier.fillMaxWidth().drawBehind { drawRect(Encima, Offset(4.dp.toPx(), 0f), Size(size.width - 8.dp.toPx(), 1.dp.toPx())) }
        .clip(RoundedCornerShape(16.dp)).clickable(role = Role.Button, onClick = toca).padding(4.dp, 14.dp),
    Arrangement.spacedBy(4.dp),
) {
    Letra(nombre, 17, fuerte = true, lineas = 1)
    Letra(como, 13, color = Ambar)
}

private val BOTONES = 176.dp

/** Cada proyecto se reconoce por la forma y los colores de sus propias voces. Al deslizarlo, o con los tres puntos, salen sus opciones. */
@Composable
private fun UnProyecto(p: Proyecto, suelto: Boolean, suelta: (Boolean) -> Unit, abre: () -> Unit) {
    val ancho = with(LocalDensity.current) { BOTONES.toPx() }
    val x = remember { Animatable(0f) }
    val alcance = rememberCoroutineScope()
    val asoma by remember { derivedStateOf { x.value < 0f } }
    LaunchedEffect(suelto) { x.animateTo(if (suelto) -ancho else 0f, tween(180)) }
    Box(Modifier.fillMaxWidth().clipToBounds()) {
        if (asoma) Row(Modifier.matchParentSize().padding(vertical = 8.dp), Arrangement.spacedBy(8.dp, Alignment.End)) {
            Opcion("Editar nombre", R.drawable.ic_escribir, Texto) { suelta(false); Modelo.hoja = Hoja.Nombre(p) }
            Opcion("Eliminar", R.drawable.ic_borrar, Rojo) { suelta(false); Modelo.hoja = Hoja.Eliminar(p) }
        }
        Row(
            Modifier.offset { IntOffset(x.value.roundToInt(), 0) }.fillMaxWidth().background(Fondo)
                .drawBehind { drawRect(Encima, Offset(4.dp.toPx(), 0f), Size(size.width - 8.dp.toPx(), 1.dp.toPx())) }
                .draggable(rememberDraggableState { d -> alcance.launch { x.snapTo((x.value + d).coerceIn(-ancho, 0f)) } }, Orientation.Horizontal, onDragStopped = { v ->
                    val queda = if (abs(v) > 600) v < 0 else x.value < -ancho / 2
                    suelta(queda)
                    x.animateTo(if (queda) -ancho else 0f, tween(160))
                })
                .clip(RoundedCornerShape(16.dp)).clickable(onClickLabel = if (suelto) "Cerrar" else "Abrir", role = Role.Button) { if (suelto) suelta(false) else abre() }.padding(4.dp, 12.dp, 0.dp, 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f), Arrangement.spacedBy(6.dp)) {
                Letra(p.nombre, 17, fuerte = true, lineas = 1)
                p.muestra?.onda?.let { Dibujo(it, Modifier.fillMaxWidth().height(28.dp)) }
                Letra("${dia(p.cuando)}, ${partes(p.partes)}" + if (p.seg > 0) ", ${reloj(p.seg)}" else "", 13, color = Suave)
            }
            Redondo(R.drawable.ic_mas, "Opciones de ${p.nombre}", color = Suave, fondo = Color.Transparent) { suelta(!suelto) }
        }
    }
}

@Composable
private fun Opcion(t: String, icono: Int, color: Color, toca: () -> Unit) = Column(
    Modifier.width(80.dp).fillMaxHeight().clip(RoundedCornerShape(18.dp)).background(Alto).clickable(role = Role.Button, onClick = toca).padding(4.dp),
    Arrangement.spacedBy(4.dp, Alignment.CenterVertically), Alignment.CenterHorizontally,
) {
    Icono(icono, color, 20.dp)
    Letra(t, 13, fuerte = true, color = color, centro = true)
}

@Composable
fun Escribir(m: Manos) = Column(Modifier.fillMaxSize().imePadding(), Arrangement.spacedBy(8.dp)) {
    val t = remember { TextFieldState(Modelo.texto) }
    val foco = remember { FocusRequester() }
    LaunchedEffect(Unit) { foco.requestFocus() }
    LifecycleEventEffect(Lifecycle.Event.ON_STOP) { if (t.text.isNotBlank()) Modelo.borrador(t.text.toString()) }
    // se mira cuando la persona hace una pausa, no en cada letra
    var raros by remember { mutableStateOf(emptyList<Raro>()) }
    LaunchedEffect(Unit) { snapshotFlow { t.text.toString() }.collectLatest { delay(400); raros = Modelo.raros(it) } }
    Row(Modifier.heightIn(min = 60.dp), verticalAlignment = Alignment.CenterVertically) {
        Letra("Tu guion", 21, Modifier.weight(1f), fuerte = true)
        Boton("Listo", Modifier.width(104.dp), fuerte = true) { m.escrito(t.text.toString()) }
    }
    Column(Modifier.padding(horizontal = 4.dp)) {
        Letra("Con una voz, escribe normal.", 14)
        Letra("Con varias, en cada línea: Nombre (emoción): lo que dice", 14)
        Letra("Una línea vacía empieza otra parte.", 13, color = Suave)
    }
    if (raros.isNotEmpty()) NoSeLee(raros)
    BasicTextField(
        t, Modifier.weight(1f).fillMaxWidth().background(Hondo, RoundedCornerShape(26.dp)).padding(18.dp).focusRequester(foco).semantics { contentDescription = "Guion" },
        textStyle = letra(16), cursorBrush = SolidColor(Ambar), keyboardOptions = KeyboardOptions(KeyboardCapitalization.Sentences),
        outputTransformation = { for (r in raros) if (r.a <= length) addStyle(MARCA, r.de, r.a) },
        decorator = { dentro -> Box { if (t.text.isEmpty()) Letra("Narrador: La luz se apagó.\nCarla (miedo): ¿Quién está ahí?", 16, color = Suave); dentro() } },
    )
}

/** Así se ve lo que las voces no saben leer. */
private val MARCA = SpanStyle(Rojo, background = Rojo.copy(alpha = .16f))

@Composable
private fun NoSeLee(l: List<Raro>, corrige: (() -> Unit)? = null) = Row(
    Modifier.fillMaxWidth().background(Rojo.copy(alpha = .14f), RoundedCornerShape(18.dp)).padding(16.dp, 6.dp, 6.dp, 6.dp).heightIn(min = 48.dp).semantics { liveRegion = LiveRegionMode.Polite },
    verticalAlignment = Alignment.CenterVertically,
) {
    Column(Modifier.weight(1f)) {
        Letra("Las voces no saben leer ${juntos(l.map { it.idioma }.distinct())}", 15, fuerte = true, color = Rojo)
        Letra("Lo marqué en rojo en tu guion.", 13, color = Suave)
    }
    if (corrige != null) Enlace("Corregir", toca = corrige)
}

@Composable
fun Revisar(m: Manos) = Column(Modifier.fillMaxSize()) {
    Cabeza(Modelo.nombre.ifEmpty { "Tu guion" })
    BoxWithConstraints(Modifier.weight(1f)) {
        if (maxWidth >= 720.dp) Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            ElGuion(Modifier.weight(1f).fillMaxHeight())
            Column(Modifier.width(minOf(this@BoxWithConstraints.maxWidth * .42f, 400.dp)).fillMaxHeight()) {
                Column(Modifier.weight(1f).verticalScroll(rememberScrollState()), Arrangement.spacedBy(10.dp)) { ElArchivo(); TusVoces() }
                Lanzar(m)
            }
        } else if (alto() < 600) Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            // casi no hay alto: todo se desplaza junto y el botón queda fijo
            ElGuion(Modifier.weight(1f).fillMaxWidth()) { ElArchivo(); TusVoces(); Avisos(m) }
            Generar(m)
        } else Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            ElArchivo()
            TusVoces()
            ElGuion(Modifier.weight(1f).fillMaxWidth())
            Lanzar(m)
        }
    }
}

@Composable
private fun ElArchivo() = Row(Modifier.fillMaxWidth().background(Alto, RoundedCornerShape(22.dp)).padding(12.dp, 8.dp, 8.dp, 8.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
    Sello(if (Modelo.archivo.isEmpty()) R.drawable.ic_escribir else R.drawable.ic_archivo)
    Letra(Modelo.archivo.ifEmpty { "Guion escrito aquí" }, 15, Modifier.weight(1f), fuerte = true)
    Box(Modifier.heightIn(min = 48.dp).clip(CircleShape).background(Encima).clickable(role = Role.Button) { Modelo.ir(Vista.Traer) }.padding(horizontal = 16.dp), Alignment.Center) { Letra("Cambiar", 15, fuerte = true, color = Ambar) }
}

@Composable
private fun TusVoces() {
    val p = Modelo.guion.personajes
    val late = latido(!Modelo.vioVoces)
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(Modifier.padding(horizontal = 4.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            Letra(if (p.size == 1) "Tu voz" else if (p.size > 3) "Tus ${p.size} voces" else "Tus voces", 16, fuerte = true)
            Letra("Toca una para oírla o cambiarla", 13, color = Suave)
        }
        val en = if (Modelo.idioma.isEmpty()) Modelo.guion.idiomas else listOf(Modelo.idioma)
        if (en.size > 1 || en.firstOrNull() != "es") Letra("Hablarán en ${juntos(en.map(::idiomaEscrito))}", 13, Modifier.padding(horizontal = 4.dp), color = Ambar)
        if (p.size <= 3) Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) { p.forEachIndexed { i, x -> UnaVoz(i, x, late, Modifier.weight(1f)) } }
        else LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) { itemsIndexed(p, key = { _, x -> x.clave }) { i, x -> UnaVoz(i, x, late, Modifier.width(132.dp)) } }
    }
}

@Composable
private fun UnaVoz(i: Int, p: Personaje, late: State<Float>, m: Modifier) = Row(
    m.heightIn(min = 56.dp).clip(RoundedCornerShape(18.dp)).background(Alto)
        .drawBehind { if (late.value > 0) drawRoundRect(Ambar, alpha = late.value, cornerRadius = CornerRadius(18.dp.toPx()), style = androidx.compose.ui.graphics.drawscope.Stroke(5.dp.toPx())) }
        .clickable(onClickLabel = "Oír o cambiar", role = Role.Button) { Modelo.vio("vioVoces"); Modelo.hoja = Hoja.Voces(i) }.padding(14.dp, 7.dp, 8.dp, 7.dp),
    verticalAlignment = Alignment.CenterVertically,
) {
    Column(Modifier.weight(1f)) {
        Letra(p.nombre, 13, fuerte = true, color = colorDe(i), lineas = 1)
        Letra(Modelo.voz(p.voz).nombre, 16, fuerte = true, lineas = 1)
    }
    Icono(R.drawable.ic_cambiar, Suave, 18.dp)
}

/** Solo se dibujan las frases que se ven, así un guion de cien páginas se mueve igual que uno corto. */
@Composable
private fun ElGuion(m: Modifier, antes: (@Composable () -> Unit)? = null) {
    val g = Modelo.guion
    val filas = remember(g) { g.partes.flatMapIndexed { i, p -> listOf<Any>(i + 1) + p } }
    val lista = rememberLazyListState()
    LaunchedEffect(Modelo.nombre) { lista.scrollToItem(0) } // otro guion empieza por arriba
    LazyColumn(
        (if (antes == null) m.clip(RoundedCornerShape(26.dp)).background(Hondo) else m).clickable(onClickLabel = "Editar el guion") { Modelo.ir(Vista.Escribir) },
        state = lista, contentPadding = PaddingValues(if (antes == null) 18.dp else 0.dp), verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        if (antes != null) item { Column(verticalArrangement = Arrangement.spacedBy(10.dp)) { antes() } }
        items(filas, contentType = { it is Frase }) { f ->
            if (f is Frase) Linea(g.personajes.getOrNull(f.quien)?.nombre.orEmpty(), f.tono, f.texto, f.quien)
            else Letra("Parte $f", 15, Modifier.semantics { heading() }, fuerte = true, color = Suave)
        }
        item { Ola(Modifier.height(90.dp), g.personajes.indices.take(5).map(::colorDe).ifEmpty { listOf(Ambar) }) }
    }
}

@Composable
fun Linea(quien: String, tono: String?, texto: String, n: Int, m: Modifier = Modifier) {
    val color = colorDe(n)
    Column(m.drawBehind { drawRoundRect(color, size = Size(4.dp.toPx(), size.height), cornerRadius = CornerRadius(2.dp.toPx())) }.padding(start = 16.dp)) {
        Letra(quien + if (tono == null || tono == "normal") "" else ", ${tonoEscrito(tono)}", 13, fuerte = true, color = color)
        Letra(texto, 16)
    }
}

@Composable
private fun Lanzar(m: Manos) = Column(Modifier.padding(top = 2.dp), Arrangement.spacedBy(10.dp)) { Avisos(m); Generar(m) }

@Composable
private fun Avisos(m: Manos) {
    if (Modelo.idioma.isEmpty() && Modelo.guion.raros.isNotEmpty()) NoSeLee(Modelo.guion.raros) { Modelo.ir(Vista.Escribir) }
    if (Modelo.quitado.isNotEmpty()) Row(Modifier.fillMaxWidth().background(Alto, RoundedCornerShape(18.dp)).padding(start = 16.dp, end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        Letra("Quité «${Modelo.quitado}» para que no se lea.", 14, Modifier.weight(1f))
        Enlace("Bien") { Modelo.quitado = "" }
    }
    val g = Modelo.guion
    if (g.tandas.size > 1) Column(Modifier.fillMaxWidth().padding(horizontal = 4.dp), Arrangement.spacedBy(2.dp)) {
        Letra("Es un guion largo: lo divido yo en ${g.tandas.size} tandas", 14, fuerte = true)
        val n = g.ahora.sumOf { it.partes }
        Letra(if (g.tandas.size <= SEGUIDAS) "Se hacen una tras otra y se van guardando en tu Drive." else "Ahora salen las primeras $n de ${g.partes.size} partes. Después sigues con un toque.", 13, color = Suave)
    }
    EstadoMaquina(m)
}

@Composable
private fun Generar(m: Manos) {
    val g = Modelo.guion
    val resumen = if (!Modelo.vioOpciones) "" else listOfNotNull(
        if (Modelo.emocion) "Con emoción" else "Sin emoción",
        if (g.partes.size < 2) null else if (Modelo.junto) "y el audio completo" else "por separado",
    ).joinToString(", ")
    Boton("Generar ${audios(Modelo.cuantos())}", icono = R.drawable.ic_crear, debajo = resumen, fuerte = true, activo = !m.conectando) { m.generar() }
}

/** Cómo está la máquina de Google. Si está apagada no dice nada. */
@Composable
fun EstadoMaquina(m: Manos) {
    val c = LocalContext.current
    val e = Modelo.maquina
    if (e is Maquina.Apagada || e is Maquina.Trabajando) return
    Row(Modifier.fillMaxWidth().background(Alto, RoundedCornerShape(18.dp)).padding(start = 14.dp, end = 4.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        Icono(R.drawable.ic_maquina, if (e is Maquina.Lista) Verde else Ambar)
        Column(Modifier.weight(1f).padding(vertical = 8.dp)) {
            Letra(if (e is Maquina.Lista) listaHasta(c, e) else if (e is Maquina.Apagando) "Apagando la máquina" else "Preparando tu máquina", 14, fuerte = true)
            Letra(if (e is Maquina.Lista) "Lo que generes ahora empieza enseguida" else if (e is Maquina.Apagando) "Toma unos segundos" else "Mientras tanto, revisa tus voces", 13, color = Suave)
        }
        if (e !is Maquina.Apagando) Enlace("Apagar") { m.apagar() }
    }
}

@Composable
fun Creando(m: Manos) = Marco(Modelo.nombre, {
    var sigue by remember { mutableStateOf(m.sigueAlSalir()) }
    LifecycleEventEffect(Lifecycle.Event.ON_RESUME) { sigue = m.sigueAlSalir() }
    if (sigue) Letra("Puedes salir de la app. Te aviso al terminar.", 13, Modifier.fillMaxWidth(), color = Suave, centro = true)
    else Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
        Letra("Si sales, tu teléfono puede pausar Fabelira y el aviso llegaría tarde. Tus audios se crean igual.", 13, color = Suave, centro = true)
        Enlace("Permitir que siga al salir") { m.seguirAlSalir() }
    }
    Boton("Cancelar") { Modelo.hoja = Hoja.Cancelar }
}) {
    var parte by remember { mutableFloatStateOf(Avance.parte()) }
    var falta by remember { mutableStateOf(cuantoFalta(Avance.falta())) }
    var fase by remember { mutableStateOf(Avance.fase) }
    val vida = LocalLifecycleOwner.current
    // una vez por segundo y solo con la pantalla a la vista
    LaunchedEffect(Unit) { vida.repeatOnLifecycle(Lifecycle.State.STARTED) { while (true) { parte = Avance.parte(); falta = cuantoFalta(Avance.falta()); fase = Avance.fase; delay(1000) } } }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()), Arrangement.spacedBy(10.dp, Alignment.CenterVertically), Alignment.CenterHorizontally) {
        Aro(parte, Modifier.size(minOf(280f, alto() * .42f).dp))
        Letra("Creando tus audios", 26, Modifier.semantics { heading() }, fuerte = true, centro = true)
        Letra(falta, 18, color = Suave, centro = true)
        Letra(queHace(fase), 15, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, color = Ambar, centro = true)
        val l = Modelo.largo.takeIf { Modelo.esDelLargo }
        val de = l?.de ?: Modelo.guion.tandas.size
        if (de > 1 && Modelo.creaTodo) Letra("Tanda ${((l?.hechas ?: 0) + 1).coerceAtMost(de)} de $de" + if (l != null) ". Ya hay ${partes(l.listas)} en tu Drive" else "", 15, color = Suave, centro = true)
        val (t, d) = when {
            Avance.intento > 1 -> "Tuvimos una falla con la máquina, pero ya lo intento de nuevo." to "No tienes que hacer nada. Intento ${Avance.intento} de 4."
            Avance.nota.isNotEmpty() -> Avance.nota to "No tienes que hacer nada."
            fase in listOf("maquina", "instalando", "modelos", "cargando") -> "Esta espera es solo al principio" to "Google está encendiendo tu máquina. Después queda lista ${Creador.MINUTOS} minutos y lo siguiente empieza enseguida."
            else -> "" to ""
        }
        if (t.isNotEmpty()) Column(Modifier.padding(top = 6.dp).widthIn(max = 440.dp).background(Elegido, RoundedCornerShape(22.dp)).padding(18.dp, 14.dp).semantics { liveRegion = LiveRegionMode.Polite }) {
            Letra(t, 16, fuerte = true, color = Ambar)
            Letra(d, 14)
        }
    }
}

@Composable
fun Fallo(m: Manos) = Marco(Modelo.nombre, {
    when (Modelo.fallo) {
        "SIN_SESION", "FALTA_PERMISO" -> Boton("Conectar con Google", fuerte = true, activo = !m.conectando) { m.reintentar() }
        "SIN_FRASES", "SIN_TEXTO" -> {}
        else -> Boton("Reintentar", icono = R.drawable.ic_reintentar, fuerte = true) { m.reintentar() }
    }
    Boton("Volver al guion") { Modelo.ir(Vista.Revisar) }
}) {
    val (t, d) = mal(Modelo.fallo)
    Column(Modifier.weight(2f).fillMaxWidth().verticalScroll(rememberScrollState()), Arrangement.spacedBy(14.dp, Alignment.CenterVertically), Alignment.CenterHorizontally) {
        Sello(R.drawable.ic_alerta, CircleShape)
        Letra(t, 26, Modifier.semantics { heading() }, fuerte = true, centro = true)
        Letra(d, 18, color = Suave, centro = true)
        val l = Modelo.largo.takeIf { Modelo.esDelLargo }
        Letra(if (l == null) "Tu guion y tus voces están guardados." else "Ya hay ${l.listas} de ${l.partes} partes en tu Drive. Sigo desde ahí.", 16, centro = true)
    }
    if (alto() > 560) Ola(Modifier.weight(1f).heightIn(max = 200.dp))
}

@Composable
fun Listos(m: Manos) = Marco(Modelo.nombreAudios.ifEmpty { "Tus audios" }, {
    Boton("Abrir en Drive", icono = R.drawable.ic_carpeta, fuerte = true) { m.drive() }
    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        var copiado by remember { mutableStateOf(false) }
        LaunchedEffect(copiado) { if (copiado) { delay(2000); copiado = false } }
        Boton(if (copiado) "Copiado" else "Copiar enlace", Modifier.weight(1f)) { m.enlace(); copiado = true }
        if (Modelo.abierto == null) Boton("Otro guion", Modifier.weight(1f)) { m.otro() }
        else Boton("Ir al inicio", Modifier.weight(1f)) { Modelo.ir(Vista.Traer) }
    }
}) {
    val color = coloresDe(Modelo.audios)
    LazyColumn(Modifier.weight(1f).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item {
            val p = Modelo.abierto
            Row(Modifier.padding(4.dp, 6.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
                if (p == null) Box(Modifier.size(48.dp).background(Verde, CircleShape), Alignment.Center) { Icono(R.drawable.ic_listo, Fondo) }
                Column {
                    val falta = Modelo.largo?.takeIf { it.carpeta == Modelo.idUltimo }
                    val t = if (p != null) "Escucha tus audios" else if (falta != null) "Ya van ${falta.listas} de ${falta.partes}" else if (Modelo.audios.size == 1) "Tu audio está listo" else "Tus audios están listos"
                    Letra(t, 23, Modifier.semantics { heading() }, fuerte = true)
                    Letra(if (p == null) "Guardado en tu Drive, en la carpeta Fabelira" else listOfNotNull(partes(p.partes), reloj(p.seg).takeIf { p.seg > 0 }, "desde tu Drive").joinToString(", "), 13, color = Suave)
                }
            }
        }
        val l = Modelo.largo
        if (l != null && l.carpeta == Modelo.idUltimo) item { Boton("Crear las ${l.partes - l.listas} partes que faltan", icono = R.drawable.ic_crear) { m.seguirLargo() } }
        items(Modelo.audios.sortedBy { it.completo }, key = { it.id }) { a -> UnAudio(m, a, color) }
        if (Modelo.abierto == null) item { EstadoMaquina(m) }
    }
    // siempre a la vista: es lo que se mueve con la voz
    if (alto() > 420) Ola(Modifier.padding(top = 10.dp).height(if (alto() > 640) 88.dp else 56.dp))
}

@Composable
private fun UnAudio(m: Manos, a: Audio, color: Map<String, Int>) {
    val parte = a.nombre.substringBefore(" - ").toIntOrNull() ?: 0
    val completo = a.completo
    Column(Modifier.fillMaxWidth().background(if (a.duda) Elegido else Alto, RoundedCornerShape(24.dp)).padding(12.dp), Arrangement.spacedBy(8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
            Oir(a.id, if (completo) "Oír el audio completo" else "Oír la parte $parte") { m.oirAudio(a) }
            Column(Modifier.weight(1f)) {
                Letra(if (completo) a.nombre.substringAfter(" - ") else "Parte $parte", 16, fuerte = true, color = if (completo) Ambar else Texto)
                Letra(if (a.duda) "Escúchalo: quizá dijo mal una palabra" else if (completo) if (" de " in a.nombre) "Varias partes seguidas" else "Todas las partes seguidas" else a.nombre.substringAfter(" - ") + "…", 13, color = if (a.duda) Ambar else Suave, lineas = if (a.duda) 2 else 1)
            }
            if (!completo && Modelo.frases.isNotEmpty()) Enlace("Corregir") { Modelo.hoja = Hoja.Corregir(parte - 1) }
        }
        Franja(a, color)
    }
}
