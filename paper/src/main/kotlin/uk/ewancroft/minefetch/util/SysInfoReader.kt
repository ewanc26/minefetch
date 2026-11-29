package uk.ewancroft.minefetch.util

import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.Locale

data class HostInfo(
    val os: String,
    val kernel: String,
    val cpu: String,
    val memory: String,
    val disk: String,
    val uptime: String,
    val packages: String,
)

class SysInfoReader(private val path: String) {

    fun readHostInfo(): HostInfo? {
        val file = File(path)
        if (!file.exists()) return null

        return try {
            val text = file.readText().trim()
            if (text.isEmpty() || text == "null") return null
            val arr = JSONArray(text)
            parseFastfetchJson(arr)
        } catch (_: Exception) {
            null
        }
    }

    fun readAndRefresh(): HostInfo? {
        requestRefresh()
        pollForRefresh()
        return readHostInfo()
    }

    private fun requestRefresh() {
        val trigger = File(File(path).parentFile, ".refresh")
        try {
            trigger.createNewFile()
        } catch (_: Exception) {
        }
    }

    private fun pollForRefresh() {
        val trigger = File(File(path).parentFile, ".refresh")
        var attempts = 0
        while (attempts < 20 && trigger.exists()) {
            try {
                Thread.sleep(250)
            } catch (_: InterruptedException) {
                break
            }
            attempts++
        }
    }

    private fun parseFastfetchJson(arr: JSONArray): HostInfo {
        val map = mutableMapOf<String, Any>()
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            map[obj.getString("type")] = obj.get("result")
        }

        return HostInfo(
            os = parseOs(map),
            kernel = parseKernel(map),
            cpu = parseCpu(map),
            memory = parseMemory(map),
            disk = parseDisk(map),
            uptime = parseUptime(map),
            packages = parsePackages(map),
        )
    }

    private fun parseOs(map: Map<String, Any>): String {
        val os = map["OS"] as? JSONObject ?: return UNAVAILABLE
        val pretty = os.optString("prettyName", "").trim()
        if (pretty.isNotEmpty()) return pretty

        val name = os.optString("name", os.optString("id", "")).trim().ifEmpty { UNAVAILABLE }
        val version = os.optString("version", "").trim()
        val build = os.optString("buildID", "").trim()
        val versionText = when {
            version.isNotEmpty() && build.isNotEmpty() -> "$version ($build)"
            version.isNotEmpty() -> version
            build.isNotEmpty() -> "($build)"
            else -> ""
        }
        return listOf(name, versionText).filter { it.isNotEmpty() }.joinToString(" ")
    }

    private fun parseKernel(map: Map<String, Any>): String {
        val kernel = map["Kernel"] as? JSONObject ?: return UNAVAILABLE
        val name = kernel.optString("name", "").trim()
        val release = kernel.optString("release", "").trim()
        val arch = kernel.optString("architecture", "").trim()
        val value = listOf(name, release, arch).filter { it.isNotEmpty() }.joinToString(" ")
        return value.ifEmpty { UNAVAILABLE }
    }

    private fun parseCpu(map: Map<String, Any>): String {
        val cpu = map["CPU"] as? JSONObject ?: return UNAVAILABLE
        val model = cpu.optString("cpu", "").trim()
        val cores = cpu.optJSONObject("cores")?.let {
            it.optInt("physical", 0)
                .takeIf { count -> count > 0 }
                ?: it.optInt("logical", 0).takeIf { count -> count > 0 }
                ?: it.optInt("online", 0).takeIf { count -> count > 0 }
        } ?: 0
        val mhz = cpu.optJSONObject("frequency")?.optLong("max", 0L) ?: 0L

        return buildString {
            append(if (model.isEmpty()) UNAVAILABLE else model)
            if (cores > 0) append(" ($cores cores)")
            if (mhz > 0) append(" @ ").append(String.format(Locale.US, "%.2f GHz", mhz / 1000.0))
        }
    }

    private fun parseMemory(map: Map<String, Any>): String {
        val memory = map["Memory"] as? JSONObject ?: return UNAVAILABLE
        val total = memory.optLong("total", 0)
        val used = memory.optLong("used", 0)
        if (total <= 0) return UNAVAILABLE
        val percent = used * 100 / total
        return "${formatBytes(used)} / ${formatBytes(total)} ($percent%)"
    }

    private fun parseDisk(map: Map<String, Any>): String {
        val disks = map["Disk"] as? JSONArray ?: return UNAVAILABLE
        val disk = findMainDisk(disks) ?: return UNAVAILABLE
        val bytes = disk.optJSONObject("bytes") ?: return UNAVAILABLE
        val total = bytes.optLong("total", 0)
        val free = bytes.optLong("free", -1)
        if (total <= 0) return UNAVAILABLE
        val used = if (bytes.has("used")) {
            bytes.optLong("used", 0)
        } else if (free >= 0) {
            total - free
        } else {
            0
        }
        val percent = used * 100 / total
        return "${formatBytes(used)} / ${formatBytes(total)} ($percent%)"
    }

    private fun findMainDisk(disks: JSONArray): JSONObject? {
        for (i in 0 until disks.length()) {
            val disk = disks.getJSONObject(i)
            if (disk.optString("mountpoint", "") == "/") return disk
        }
        return if (disks.length() > 0) disks.getJSONObject(0) else null
    }

    private fun parseUptime(map: Map<String, Any>): String {
        val uptime = map["Uptime"] as? JSONObject ?: return UNAVAILABLE
        val milliseconds = uptime.optLong("uptime", 0)
        if (milliseconds <= 0) return UNAVAILABLE
        val seconds = milliseconds / 1000
        val days = seconds / 86_400
        val hours = (seconds % 86_400) / 3_600
        val minutes = (seconds % 3_600) / 60
        return buildString {
            if (days > 0) append("${days}d ")
            if (hours > 0) append("${hours}h ")
            append("${minutes}m")
        }.trim()
    }

    private fun parsePackages(map: Map<String, Any>): String {
        val packages = map["Packages"] as? JSONObject ?: return UNAVAILABLE
        val all = packages.optInt("all", 0)
        return if (all > 0) all.toString() else UNAVAILABLE
    }

    private fun formatBytes(bytes: Long): String = when {
        bytes < 1024L -> "$bytes B"
        bytes < 1024L * 1024L -> String.format(Locale.US, "%.1f KiB", bytes / 1024.0)
        bytes < 1024L * 1024L * 1024L -> String.format(Locale.US, "%.1f MiB", bytes / (1024.0 * 1024.0))
        else -> String.format(Locale.US, "%.1f GiB", bytes / (1024.0 * 1024.0 * 1024.0))
    }

    companion object {
        private const val UNAVAILABLE = "unavailable"
    }
}
