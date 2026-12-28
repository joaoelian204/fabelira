package app.fabelira

import android.accounts.Account
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import com.google.android.gms.auth.api.identity.AuthorizationRequest
import com.google.android.gms.auth.api.identity.AuthorizationResult
import com.google.android.gms.auth.api.identity.ClearTokenRequest
import com.google.android.gms.auth.api.identity.Identity
import com.google.android.gms.auth.api.identity.RevokeAccessRequest
import com.google.android.gms.common.api.Scope
import com.google.android.gms.tasks.Task
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException

/**
 * El permiso de Google, pedido con el sistema de cuentas del propio teléfono. Fabelira nunca ve la contraseña ni guarda la sesión:
 * solo recibe una llave que dura una hora y la tiene en memoria.
 */
object Cuenta {
    /** Usar Colab, y ver únicamente los archivos de Drive que crea Fabelira. */
    private val PERMISOS = listOf(Scope("https://www.googleapis.com/auth/colaboratory"), Scope("https://www.googleapis.com/auth/drive.file"))

    /** Solo en memoria. También sirve para escuchar los audios desde Drive. */
    @Volatile var llave = ""
        private set

    class FaltaPermiso(val ventana: PendingIntent) : Exception()
    class Rechazado : Exception()

    private fun cliente(c: Context) = Identity.getAuthorizationClient(c)

    /** Pone una llave en el cerebro. Si la persona todavía no dio permiso, lanza [FaltaPermiso] con la ventana que hay que abrir. */
    suspend fun llave(c: Context, nueva: Boolean = false) {
        val pide = AuthorizationRequest.builder().setRequestedScopes(PERMISOS).build()
        var r = cliente(c).authorize(pide).espera()
        if (nueva) r.accessToken?.let {
            // la que hay puede estar por caducar: se tira y se pide otra
            cliente(c).clearToken(ClearTokenRequest.builder().setToken(it).build()).espera()
            r = cliente(c).authorize(pide).espera()
        }
        if (r.hasResolution()) throw FaltaPermiso(r.pendingIntent!!)
        poner(r)
    }

    fun respuesta(c: Context, i: Intent?) = poner(cliente(c).getAuthorizationResultFromIntent(i))

    private fun poner(r: AuthorizationResult) {
        // en la ventana de Google se puede quitar la marca a uno de los dos
        if (!r.grantedScopes.containsAll(PERMISOS.map { it.scopeUri })) throw Rechazado()
        llave = r.accessToken ?: throw Rechazado()
        Nucleo.llave(llave)
    }

    /** Sale de la app pero el permiso sigue dado: al volver no hay que aceptarlo todo otra vez. */
    fun salir() {
        llave = ""
        Nucleo.llave("")
    }

    /** Borra también el permiso en Google. Sirve para entrar con otra cuenta. */
    suspend fun olvidar(c: Context, correo: String) {
        val cual = Account(correo, "com.google")
        cliente(c).revokeAccess(RevokeAccessRequest.builder().setAccount(cual).setScopes(PERMISOS).build()).espera()
        llave = ""
        Nucleo.llave("")
    }
}

suspend fun <T> Task<T>.espera(): T = suspendCancellableCoroutine { s ->
    addOnSuccessListener { s.resume(it) }
    addOnFailureListener { s.resumeWithException(it) }
    addOnCanceledListener { s.cancel() }
}
