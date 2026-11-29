package uk.ewancroft.minefetch.util

import org.junit.Assert.assertEquals
import org.junit.Test
import java.io.File

class SysInfoReaderTest {

    @Test
    fun `converts fastfetch uptime milliseconds to a duration`() {
        val file = File.createTempFile("minefetch-host", ".json")
        file.writeText(
            """
            [
              { "type": "Uptime", "result": { "uptime": 90061000 } }
            ]
            """.trimIndent()
        )

        try {
            assertEquals("1d 1h 1m", SysInfoReader(file.absolutePath).readHostInfo()?.uptime)
        } finally {
            file.delete()
        }
    }
}
