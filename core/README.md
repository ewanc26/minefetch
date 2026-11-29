# Minefetch core

The shared host-snapshot pipeline used by both Minefetch implementations:

- [`paper/`](../paper/README.md) — Paper/Kotlin plugin
- [`pumpkin/`](../pumpkin/README.md) — Pumpkin/WASM plugin

Neither plugin queries the host directly. Every platform runs the same fastfetch
configuration and writes one canonical `host.json` into a shared directory.
The plugins only read that file. See [schema.md](schema.md) for the exact shape.

## Files

- `fastfetch-config.jsonc` — the single fastfetch module/config definition.
- `update-sysinfo.sh` / `update-sysinfo.ps1` — one-shot collector.
- `sysinfo-watcher.sh` / `sysinfo-watcher.ps1` — watcher that refreshes
  `host.json` when a plugin creates a `.refresh` trigger.
- `minefetch-launchd.plist` — example macOS scheduler for the collector.

## Usage

```sh
core/update-sysinfo.sh [sysinfo-dir]
```

Defaults:

- macOS: `/Volumes/Storage/Server/MC/sysinfo`
- Linux: `${MC_SYSINFO_DIR:-/var/opt/minecraft/sysinfo}`
- Windows: `core\update-sysinfo.ps1`

The output path is always `<sysinfo-dir>/host.json`. Mount or copy that file to
wherever the target server can read it:

- Paper: `/sysinfo/host.json` inside the server container.
- Pumpkin: `<runtime>/plugins/data/pumpkin_fastfetch/host.json`.

Run `sysinfo-watcher.*` to support on-demand refreshes from `/minefetch`, or
schedule `update-sysinfo.*` for periodic refreshes. Both writers use a temporary
file followed by an atomic rename, so readers never see a partial document.

## Contract changes

The fastfetch config, the JSON shape, and all platform collector scripts must
change together. If a field is renamed, update [schema.md](schema.md), both
plugin readers, and all shell/PowerShell collectors in the same commit.
