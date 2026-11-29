package uk.ewancroft.minefetch.command

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Test
import java.io.File

class MinefetchSummaryTest {

    @Test
    fun `plain output matches the shared display fixture`() {
        val fixtureFile = listOfNotNull(
            System.getenv("MINEFETCH_CORE_DIR")?.let { File(it, "display-fixture.json") },
            File("../core/display-fixture.json"),
            File("core/display-fixture.json"),
        ).firstOrNull { it.isFile } ?: error("Could not find core/display-fixture.json")

        val fixture = JSONObject(fixtureFile.readText())
        val values = fixture.getJSONObject("values")

        val expected = fixture.getJSONArray("expected_lines").let { lines ->
            (0 until lines.length()).map { lines.getString(it) }
        }

        assertEquals(expected, MinefetchSummary.plainLines(values.toDisplayValues()))
    }

    private fun JSONObject.toDisplayValues(): DisplayValues = DisplayValues(
        os = getString("os"),
        kernel = getString("kernel"),
        cpu = getString("cpu"),
        memory = getString("memory"),
        disk = getString("disk"),
        uptime = getString("uptime"),
        packages = getString("packages"),
        version = getString("version"),
        java = getString("java"),
        players = getString("players"),
        serverMemory = getString("server_memory"),
        tps = getDouble("tps"),
        plugins = getString("plugins"),
        cores = getString("cores"),
    )
}
