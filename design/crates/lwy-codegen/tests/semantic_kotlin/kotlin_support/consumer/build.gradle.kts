import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import org.jetbrains.kotlin.gradle.dsl.KotlinVersion

plugins { kotlin("jvm") version "2.3.10"; application }
kotlin {
    jvmToolchain(17)
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
        languageVersion.set(KotlinVersion.KOTLIN_2_3)
        apiVersion.set(KotlinVersion.KOTLIN_2_3)
        allWarningsAsErrors.set(true)
    }
}
dependencies {
    implementation(files(providers.gradleProperty("generatedJar"), providers.gradleProperty("lwyAppCoreJar")))
    implementation(kotlin("stdlib", "2.3.10"))
}
application { mainClass.set("consumer.MainKt") }
