package uk.ewancroft.minefetch.command

import net.kyori.adventure.text.JoinConfiguration
import net.kyori.adventure.text.Component
import org.bukkit.command.Command
import org.bukkit.command.CommandExecutor
import org.bukkit.command.CommandSender
import uk.ewancroft.minefetch.MinefetchPlugin

class MinefetchCommand(private val plugin: MinefetchPlugin) : CommandExecutor {

    override fun onCommand(sender: CommandSender, command: Command, label: String, args: Array<out String>): Boolean {
        val hostInfo = plugin.getFreshHostInfo()
        val serverInfo = plugin.buildServerInfo()
        val values = MinefetchSummary.from(hostInfo, serverInfo)

        sender.sendMessage(Component.join(JoinConfiguration.newlines(), MinefetchSummary.components(values)))
        return true
    }
}
