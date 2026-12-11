The Android app for a KFiles server you run yourself.

**What this is:** a debug build of `com.kokofiles.app`, the native Kotlin + Jetpack Compose client (no WebView). Point it at your own KFiles server, either by typing the address or by scanning the pairing QR the server shows in Settings, then browse, upload, download, share, and turn on camera backup.

**What it is not:** this has never been run on a phone or emulator. It compiles and packages in CI, nothing more. Cold start time, frame rate, memory use and every screen's behaviour are unmeasured. Expect things to be broken; that is what an alpha is for.

**How it is signed:** with the Android debug key, not a release key. Android will warn about an unknown app when you sideload it, and it cannot go on the Play Store. Installing over a later build signed with a different key means uninstalling first.

**Install:** download `app-debug.apk` below, open it on the phone, allow install from this source when Android asks. Needs Android 8.0 (API 26) or newer.

**Pairing:** run the server, sign in on the web, open Settings, show the pairing QR, and scan it from the app. Or type the server address and sign in with the same account.
