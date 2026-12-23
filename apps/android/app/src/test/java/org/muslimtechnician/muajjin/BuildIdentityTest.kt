package org.muslimtechnician.muajjin

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Guards the build identity of this temporary repository.
 *
 * These values are easy to change by accident while the project is being set up, and each
 * change has a consequence: a different application id means the app cannot read the data of
 * the released app, and a version code below 275 means it cannot be installed as an upgrade.
 *
 * Unit tests run against the debug variant, so the assertions include the `.debug` suffix.
 * The release variant drops that suffix; CI checks the packaged release manifest separately.
 */
class BuildIdentityTest {

    @Test
    fun debugBuildUsesTheTemporaryIdWithDebugSuffix() {
        assertEquals("org.muslimtechnician.muajjin.next.debug", BuildConfig.APPLICATION_ID)
    }

    @Test
    fun temporaryIdIsNotTheReleasedId() {
        assertNotEquals("org.muslimtechnician.muajjin", BuildConfig.APPLICATION_ID)
        assertTrue(BuildConfig.APPLICATION_ID.startsWith("org.muslimtechnician.muajjin.next"))
    }

    @Test
    fun developmentVersionIsBelowTheNextRelease() {
        assertEquals("0.1.0", BuildConfig.VERSION_NAME)
        assertEquals(1, BuildConfig.VERSION_CODE)
    }
}
