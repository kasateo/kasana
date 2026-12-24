package io.github.kasateo.kasana.data

import android.content.Context
import android.content.Intent
import android.graphics.BitmapFactory
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import android.net.Uri
import android.os.Build
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

private const val BASE_URL = "https://kasana.kasateo.lol"
private const val CLOUD_PREFS = "kasana_cloud"
private const val KEY_TOKEN = "token"
private const val KEY_USERNAME = "username"
private const val KEY_TOP_AVATAR = "top_avatar"
private const val KEY_WAITING_SINCE = "waiting_since"

/** How long a sign-in started here may take to come back from the browser. */
private const val SIGN_IN_WINDOW_MS = 180_000L

/** The phone's own settings file, so the desktop's settings.toml is never overwritten. */
internal const val CLOUD_PHONE_SETTINGS = "android-settings.json"
internal const val CLOUD_DESKTOP_SETTINGS = "settings.toml"

internal class CloudException(val status: Int) : Exception("cloud request failed: $status")

/** The optional Kasana Cloud account, the same one the desktop app signs in to. */
internal object KasanaCloud {
    /** The signed in name, or null. Compose reads it to redraw. */
    var username by mutableStateOf<String?>(null)
        private set

    /** Whose picture the top corner wears: "cloud", "provider" or nobody's (""). */
    var topAvatar by mutableStateOf("")
        private set

    /** The cloud account's picture, once [loadPicture] has fetched it. */
    var picture by mutableStateOf<ImageBitmap?>(null)
        private set

    fun chooseTopAvatar(context: Context, source: String) {
        topAvatar = source
        prefs(context).edit().putString(KEY_TOP_AVATAR, source).apply()
    }

    suspend fun loadPicture(context: Context) {
        val token = prefs(context).getString(KEY_TOKEN, null) ?: return
        picture = withContext(Dispatchers.IO) {
            runCatching {
                val connection = URL("$BASE_URL/api/me/avatar").openConnection() as HttpURLConnection
                try {
                    connection.connectTimeout = 15_000
                    connection.readTimeout = 15_000
                    connection.instanceFollowRedirects = false
                    connection.setRequestProperty("User-Agent", "Kasana-Android")
                    connection.setRequestProperty("Authorization", "Bearer $token")
                    if (connection.responseCode != 200) return@runCatching null
                    val bytes = connection.inputStream.use { it.readBytes() }
                    BitmapFactory.decodeByteArray(bytes, 0, bytes.size)?.asImageBitmap()
                } finally {
                    connection.disconnect()
                }
            }.getOrNull()
        }
    }

    private fun prefs(context: Context) =
        context.getSharedPreferences(CLOUD_PREFS, Context.MODE_PRIVATE)

    fun restore(context: Context) {
        val prefs = prefs(context)
        username = if (prefs.contains(KEY_TOKEN)) prefs.getString(KEY_USERNAME, "") else null
        topAvatar = prefs.getString(KEY_TOP_AVATAR, "").orEmpty()
    }

    /** Opens the website's Discord sign-in, which comes back as `kasana://auth?code=`. */
    fun beginSignIn(context: Context): Boolean {
        prefs(context).edit().putLong(KEY_WAITING_SINCE, System.currentTimeMillis()).apply()
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse("$BASE_URL/api/auth/discord?target=app"))
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        return runCatching { context.startActivity(intent) }.isSuccess
    }

    /**
     * Trades the code the browser brought back for a session. A link that arrives without a
     * sign-in started here is ignored, so no page can sign the phone into someone else's account.
     */
    suspend fun finishSignIn(context: Context, link: Uri): Boolean {
        if (link.scheme != "kasana" || link.host != "auth") return false
        val code = link.getQueryParameter("code") ?: return false
        val since = prefs(context).getLong(KEY_WAITING_SINCE, 0L)
        if (System.currentTimeMillis() - since > SIGN_IN_WINDOW_MS) return false
        prefs(context).edit().remove(KEY_WAITING_SINCE).apply()
        val body = JSONObject().put("code", code).put("device", "Android ${Build.MODEL}")
        val granted = runCatching {
            JSONObject(request("POST", "/api/auth/exchange", null, body.toString(), "application/json"))
        }.getOrNull() ?: return false
        val name = granted.optJSONObject("user")?.optString("username").orEmpty()
        prefs(context).edit()
            .putString(KEY_TOKEN, granted.getString("token"))
            .putString(KEY_USERNAME, name)
            .apply()
        username = name
        return true
    }

    suspend fun signOut(context: Context) {
        val token = prefs(context).getString(KEY_TOKEN, null)
        forget(context)
        if (token != null) runCatching { request("POST", "/api/logout", token, "", "application/json") }
    }

    suspend fun upload(context: Context, name: String, text: String) {
        authorized(context) { request("PUT", "/api/files/$name", it, text, "application/json") }
    }

    suspend fun download(context: Context, name: String): String =
        authorized(context) { request("GET", "/api/files/$name", it, null, null) }

    private fun forget(context: Context) {
        prefs(context).edit().remove(KEY_TOKEN).remove(KEY_USERNAME).apply()
        username = null
        picture = null
    }

    private suspend fun authorized(context: Context, call: suspend (String) -> String): String {
        val token = prefs(context).getString(KEY_TOKEN, null) ?: throw CloudException(401)
        return try {
            call(token)
        } catch (error: CloudException) {
            if (error.status == 401) forget(context)
            throw error
        }
    }

    private suspend fun request(
        method: String,
        path: String,
        token: String?,
        body: String?,
        contentType: String?,
    ): String = withContext(Dispatchers.IO) {
        val connection = URL(BASE_URL + path).openConnection() as HttpURLConnection
        try {
            connection.requestMethod = method
            connection.connectTimeout = 15_000
            connection.readTimeout = 15_000
            connection.instanceFollowRedirects = false
            connection.setRequestProperty("User-Agent", "Kasana-Android")
            token?.let { connection.setRequestProperty("Authorization", "Bearer $it") }
            if (body != null) {
                connection.doOutput = true
                contentType?.let { connection.setRequestProperty("Content-Type", it) }
                connection.outputStream.use { it.write(body.toByteArray(Charsets.UTF_8)) }
            }
            val status = connection.responseCode
            if (status !in 200..299) throw CloudException(status)
            connection.inputStream.bufferedReader(Charsets.UTF_8).use { it.readText() }
        } finally {
            connection.disconnect()
        }
    }
}

/** The lyrics style chosen on the desktop, read from the `[lyrics]` table of its settings. */
internal fun desktopLyricsStyle(toml: String): String? {
    val table = toml.substringAfter("\n[lyrics]", "").substringBefore("\n[")
    return Regex("""(?m)^style\s*=\s*"([a-z-]+)"""").find(table)?.groupValues?.get(1)
}
