mod format;
mod snapshot;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Server,
    command::{Command, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    permission::{Permission, PermissionDefault},
    permissions, register_plugin,
};
use std::{sync::OnceLock, time::Instant};

static STARTED: OnceLock<Instant> = OnceLock::new();

pub struct FastfetchPlugin;

impl Plugin for FastfetchPlugin {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "pumpkin_fastfetch".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["ewan".into()],
            description: "Fastfetch-style host summary for the Pumpkin server".into(),
            dependencies: vec![],
            permissions: vec![
                permissions::SYS_INFO_CPU.into(),
                permissions::SYS_INFO_RAM.into(),
                permissions::SYS_INFO_OS.into(),
                permissions::FS_READ_DATA.into(),
            ],
        }
    }

    fn on_load(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        STARTED.set(Instant::now()).ok();

        let _ = context.register_permission(&Permission {
            node: "pumpkin_fastfetch:command.fastfetch".into(),
            description: "Allows use of /fastfetch".into(),
            default: PermissionDefault::Allow,
            children: vec![],
        });

        let data_folder = context.get_data_folder();
        snapshot::init(&data_folder);

        let names = vec!["fastfetch".to_string(), "ff".to_string()];
        context.register_command(
            Command::new(&names, "Show a fastfetch-style server summary")
                .execute(FastfetchHandler { data_folder }),
            "pumpkin_fastfetch:command.fastfetch",
        );

        tracing::info!("pumpkin_fastfetch loaded");
        Ok(())
    }
}

struct FastfetchHandler {
    data_folder: String,
}

impl CommandHandler for FastfetchHandler {
    fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let started = STARTED.get().copied();
        let lines = format::summary(&server, &self.data_folder, started);

        if sender.is_console() {
            for line in lines {
                sender.send_message(line);
            }
        } else {
            // TextComponent is a WASM resource handle without Clone; rebuild per recipient.
            for player in server.get_all_players() {
                for line in format::summary(&server, &self.data_folder, started) {
                    player.send_system_message(line, false);
                }
            }
        }

        Ok(1)
    }
}

register_plugin!(FastfetchPlugin);
