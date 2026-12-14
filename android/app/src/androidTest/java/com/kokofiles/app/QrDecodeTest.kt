package com.kokofiles.app

import androidx.test.ext.junit.runners.AndroidJUnit4
import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.QRCodeWriter
import com.kokofiles.app.ui.QrDecoder
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The pairing code's payload path, without a camera.
 *
 * The acceptance item is QR pairing end to end. The handshake itself is proven by the
 * capture, which mints a code from the server and ends with the app showing Files. What
 * this test covers is the step in between: a QR image turned into the luminance frame a
 * camera would hand over, decoded by the same function the analyzer calls.
 *
 * It does not prove a camera scan. Autofocus, framing, a person pointing the phone: none
 * of that is in here, and the report says so rather than implying otherwise.
 */
@RunWith(AndroidJUnit4::class)
class QrDecodeTest {

    /** The payload the Connect screen's QR carries, in the shape the server mints. */
    private val payload = "kfiles://pair?url=http%3A%2F%2F10.0.2.2%3A8787&code=3AF6369684"

    private fun frameOf(text: String, size: Int = 480): Triple<ByteArray, Int, Int> {
        val matrix = QRCodeWriter().encode(
            text,
            BarcodeFormat.QR_CODE,
            size,
            size,
            mapOf(EncodeHintType.MARGIN to 1),
        )
        // A luminance plane the size of a camera frame: white everywhere, black where
        // the code is dark, which is what the sensor would hand to the analyzer.
        val data = ByteArray(size * size) { 0xFF.toByte() }
        for (y in 0 until size) {
            for (x in 0 until size) {
                if (matrix.get(x, y)) data[y * size + x] = 0x00
            }
        }
        return Triple(data, size, size)
    }

    @Test
    fun thePairingPayloadSurvivesTheFrameACameraWouldHandOver() {
        val (data, stride, height) = frameOf(payload)
        assertEquals(payload, QrDecoder.decode(data, stride, stride, height))
    }

    @Test
    fun aFrameWithNoCodeDecodesToNothingRatherThanToNonsense() {
        val blank = ByteArray(480 * 480) { 0xFF.toByte() }
        assertNull(QrDecoder.decode(blank, 480, 480, 480))
    }

    @Test
    fun aStrideWiderThanTheFrameStillDecodes() {
        // Camera planes are usually padded: a 480-wide code in a 512-byte stride is the
        // case that broke when the width was passed as the stride.
        val (data, _, height) = frameOf(payload)
        val stride = 512
        val padded = ByteArray(stride * height) { 0xFF.toByte() }
        for (y in 0 until height) {
            System.arraycopy(data, y * 480, padded, y * stride, 480)
        }
        assertEquals(payload, QrDecoder.decode(padded, stride, 480, height))
    }
}
