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

The APK attached to a tagged release is `assembleRelease`, shrunk by R8 and
signed with the project's own release key. That key is not in this repository:
the release workflow decodes it from the repository secrets
`KF_KEYSTORE_BASE64`, `KF_KEYSTORE_PASSWORD`, `KF_KEY_ALIAS` and
`KF_KEY_PASSWORD` into a file outside the checkout, exports `KF_KEYSTORE_FILE`,
and Gradle signs with it.

`app/build.gradle.kts` reads those four from the environment. With none of them
set the release build is unsigned rather than failing, so `assembleRelease`
works on a machine with no keystore and writes `app-release-unsigned.apk`. The
debug variant is still signed with the Android debug key and carries the
`.debug` application id, so it installs beside a release build.

The debug build has `applicationIdSuffix = ".debug"`, so it is a different app
(`com.kokofiles.app.debug`) from the release build (`com.kokofiles.app`). Installing the
release does not upgrade a debug install and does not inherit its data or pairing.

Three things follow for anyone installing a release APK:

- **Updates must keep the same signature.** Android refuses an upgrade signed
  with a different key. If the key is ever replaced, the app has to be
  uninstalled first, which takes its local database with it.
- **Back up the key.** It is in the repository secrets and nowhere else. Losing
  it means the next release cannot upgrade the last one.
- **versionCode comes from the tag**, by `scripts/android-version-code.sh`, and rises
  across prereleases and finals: `0.1.0-alpha.14` is 100114 and `0.1.0` will be 100999.
