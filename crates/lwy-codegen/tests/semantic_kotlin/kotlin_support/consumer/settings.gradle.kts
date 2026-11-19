pluginManagement { repositories { gradlePluginPortal(); mavenCentral() } }
require(org.gradle.util.GradleVersion.current() == org.gradle.util.GradleVersion.version("9.0.0")) {
    "Kotlin/JVM17 recipe requires Gradle 9.0.0"
}
require(Runtime.version().toString().substringBefore("+") == "17.0.2") {
    "Kotlin/JVM17 recipe requires the selected JDK 17.0.2"
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories { mavenCentral() }
}
rootProject.name = "kotlin-semantic-consumer"
