import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

val repoRoot = rootProject.projectDir.parentFile
val isReleaseBuild = gradle.startParameter.taskNames.any {
    it.contains("Release", ignoreCase = true)
}
val rustProfile = if (isReleaseBuild) "release" else "debug"
// Android ABI to Rust target.
val abis = mapOf(
    "arm64-v8a" to "aarch64-linux-android",
    "armeabi-v7a" to "armv7-linux-androideabi",
    "x86_64" to "x86_64-linux-android",
)
fun rustLibFor(target: String) = repoRoot.resolve("target/$target/$rustProfile/libkasana_ffi.so")
val rustLib = rustLibFor("aarch64-linux-android")
val appVersionName = providers.gradleProperty("kasanaVersionName").orElse("0.1.0").get()
val appVersionCode = providers.gradleProperty("kasanaVersionCode").map(String::toInt).orElse(1).get()

val buildRustLib = tasks.register("buildRustLib")
val copyRustLib = tasks.register("copyRustLib")

abis.forEach { (abi, target) ->
    val build = tasks.register<Exec>("buildRustLib-$abi") {
        workingDir = repoRoot
        val flags = "CARGO_TARGET_" + target.uppercase().replace('-', '_') + "_RUSTFLAGS"
        environment(
            flags,
            listOfNotNull(
                System.getenv(flags)?.takeIf { it.isNotBlank() },
                "-C link-arg=-Wl,-z,max-page-size=16384",
            ).joinToString(" "),
        )
        val args = mutableListOf("cargo", "build", "-p", "kasana-ffi", "--lib", "--target", target)
        if (isReleaseBuild) {
            args += "--release"
        }
        commandLine(args)
    }
    val copy = tasks.register<Copy>("copyRustLib-$abi") {
        dependsOn(build)
        from(rustLibFor(target))
        into(layout.projectDirectory.dir("src/main/jniLibs/$abi"))
    }
    buildRustLib.configure { dependsOn(build) }
    copyRustLib.configure { dependsOn(copy) }
}

val generateUniffiBindings = tasks.register<Exec>("generateUniffiBindings") {
    dependsOn(buildRustLib)
    workingDir = repoRoot
    // Bypass desktop .cargo/config.toml `-fuse-ld=mold` when building the host bindgen binary.
    environment("CARGO_ENCODED_RUSTFLAGS", "")
    commandLine(
        "cargo", "run",
        "-p", "kasana-ffi",
        "--bin", "uniffi-bindgen",
        "--",
        "generate",
        "--no-format",
        "--language", "kotlin",
        "--out-dir", layout.projectDirectory.dir("src/main/java").asFile.absolutePath,
        rustLib.absolutePath,
    )
}

tasks.named("preBuild") {
    dependsOn(copyRustLib, generateUniffiBindings)
}

android {
    namespace = "io.github.kasateo.kasana"
    compileSdk = 35

    defaultConfig {
        applicationId = "io.github.kasateo.kasana"
        minSdk = 26
        targetSdk = 35
        versionCode = appVersionCode
        versionName = appVersionName

        ndk {
            abiFilters += abis.keys
        }
    }

    signingConfigs {
        val ksPath = System.getenv("KASANA_KEYSTORE_PATH")
        if (!ksPath.isNullOrBlank()) {
            create("release") {
                storeFile = file(ksPath)
                storePassword = System.getenv("KASANA_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("KASANA_KEY_ALIAS")
                keyPassword = System.getenv("KASANA_KEY_PASSWORD")
                enableV3Signing = true
            }
        }
    }

    buildTypes {
        debug {
            applicationIdSuffix = ".debug"
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

dependencies {
    val media3Version = "1.6.1"

    implementation(platform("androidx.compose:compose-bom:2025.12.01"))
    implementation("androidx.core:core-ktx:1.16.0")
    implementation("androidx.activity:activity-compose:1.10.1")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.media3:media3-exoplayer:$media3Version")
    implementation("androidx.media3:media3-exoplayer-hls:$media3Version")
    implementation("androidx.media3:media3-session:$media3Version")
    implementation("io.coil-kt:coil-compose:2.7.0")
    implementation("net.java.dev.jna:jna:5.14.0@aar")
}
