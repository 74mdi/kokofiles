package com.kokofiles.app.ui

/**
 * Whether a file's first bytes are one of the image formats Android draws.
 *
 * The viewer needs this to keep two different failures apart: a file that is not an
 * image at all, and an image the decoder refused. The extension cannot answer it - the
 * seeded fixture in the evidence run is a PNG named .jpg - so the answer comes from the
 * bytes, which is the only place it exists.
 */
object ImageSniff {

    fun looksLikeImage(bytes: ByteArray): Boolean = when {
        bytes.size >= 8 && bytes.hasPrefix(byteArrayOf(0x89.toByte(), 'P'.code.toByte(), 'N'.code.toByte(), 'G'.code.toByte())) -> true
        bytes.size >= 3 && bytes[0] == 0xFF.toByte() && bytes[1] == 0xD8.toByte() && bytes[2] == 0xFF.toByte() -> true
        bytes.size >= 6 && bytes.hasPrefix("GIF87a".toByteArray()) -> true
        bytes.size >= 6 && bytes.hasPrefix("GIF89a".toByteArray()) -> true
        // RIFF....WEBP
        bytes.size >= 12 && bytes.hasPrefix("RIFF".toByteArray()) &&
            String(bytes, 8, 4, Charsets.US_ASCII) == "WEBP" -> true
        bytes.size >= 2 && bytes[0] == 'B'.code.toByte() && bytes[1] == 'M'.code.toByte() -> true
        // HEIF and AVIF: a box type at offset 4, the brand at offset 8.
        bytes.size >= 12 && String(bytes, 4, 4, Charsets.US_ASCII) == "ftyp" -> true
        else -> false
    }

    private fun ByteArray.hasPrefix(prefix: ByteArray): Boolean {
        if (size < prefix.size) return false
        for (i in prefix.indices) if (this[i] != prefix[i]) return false
        return true
    }
}
