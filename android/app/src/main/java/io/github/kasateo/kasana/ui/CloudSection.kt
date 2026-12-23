package io.github.kasateo.kasana.ui

import android.widget.Toast
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import io.github.kasateo.kasana.data.CLOUD_DESKTOP_SETTINGS
import io.github.kasateo.kasana.data.CLOUD_PHONE_SETTINGS
import io.github.kasateo.kasana.data.CloudException
import io.github.kasateo.kasana.data.KasanaCloud
import io.github.kasateo.kasana.data.desktopLyricsStyle
import io.github.kasateo.kasana.i18n.LocalAppStrings
import io.github.kasateo.kasana.i18n.cloudStringsFor
import kotlinx.coroutines.launch

@Composable
internal fun CloudSection(
    settings: KasanaSettingsState,
    onSettingsChange: (KasanaSettingsState) -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val localeTag = LocalAppStrings.current.localeTag
    val strings = remember(localeTag) { cloudStringsFor(localeTag) }
    var busy by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) { KasanaCloud.restore(context) }

    fun say(text: String) = Toast.makeText(context, text, Toast.LENGTH_SHORT).show()

    fun run(action: suspend () -> Unit) {
        busy = true
        scope.launch {
            try {
                action()
                say(strings.done)
            } catch (error: CloudException) {
                say(if (error.status == 404) strings.nothing else strings.failed)
            } catch (_: Exception) {
                say(strings.failed)
            } finally {
                busy = false
            }
        }
    }

    SettingsGroup(title = strings.title) {
        val name = KasanaCloud.username
        if (name == null) {
            SettingsActionRow(
                title = strings.detail,
                subtitle = strings.signInDetail,
                actionLabel = strings.signIn,
                onClick = { if (!KasanaCloud.beginSignIn(context)) say(strings.failed) },
            )
        } else {
            SettingsActionRow(
                title = "${strings.signedInAs} $name",
                subtitle = strings.detail,
                actionLabel = strings.signOut,
                enabled = !busy,
                onClick = { scope.launch { KasanaCloud.signOut(context) } },
            )
            SettingsDivider()
            SettingsActionRow(
                title = strings.upload,
                subtitle = strings.uploadDetail,
                actionLabel = strings.upload,
                enabled = !busy,
                onClick = {
                    run { KasanaCloud.upload(context, CLOUD_PHONE_SETTINGS, KasanaPrefs.exportJson(context)) }
                },
            )
            SettingsDivider()
            SettingsActionRow(
                title = strings.download,
                subtitle = strings.downloadDetail,
                actionLabel = strings.download,
                enabled = !busy,
                onClick = {
                    run {
                        KasanaPrefs.importJson(context, KasanaCloud.download(context, CLOUD_PHONE_SETTINGS))
                        onSettingsChange(KasanaPrefs.load(context))
                    }
                },
            )
            SettingsDivider()
            SettingsActionRow(
                title = strings.fromPcDetail,
                subtitle = strings.detail,
                actionLabel = strings.fromPc,
                enabled = !busy,
                onClick = {
                    run {
                        val style = desktopLyricsStyle(KasanaCloud.download(context, CLOUD_DESKTOP_SETTINGS))
                            ?: throw CloudException(404)
                        onSettingsChange(settings.copy(lyricsStyle = LyricsStyle.fromId(style).id))
                    }
                },
            )
        }
    }
}
