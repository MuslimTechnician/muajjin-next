plugins {
    alias(libs.plugins.android.application)
    // Kotlin itself comes from AGP's built-in Kotlin support (AGP 9+); only the Compose
    // compiler plugin is declared. Declaring it also pins the Kotlin Gradle plugin version.
    alias(libs.plugins.kotlin.compose)
}

// The repository root holds the Cargo workspace; this module is apps/android/app.
val repoRoot: File = rootProject.projectDir.parentFile.parentFile

// Everything the Rust toolchain produces lands in the build directory and is never committed.
val generatedUniffiKotlin = layout.buildDirectory.dir("generated/uniffi/kotlin")
val rustJniLibs = layout.buildDirectory.dir("rustJniLibs")
val generatedI18nRes = layout.buildDirectory.dir("generated/i18n/res")

// 32-bit x86 devices are no longer supported; these three ABIs cover every device that can
// install the app.
val androidAbis = listOf("arm64-v8a", "armeabi-v7a", "x86_64")

// ---------------------------------------------------------------------------------------
// Generated inputs
// ---------------------------------------------------------------------------------------

val buildRustAndroid = tasks.register<Exec>("buildRustAndroid") {
    group = "build"
    description = "Cross-compiles the Rust engine for Android and generates the Kotlin bindings."

    workingDir = repoRoot
    commandLine("bash", "scripts/build-rust-android.sh")
    environment("MUAJJIN_ABIS", androidAbis.joinToString(","))

    inputs.files(
        repoRoot.resolve("Cargo.toml"),
        repoRoot.resolve("Cargo.lock"),
        repoRoot.resolve("rust-toolchain.toml"),
        repoRoot.resolve("ffi/uniffi.toml"),
        repoRoot.resolve("scripts/build-rust-android.sh"),
    )
    inputs.dir(repoRoot.resolve("core/src"))
    inputs.dir(repoRoot.resolve("ffi/src"))

    outputs.dir(generatedUniffiKotlin)
    outputs.dir(rustJniLibs)
}

val generateI18nResources = tasks.register<Exec>("generateI18nResources") {
    group = "build"
    description = "Generates Android string resources from i18n/en.json and i18n/bn.json."

    workingDir = repoRoot
    commandLine(
        "cargo",
        "run",
        "--quiet",
        "--locked",
        "--package",
        "xtask",
        "--",
        "i18n",
        "generate",
    )

    inputs.dir(repoRoot.resolve("i18n"))
    inputs.dir(repoRoot.resolve("xtask/src"))

    outputs.dir(generatedI18nRes)
}

tasks.named("preBuild") {
    dependsOn(buildRustAndroid, generateI18nResources)
}

// Unit tests and lint compile the Kotlin sources without going through preBuild, so the
// generated inputs must be wired into every Kotlin compilation as well.
tasks.withType<org.jetbrains.kotlin.gradle.tasks.KotlinCompile>().configureEach {
    dependsOn(buildRustAndroid, generateI18nResources)
}

// ---------------------------------------------------------------------------------------
// Android configuration
// ---------------------------------------------------------------------------------------

android {
    // Fixed API surface. The applicationId is temporary (see defaultConfig); the namespace
    // is the permanent one so that a merge back into MuslimTechnician/muajjin changes nothing
    // about the code.
    namespace = "org.muslimtechnician.muajjin"
    // Compose 1.13 is built against API 37.1+, so the minor API level is pinned too.
    compileSdk = 37
    compileSdkMinor = 2
    buildToolsVersion = "37.0.0"
    ndkVersion = "28.2.13676358"

    defaultConfig {
        // Temporary identity for this repository. It cannot read the data of the released
        // app (org.muslimtechnician.muajjin); migration is designed for the final switch
        // back to that id. See docs/decisions/0002-data-migration.md.
        applicationId = "org.muslimtechnician.muajjin.next"

        minSdk = 24
        targetSdk = 37

        // Development version. The first release after the merge back continues the old
        // version series at 300 / 3.0.0 (currently 2.7.5 / 275).
        versionCode = 1
        versionName = "0.1.0"

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"

        ndk {
            abiFilters += androidAbis
        }
    }

    buildTypes {
        debug {
            applicationIdSuffix = ".debug"
            isDebuggable = true
            isMinifyEnabled = false
        }
        release {
            // The release build stays unsigned in this repository: signing happens only
            // after the merge back, with the existing release key.
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
        }
    }

    // F-Droid rejects the AGP "Dependency metadata" signing block in upstream binaries, and
    // it would make byte comparison between builds harder. Both are off from day one.
    dependenciesInfo {
        includeInApk = false
        includeInBundle = false
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        buildConfig = true
        compose = true
    }

    sourceSets {
        getByName("main") {
            // UniFFI output and localized resources are build outputs, not sources. Plain
            // paths are used (not providers) because the task dependencies are declared above.
            kotlin.directories += file("build/generated/uniffi/kotlin").path
            jniLibs.srcDir(file("build/rustJniLibs"))
            res.srcDir(file("build/generated/i18n/res"))
        }
    }

    packaging {
        jniLibs {
            // Uncompressed, page-aligned libraries; the platform maps them directly.
            useLegacyPackaging = false
        }
    }

    lint {
        checkDependencies = true
        abortOnError = true
    }
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.tooling.preview)

    // Required by the generated UniFFI Kotlin bindings.
    implementation(libs.jna)

    testImplementation(libs.junit)
}
