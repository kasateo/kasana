package io.github.kasateo.kasana.player

import android.content.Context
import uniffi.kasana_ffi.SpotifyTicket
import uniffi.kasana_ffi.StreamInfo
import uniffi.kasana_ffi.spotifyTicket
import java.math.BigInteger
import java.util.concurrent.ConcurrentHashMap
import javax.crypto.Cipher
import javax.crypto.spec.IvParameterSpec
import javax.crypto.spec.SecretKeySpec

private const val BLOCK = 16L

/** The keys of the Spotify files the player has been handed, by their address. */
internal object SpotifyStreams {
    private val tickets = ConcurrentHashMap<String, SpotifyTicket>()

    fun resolve(context: Context, trackId: String, quality: String): StreamInfo {
        val ticket = spotifyTicket(context.filesDir.absolutePath, trackId, quality)
        val url = ticket.urls.first()
        tickets[url] = ticket
        return StreamInfo(url, emptyMap(), "audio/ogg", null, null)
    }

    fun ticket(url: String): SpotifyTicket? = tickets[url]

    /** A cipher that decrypts the file from [offset] bytes in. */
    fun cipher(ticket: SpotifyTicket, offset: Long): Cipher {
        val counter = BigInteger(1, ticket.counter)
            .add(BigInteger.valueOf(offset / BLOCK))
            .toByteArray()
        val iv = ByteArray(16)
        val length = minOf(counter.size, iv.size)
        System.arraycopy(counter, counter.size - length, iv, iv.size - length, length)
        val cipher = Cipher.getInstance("AES/CTR/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, SecretKeySpec(ticket.key, "AES"), IvParameterSpec(iv))
        cipher.update(ByteArray((offset % BLOCK).toInt()))
        return cipher
    }
}
