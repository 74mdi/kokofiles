package com.kokofiles.app

import android.app.Application
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.work.CameraBackupWorker

class KFilesApp : Application() {
    lateinit var prefs: Prefs
        private set

    override fun onCreate() {
        super.onCreate()
        prefs = Prefs(this)
        CameraBackupWorker.schedule(this, prefs)
    }
}
