plugins {
    alias(libs.plugins.android.application)
}

// The key the published APKs are signed with. An APK signed with any other one
// does not install over the app people already have. It is not in the
// repository: it is looked for in the `_predani` folder beside the checkout, or
// where `-PstreamphoneKeystore=…` says.
val releaseKey: File? = (findProperty("streamphoneKeystore") as String?)?.let { file(it) }
    ?: listOf("../_predani", "../../_predani").map { rootDir.resolve("$it/android-klic/debug.keystore") }.firstOrNull { it.isFile }

android {
    namespace = "app.streamphone"
    compileSdk {
        version = release(37)
    }

    defaultConfig {
        applicationId = "app.streamphone"
        // Android 8: the oldest phones the dashboard itself supports.
        minSdk = 26
        targetSdk = 37
        versionCode = 10600
        versionName = "1.6.0"
        // Where the app asks for new versions; `-PupdateApi=…` points a test
        // build at a stand-in.
        val updateApi = (project.findProperty("updateApi") as String?)
            ?: "https://api.github.com/repos/opdev-271/StreamPhone/releases?per_page=20"
        buildConfigField("String", "UPDATE_API", "\"$updateApi\"")
    }

    buildFeatures {
        buildConfig = true
    }

    signingConfigs {
        if (releaseKey != null) {
            create("streamphone") {
                storeFile = releaseKey
                // A debug key made by the Android tools: these are the same everywhere.
                storePassword = "android"
                keyAlias = "androiddebugkey"
                keyPassword = "android"
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            // See README ("Signing"). Unlike a debug build it is not debuggable.
            if (releaseKey == null) logger.warn("StreamPhone's key was not found: this APK will not install over a published one.")
            signingConfig = signingConfigs.getByName(if (releaseKey != null) "streamphone" else "debug")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
}

dependencies {
    // The QR scanner for pairing over Wi-Fi.
    implementation(libs.zxing.embedded)
    // The scanner asks for the camera permission through AndroidX, which it
    // does not bring along itself; without it the app closes when scanning.
    implementation(libs.androidx.core)
}
