package uk.ewancroft.minefetch.command

import net.kyori.adventure.text.Component
import net.kyori.adventure.text.format.NamedTextColor
import net.kyori.adventure.text.format.TextColor
import net.kyori.adventure.text.format.TextDecoration
import uk.ewancroft.minefetch.MinefetchPlugin
import uk.ewancroft.minefetch.util.HostInfo

const val MINEFETCH_UNAVAILABLE = "unavailable"

private val ACCENT = TextColor.color(0x00AAFF)
private val LABEL = TextColor.color(0xAAAAAA)
private val VALUE = NamedTextColor.WHITE
private val HEADER = TextColor.color(0xFFAA00)
private val DIM = TextColor.color(0x555555)
private val TPS_GREEN = TextColor.color(0x55FF55)
private val TPS_YELLOW = TextColor.color(0xFFFF55)
private val TPS_RED = TextColor.color(0xFF5555)

private const val TITLE = "Minefetch"
private const val DIVIDER = "═══════════════"
private const val LABEL_WIDTH = 10

data class DisplayValues(
    val os: String,
    val kernel: String,
    val cpu: String,
    val memory: String,
    val disk: String,
    val uptime: String,
    val packages: String,
    val version: String,
    val java: String,
    val players: String,
    val serverMemory: String,
    val tps: Double,
    val plugins: String,
    val cores: String,
)

enum class DisplayLineKind {
    HEADER,
    BLANK,
    SECTION,
    PAIR,
    DIVIDER,
    SUPPORT,
}

data class DisplayLine(
    val kind: DisplayLineKind,
    val label: String = "",
    val value: String = "",
    val valueColor: TextColor? = null,
) {
    fun plain(): String = when (kind) {
        DisplayLineKind.HEADER -> "═══ $label ═══"
        DisplayLineKind.BLANK -> ""
        DisplayLineKind.SECTION -> label
        DisplayLineKind.PAIR -> label + value
        DisplayLineKind.DIVIDER -> DIVIDER
        DisplayLineKind.SUPPORT -> label + value
    }

    fun component(): Component = when (kind) {
        DisplayLineKind.HEADER -> Component.empty()
            .append(Component.text("═══ ", DIM))
            .append(Component.text(label, HEADER).decorate(TextDecoration.BOLD))
            .append(Component.text(" ═══", DIM))

        DisplayLineKind.BLANK -> Component.empty()

        DisplayLineKind.SECTION -> Component.text(label, ACCENT)

        DisplayLineKind.PAIR -> Component.empty()
            .append(Component.text(label, LABEL))
            .append(Component.text(value, valueColor ?: VALUE))

        DisplayLineKind.DIVIDER -> Component.text(DIVIDER, DIM)

        DisplayLineKind.SUPPORT -> Component.empty()
            .append(Component.text(label, LABEL))
            .append(Component.text(value, DIM))
    }
}

object MinefetchSummary {

    fun from(host: HostInfo?, server: MinefetchPlugin.ServerInfo): DisplayValues = DisplayValues(
        os = host?.os ?: MINEFETCH_UNAVAILABLE,
        kernel = host?.kernel ?: MINEFETCH_UNAVAILABLE,
        cpu = host?.cpu ?: MINEFETCH_UNAVAILABLE,
        memory = host?.memory ?: MINEFETCH_UNAVAILABLE,
        disk = host?.disk ?: MINEFETCH_UNAVAILABLE,
        uptime = host?.uptime ?: MINEFETCH_UNAVAILABLE,
        packages = host?.packages ?: MINEFETCH_UNAVAILABLE,
        version = serverVersion(server),
        java = "${server.javaVersion} (${server.javaVendor})",
        players = "${server.onlinePlayers}/${server.maxPlayers}",
        serverMemory = serverMemory(server),
        tps = server.tps.firstOrNull()?.coerceIn(0.0, 20.0) ?: 20.0,
        plugins = "${server.plugins} loaded",
        cores = server.availableProcessors.toString(),
    )

    fun lines(values: DisplayValues): List<DisplayLine> = listOf(
        DisplayLine(DisplayLineKind.HEADER, label = TITLE),
        DisplayLine(DisplayLineKind.BLANK),
        DisplayLine(DisplayLineKind.SECTION, label = "Host"),
        pair("OS", values.os),
        pair("Kernel", values.kernel),
        pair("CPU", values.cpu),
        pair("RAM", values.memory),
        pair("Disk", values.disk),
        pair("Uptime", values.uptime),
        pair("Packages", values.packages),
        DisplayLine(DisplayLineKind.BLANK),
        DisplayLine(DisplayLineKind.SECTION, label = "Server"),
        pair("Version", values.version),
        pair("Java", values.java),
        pair("Players", values.players),
        pair("Memory", values.serverMemory),
        pair("TPS", "%.1f".format(values.tps), tpsColor(values.tps)),
        pair("Plugins", values.plugins),
        pair("Cores", values.cores),
        DisplayLine(DisplayLineKind.BLANK),
        DisplayLine(DisplayLineKind.DIVIDER),
        DisplayLine(
            DisplayLineKind.SUPPORT,
            label = "Support:  ",
            value = "Ko-fi: https://ko-fi.com/ewancroft",
        ),
        DisplayLine(
            DisplayLineKind.SUPPORT,
            label = "  ",
            value = "GitHub Sponsors: https://github.com/sponsors/ewanc26",
        ),
    )

    fun plainLines(values: DisplayValues): List<String> = lines(values).map { it.plain() }

    fun components(values: DisplayValues): List<Component> = lines(values).map { it.component() }

    private fun pair(name: String, value: String, valueColor: TextColor? = null): DisplayLine =
        DisplayLine(
            kind = DisplayLineKind.PAIR,
            label = "  " + ("$name:".padEnd(LABEL_WIDTH)),
            value = value,
            valueColor = valueColor,
        )

    private fun serverVersion(server: MinefetchPlugin.ServerInfo): String {
        val version = server.serverVersion
        return if (version.contains("null")) {
            "Paper ${server.bukkitVersion}"
        } else {
            version.replace("git-Paper-", "Paper ")
        }
    }

    private fun serverMemory(server: MinefetchPlugin.ServerInfo): String {
        if (server.maxMemory <= 0) return MINEFETCH_UNAVAILABLE
        val used = formatBytes(server.usedMemory)
        val max = formatBytes(server.maxMemory)
        val percent = server.usedMemory * 100 / server.maxMemory
        return "$used / $max ($percent%)"
    }

    private fun tpsColor(tps: Double): TextColor = when {
        tps < 15.0 -> TPS_RED
        tps < 19.0 -> TPS_YELLOW
        else -> TPS_GREEN
    }

    private fun formatBytes(bytes: Long): String = when {
        bytes < 1024L -> "$bytes B"
        bytes < 1024L * 1024L -> "%.1f KiB".format(bytes / 1024.0)
        bytes < 1024L * 1024L * 1024L -> "%.1f MiB".format(bytes / (1024.0 * 1024.0))
        else -> "%.1f GiB".format(bytes / (1024.0 * 1024.0 * 1024.0))
    }
}
