# Minefetch for Pumpkin

The Pumpkin implementation of Minefetch. It is a WASM plugin that adds
`/fastfetch` (alias `/ff`), broadcasting a Fastfetch-style host summary to
everyone in chat.

This is one half of the [Minefetch monorepo](../README.md). Both this plugin and
the [Paper plugin](../paper/README.md) read the same host snapshot produced by
[`core/`](../core/README.md), so host facts are collected and formatted from one
shared source.

## Output

```
Minefetch for Pumpkin
  OS           macOS 27.2.1 (26B131)
  Kernel       Darwin 27.2.0 arm64
  CPU          Apple M4 (10 cores)
  Memory       15.2 GiB / 24.0 GiB (63% used)
  Disk         12.8 GiB / 460.4 GiB (17% used)
  Uptime       8d 7h
  Server       0.2.2+26.3-26.63
  Players      0/6
```

Pumpkin's host API supplies CPU count, live memory, OS name/version, Pumpkin
version, player count, and plugin uptime. The shared `host.json` snapshot from
`core/` supplies the kernel/architecture, CPU model, disk usage, and host uptime.
A missing snapshot only hides those fields; the command still works.

## Build

The wasm32-wasip2 standard library must be installed for the rustup toolchain.
Use the rustup shims rather than a Homebrew `cargo` that may be first on `PATH`:

```sh
PATH="$HOME/.cargo/bin:$PATH" cargo test
PATH="$HOME/.cargo/bin:$PATH" cargo build --release --target wasm32-wasip2
```

The component is written to
`target/wasm32-wasip2/release/pumpkin_fastfetch.wasm`.

## Deploy

1. Copy the WASM file into the runtime plugin pool as `PumpkinFastfetch.wasm`.
2. Run `core/update-sysinfo.sh <runtime>/plugins/data/pumpkin_fastfetch` (or
   mount/copy a `host.json` from the shared sysinfo directory into that folder).
3. Add the override to `pumpkin.toml`:

   ```toml
   [plugins.overrides.pumpkin_fastfetch]
   allowed_permissions = ["sys.info.cpu", "sys.info.ram", "sys.info.os", "fs.read.data"]
   ```

4. Start `scripts/run.sh` from the runtime directory. It starts the shared
   `core/sysinfo-watcher.sh` alongside Pumpkin so `host.json` stays fresh.
5. Restart Pumpkin so it loads the new plugin.

The command permission `pumpkin_fastfetch:command.fastfetch` is registered with
`PermissionDefault::Allow`; the server whitelist remains the access control.
