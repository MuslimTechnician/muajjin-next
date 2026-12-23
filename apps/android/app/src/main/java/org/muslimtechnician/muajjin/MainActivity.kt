package org.muslimtechnician.muajjin

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import org.muslimtechnician.muajjin.core.engineVersion

/**
 * The single activity of the foundation build.
 *
 * It owns the window and nothing else: calculation belongs to the Rust engine, and the
 * screen to composables. Keeping the activity empty is what keeps the Kotlin side free of
 * logic that would have to be reimplemented for iOS and web.
 */
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        // The one engine call in the app: a synchronous read of the engine version, used to
        // prove the Rust -> UniFFI -> Kotlin path on a real device.
        val version = engineVersion()

        setContent {
            MuajjinTheme {
                FoundationScreen(engineVersion = version)
            }
        }
    }
}
