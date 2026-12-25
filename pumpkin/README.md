# Minefetch (Pumpkin)

Pumpkin/WASM port of Minefetch. It reads the shared host snapshot written by
`core/update-sysinfo.sh` and adds live Pumpkin server stats.

Built against `pumpkin-plugin-api` 0.3.0, which targets Pumpkin for Minecraft 26.4.

## Command

- `/fastfetch`
- `/ff`

Permission: `pumpkin_fastfetch:command.fastfetch` (default: allow).

The command replies to the sender with the shared styled Minefetch summary:
`Host` and `Server` sections in the exact order, labels, colours, and footer
defined by [`core/display.md`](../core/display.md). It has no Pumpkin-only lines
such as `MSPT`; unsupported Paper fields render as `unavailable`.

## Build

```sh
cd pumpkin
cargo build --release --target wasm32-wasip2
```

Output:

```text
pumpkin/target/wasm32-wasip2/release/pumpkin_fastfetch.wasm
```

## Install

1. Copy the built `.wasm` to the Pumpkin server `plugins/` directory.
2. Ensure `core/update-sysinfo.sh` (or `sysinfo-watcher.sh`) writes
   `plugins/data/pumpkin_fastfetch/host.json`.
3. Start/restart Pumpkin.

For a dev launcher that also refreshes the snapshot, see `pumpkin/scripts/run.sh`.
