package com.kokofiles.app

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.kokofiles.app.ui.KFilesRoot

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        // A file shared into KFiles arrives as this activity's intent, not as a
        // navigation inside it.
        ShareIntake.offer(intent)
        val prefs = (application as KFilesApp).prefs
        setContent { KFilesRoot(prefs) }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        ShareIntake.offer(intent)
    }
}
