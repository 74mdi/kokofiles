package com.kokofiles.app

import com.kokofiles.app.ui.ImageSniff
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The viewer's sentence depends on this answer, so the answer is checked here: a file
 * whose bytes are not an image must not be called an image, and a file whose name lies
 * about its type must be judged on its bytes.
 */
class ImageSniffTest {

    private fun bytes(vararg b: Int) = ByteArray(b.size) { b[it].toByte() }

    @Test
    fun pngAndJpegAndGifAndBmpAreImages() {
        assertTrue(ImageSniff.looksLikeImage(bytes(0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0)))
        assertTrue(ImageSniff.looksLikeImage(bytes(0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10)))
        assertTrue(ImageSniff.looksLikeImage("GIF89a....".toByteArray()))
        assertTrue(ImageSniff.looksLikeImage(bytes('B'.code, 'M'.code, 0, 0)))
    }

    @Test
    fun webpIsAnImage() {
        val b = "RIFF\u0000\u0000\u0000\u0000WEBPVP8 ".toByteArray(Charsets.US_ASCII)
        assertTrue(ImageSniff.looksLikeImage(b))
    }

    @Test
    fun heifIsAnImage() {
        val b = "\u0000\u0000\u0000\u0018ftypheic".toByteArray(Charsets.ISO_8859_1)
        assertTrue(ImageSniff.looksLikeImage(b))
    }

    @Test
    fun textAndRandomBytesAreNotImages() {
        assertFalse(ImageSniff.looksLikeImage("hello, this is a text file\n".toByteArray()))
        assertFalse(ImageSniff.looksLikeImage(ByteArray(0)))
        assertFalse(ImageSniff.looksLikeImage(bytes(1, 2)))
        assertFalse(ImageSniff.looksLikeImage(ByteArray(4096) { (it * 31 % 251).toByte() }))
    }

    @Test
    fun aRiffThatIsNotWebpIsNotAnImage() {
        val wav = "RIFF\u0000\u0000\u0000\u0000WAVEfmt ".toByteArray(Charsets.US_ASCII)
        assertFalse(ImageSniff.looksLikeImage(wav))
    }
}
