package io.github.kasateo.kasana.ui

import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import io.github.kasateo.kasana.i18n.LocalAppStrings
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.kasana_ffi.SpotifyBrowser
import uniffi.kasana_ffi.spotifyCancelSignIn
import uniffi.kasana_ffi.spotifySignIn

/**
 * Spotify signs in as the desktop does: the browser comes back to an address on this phone,
 * where the app is listening.
 */
@Composable
internal fun SpotifySignInContent(dataDir: String, onSuccess: () -> Unit) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val russian = LocalAppStrings.current.localeTag.startsWith("ru")
    var waiting by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    DisposableEffect(Unit) {
        onDispose { if (waiting) spotifyCancelSignIn(dataDir) }
    }

    fun signIn() {
        waiting = true
        error = null
        val browser = object : SpotifyBrowser {
            override fun open(url: String) {
                val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url))
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                runCatching { context.startActivity(intent) }
            }
        }
        scope.launch {
            val result = withContext(Dispatchers.IO) { spotifySignIn(dataDir, browser) }
            waiting = false
            if (result.ok) onSuccess() else error = result.error
        }
    }

    Column(
        modifier = Modifier.fillMaxSize().padding(24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically),
    ) {
        Text(
            text = if (russian) {
                "Вход откроется в браузере. Для воспроизведения нужен Spotify Premium."
            } else {
                "Sign-in opens in your browser. Playback needs Spotify Premium."
            },
            color = KasanaTextSecondary,
            textAlign = TextAlign.Center,
        )
        if (waiting) {
            CircularProgressIndicator()
        } else {
            Button(onClick = ::signIn) {
                Text(if (russian) "Войти в Spotify" else "Sign in to Spotify")
            }
        }
        error?.let { Text(it, color = KasanaTextMuted, textAlign = TextAlign.Center) }
    }
}
