plugins {
    id("com.android.application")
}

val signingValues = listOf(
    "XDFU_KEYSTORE", "XDFU_STORE_PASSWORD", "XDFU_KEY_ALIAS", "XDFU_KEY_PASSWORD"
).associateWith { providers.environmentVariable(it).orNull }
val hasReleaseSigning = signingValues.values.all { !it.isNullOrBlank() }

if (providers.gradleProperty("requireReleaseSigning").orNull == "true" && !hasReleaseSigning) {
    error("Release signing requires all four XDFU_* signing environment variables.")
}

android {
    namespace = "io.github.qingchanyo.xiaomidistfileunlock"
    compileSdk = 37
    buildToolsVersion = "37.0.0"
    enableKotlin = false

    defaultConfig {
        applicationId = "io.github.qingchanyo.xiaomidistfileunlock"
        minSdk = 26
        targetSdk = 37
        versionCode = 1
        versionName = "1.0.0"
    }

    signingConfigs.getByName("debug") {
        storeFile = rootProject.file(".signing/debug.keystore")
    }

    if (hasReleaseSigning) {
        signingConfigs.create("localRelease") {
            storeFile = file(signingValues.getValue("XDFU_KEYSTORE")!!)
            storePassword = signingValues.getValue("XDFU_STORE_PASSWORD")
            keyAlias = signingValues.getValue("XDFU_KEY_ALIAS")
            keyPassword = signingValues.getValue("XDFU_KEY_PASSWORD")
            enableV1Signing = false
            enableV2Signing = true
            enableV3Signing = true
        }
    }

    buildTypes {
        debug {
            applicationIdSuffix = ".debug"
            versionNameSuffix = "-debug"
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            if (hasReleaseSigning) {
                signingConfig = signingConfigs.getByName("localRelease")
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    lint {
        abortOnError = true
        checkReleaseBuilds = true
    }
}

dependencies {
    // Supplied by the framework at runtime; never package the API into the APK.
    compileOnly("io.github.libxposed:api:102.0.0")
    testImplementation("io.github.libxposed:api:102.0.0")
    testImplementation("junit:junit:4.13.2")
}
