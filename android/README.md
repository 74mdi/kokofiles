# KFiles for Android

Kotlin + Jetpack Compose only. No WebView, no Flutter, no Firebase, no analytics. Application id `com.kokofiles.app`, `minSdk 26`.

## Build

```sh
cd android
gradle assembleDebug          # or ./gradlew assembleDebug once a wrapper is added
```

The APK lands in `app/build/outputs/apk/debug/`. `.github/workflows/android.yml` builds it on every push that touches `android/` and uploads it as an artifact, so "does it compile" is answered by CI, not by a claim.

## What is here

- **Files**: browse the server's tree, open folders, upload any file through the system picker, share or delete a row.
- **Transfers**: the camera-backup state and the last run.
- **Links**: shared links with revoke.
- **Settings**: the design switch (Ink / Trove), theme, camera-backup rules (Wi-Fi, charging), "Back up now", unpair.
- **Connect**: paste the pairing code from the web client; the app claims it and keeps a device token, never the password.
- **Camera backup**: a `WorkManager` periodic worker (6 h, network-constrained) that walks `MediaStore` images newer than the last run, skips anything already on the server by name and size, and uploads the rest through the same chunked, resumable endpoint the web client uses. One chunk in flight at a time; a lost connection resumes from the server's state.

Compose performance rules are applied where they matter: `LazyColumn` with stable keys, no state writes during composition, and thumbnails are left to Coil's cache rather than decoded on the main thread.

## Deviations from the spec's dependency list, and why

- **No Room.** The transfer queue is one in-flight upload plus the server's own resume state, so a database adds a KSP round trip and a schema for nothing. Persistence is `SharedPreferences` (server, token, rules, last run).
- **`com.google.zxing:core` instead of "zxing-lite".** There is no `zxing-lite` artifact. Pairing takes a pasted code today; decoding a QR from a screenshot with ZXing core is the next step and needs no camera permission.
- **No CameraX.** Camera *backup* reads the existing Camera Roll through `MediaStore`, which needs no camera permission. Scanning a QR with the camera would add CameraX, which is not on the spec's list, so it waits for a decision.
- **Fonts.** Ink uses the platform sans and mono; Trove uses a serif display face as a stand-in. Shipping Alata, Instrument Sans and Source Code Pro means adding the font files to `res/font` (they are licensed for it) and pointing the token layer at them.

## Not yet verified

Nothing in this module has been compiled on a device or an emulator here: this sandbox has no Android SDK, no JDK 17 and no Gradle. The first honest statement about it will come from the `android` workflow run, and the cold-start, scroll-fps and memory budgets stay unmeasured until there is a build on real hardware.

## Signing

`assembleDebug` and `assembleRelease` in CI are both signed with the Android
debug key, so both install by sideload. `assembleRelease` turns on R8 shrinking;
that is the only difference that matters for behaviour. Neither is Play-ready,
and a build signed with a different key will not install over them: uninstall
first.

A real release key is a file the owner has to supply. Until then, treat every
APK from this repo as a debug-key build.
