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

    /**
     * The last design.json the server sent, kept as the payload itself. The phone
     * wears the server's designs, and a phone that is offline keeps the one it last
     * saw rather than falling back to a table baked into the app.
     */
    var designsCache: String
        get() = sp.getString("designs_cache", "") ?: ""
        set(value) = sp.edit { putString("designs_cache", value) }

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

    // The Files screen's view mode. It is stored here and not only in the screen's
    // saved instance state because a force-stop takes that state with it, and the
    // screen came back as the list after a kill that followed a grid (run 53083452292).
    var filesGrid: Boolean
        get() = sp.getBoolean("files_grid", false)
        set(value) = sp.edit { putBoolean("files_grid", value) }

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

    // lastBackedUpMillis is the mark the worker uses to decide what is new, and it
    // only moves when a pass finished cleanly. The three below are what the screen
    // reports: when the last attempt was, what it managed, and why it stopped short
    // if it did. A screen that says "last run" without them cannot tell a backup
    // from a failure.
    // What the camera backup has already sent, keyed by media store id, modified
    // time and size, holding the sha256 it sent. It only avoids re-hashing photos
    // that have not changed; the decision about whether a photo is backed up is
    // made against the server's content, never against this.
    var backupIndex: Set<String>
        get() = sp.getStringSet("backup_index", emptySet()) ?: emptySet()
        set(value) = sp.edit { putStringSet("backup_index", value) }

    var lastBackedUpMillis: Long
        get() = sp.getLong("last_backup", 0L)
        set(value) = sp.edit { putLong("last_backup", value) }

    var lastAttemptMillis: Long
        get() = sp.getLong("last_attempt", 0L)
        set(value) = sp.edit { putLong("last_attempt", value) }

    var lastUploadedCount: Int
        get() = sp.getInt("last_uploaded", 0)
        set(value) = sp.edit { putInt("last_uploaded", value) }

    var lastFailedCount: Int
        get() = sp.getInt("last_failed", 0)
        set(value) = sp.edit { putInt("last_failed", value) }

    var lastSkippedCount: Int
        get() = sp.getInt("last_skipped", 0)
        set(value) = sp.edit { putInt("last_skipped", value) }

    var lastBackupError: String?
        get() = sp.getString("last_backup_error", null)
        set(value) = sp.edit { if (value == null) remove("last_backup_error") else putString("last_backup_error", value) }

    fun clear() = sp.edit { clear() }

    /**
     * Lets a screen follow writes the worker makes while it is open. The worker saves
     * its counts at the end of a pass from its own thread, and a screen that read them
     * once at composition would show a run that never happened.
     */
    fun listen(listener: android.content.SharedPreferences.OnSharedPreferenceChangeListener) {
        sp.registerOnSharedPreferenceChangeListener(listener)
    }

    fun unlisten(listener: android.content.SharedPreferences.OnSharedPreferenceChangeListener) {
        sp.unregisterOnSharedPreferenceChangeListener(listener)
    }
}
