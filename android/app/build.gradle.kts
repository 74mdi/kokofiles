plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.serialization")
    id("org.jetbrains.kotlin.plugin.compose")
    id("com.google.devtools.ksp")
}

android {
    namespace = "com.kokofiles.app"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.kokofiles.app"
        minSdk = 26
        targetSdk = 35
        // The tag is the version. It used to be a constant, so every alpha said
        // 0.1.0 in Android's own app list and there was no way to tell which build
        // was installed. The release workflow passes the tag; the default is the
        // last one cut, for the local and instrumented builds.
        versionCode = (project.findProperty("kfVersionCode") as String?)?.toInt() ?: 14
        versionName = (project.findProperty("kfVersion") as String?) ?: "0.1.0-alpha.14"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        vectorDrawables.useSupportLibrary = true
    }

    // The release key is never in this repository. The release workflow decodes it from a
    // repository secret into a file outside the checkout and passes these four through the
    // environment. With none of them set the release build is unsigned instead of broken, so
    // a developer with no keystore can still compile.
    val releaseKeystore = System.getenv("KF_KEYSTORE_FILE")?.takeIf { it.isNotBlank() }?.let { file(it) }
    val releaseStorePassword = System.getenv("KF_KEYSTORE_PASSWORD")?.takeIf { it.isNotBlank() }
    val releaseKeyAlias = System.getenv("KF_KEY_ALIAS")?.takeIf { it.isNotBlank() }
    val releaseKeyPassword = System.getenv("KF_KEY_PASSWORD")?.takeIf { it.isNotBlank() }
    val hasReleaseKey = releaseKeystore != null && releaseStorePassword != null &&
        releaseKeyAlias != null && releaseKeyPassword != null

    signingConfigs {
        if (hasReleaseKey) {
            create("release") {
                storeFile = releaseKeystore
                storePassword = releaseStorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            // Signed with the project's own release key when the four KF_KEY* variables are
            // set, which is what the release workflow does. Without them this stays null and
            // Gradle writes app-release-unsigned.apk.
            if (hasReleaseKey) signingConfig = signingConfigs.getByName("release")
        }
        debug {
            applicationIdSuffix = ".debug"
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlin {
        compilerOptions {
            jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
        }
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    packaging {
        resources.excludes += setOf("/META-INF/{AL2.0,LGPL2.1}")
    }

    // A format string that does not match its arguments is a crash, not a warning. One took the
    // app down at the exact moment a PDF page failed to draw - the sentence that exists to
    // explain a failure was what killed the process - and nothing caught it: lint was never
    // configured here and no workflow ever ran it. These three checks are errors now, and
    // `gradle :app:lintDebug` runs in CI so they are actually looked at.
    lint {
        abortOnError = true
        warningsAsErrors = false
        error += setOf("StringFormatInvalid", "StringFormatCount", "StringFormatMatches")
        // The report is written where a run can pick it up when it fails.
        htmlReport = true
        xmlReport = true
    }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2024.12.01")
    implementation(composeBom)
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-core")
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.8.7")
    implementation("androidx.core:core-ktx:1.15.0")

    implementation("com.squareup.okhttp3:okhttp:4.12.0")
    implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.7.3")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")

    implementation("androidx.room:room-runtime:2.6.1")
    implementation("androidx.room:room-ktx:2.6.1")
    ksp("androidx.room:room-compiler:2.6.1")

    implementation("androidx.work:work-runtime-ktx:2.10.0")
    implementation("io.coil-kt:coil-compose:2.7.0")
    // CameraX for the pairing QR scan. zxing core, already below, does the decode:
    // it needs no Google Play Services, which a self-hosted app cannot assume.
    val cameraX = "1.4.1"
    implementation("androidx.camera:camera-core:$cameraX")
    implementation("androidx.camera:camera-camera2:$cameraX")
    implementation("androidx.camera:camera-lifecycle:$cameraX")
    implementation("androidx.camera:camera-view:$cameraX")
    implementation("com.google.zxing:core:3.5.3")

    debugImplementation("androidx.compose.ui:ui-tooling")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation(composeBom)
    androidTestImplementation("androidx.compose.ui:ui-test-junit4")
    // Puts the ComponentActivity createComposeRule() launches into the debug
    // manifest. Without it every test fails with "Unable to resolve activity".
    debugImplementation("androidx.compose.ui:ui-test-manifest")
    androidTestImplementation("androidx.work:work-testing:2.10.0")
    androidTestImplementation("androidx.test.ext:junit:1.2.1")
}
