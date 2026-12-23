// Plugins are resolved once here and applied in the module that needs them.
// Kotlin compilation comes from AGP's built-in Kotlin support (AGP 9+), so no Kotlin
// Android plugin is declared.
plugins {
    alias(libs.plugins.android.application) apply false
    alias(libs.plugins.kotlin.compose) apply false
}
