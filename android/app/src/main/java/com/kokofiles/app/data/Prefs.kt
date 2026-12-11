package com.kokofiles.app.data

import android.content.Context
import androidx.core.content.edit

/** Small, boring persistence: server address, device token, appearance, backup rules. */
class Prefs(context: Context) {

    private val sp = context.getSharedPreferences("kfiles", Context.MODE_PRIVATE)

    var serverUrl: String
        get() = sp.getString("server_url", "") ?: ""
        set(value) = sp.edit { putString("server_url", value.trimEnd('/')) }

    var token: String?
        get() = sp.getString("token", null)
        set(value) = sp.edit { putString("token", value) }

    var deviceName: String
        get() = sp.getString("device_name", android.os.Build.MODEL ?: "Android device") ?: "Android device"
        set(value) = sp.edit { putString("device_name", value) }

    var design: String
        get() = sp.getString("design", "ink") ?: "ink"
        set(value) = sp.edit { putString("design", value) }

    var theme: String
        get() = sp.getString("theme", "system") ?: "system"
        set(value) = sp.edit { putString("theme", value) }

    var scale: String
        get() = sp.getString("scale", "stone") ?: "stone"
        set(value) = sp.edit { putString("scale", value) }

    // Empty means the design's own accent, which is what the site stores too.
    var accent: String
        get() = sp.getString("accent", "") ?: ""
        set(value) = sp.edit { putString("accent", value) }

    var density: String
        get() = sp.getString("density", "comfortable") ?: "comfortable"
        set(value) = sp.edit { putString("density", value) }

    // "auto" follows the system's animator duration scale, "reduce" turns the
    // app's own motion off. The site stores the same two values.
    var reducedMotion: String
        get() = sp.getString("reduced_motion", "auto") ?: "auto"
        set(value) = sp.edit { putString("reduced_motion", value) }

    var cameraBackup: Boolean
        get() = sp.getBoolean("camera_backup", false)
        set(value) = sp.edit { putBoolean("camera_backup", value) }

    var wifiOnly: Boolean
        get() = sp.getBoolean("wifi_only", true)
        set(value) = sp.edit { putBoolean("wifi_only", value) }

    var chargingOnly: Boolean
        get() = sp.getBoolean("charging_only", false)
        set(value) = sp.edit { putBoolean("charging_only", value) }

    var cameraFolder: String
        get() = sp.getString("camera_folder", "/Camera Roll") ?: "/Camera Roll"
        set(value) = sp.edit { putString("camera_folder", value) }

    var lastBackedUpMillis: Long
        get() = sp.getLong("last_backup", 0L)
        set(value) = sp.edit { putLong("last_backup", value) }

    fun clear() = sp.edit { clear() }
}
