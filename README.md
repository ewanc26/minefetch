# Minefetch

Host system information for Minecraft servers, from one shared snapshot core.

Minefetch has two server implementations:

- [`paper/`](paper/README.md) — Paper/Kotlin plugin with `/minefetch` (alias `/sysinfo`).
- [`pumpkin/`](pumpkin/README.md) — Pumpkin/WASM plugin with `/fastfetch` (alias `/ff`).

Both read the same `host.json` produced by [`core/`](core/README.md), so host
facts are collected, validated, and formatted from one shared source.

## Layout

| Path | Purpose |
| --- | --- |
| `core/` | Shared fastfetch config, collector scripts, watcher, and [schema](core/schema.md) |
| `paper/` | Paper plugin, Gradle project, and install scripts |
| `pumpkin/` | Pumpkin WASM plugin and runtime launcher |

## Shared host snapshot

Neither plugin queries the host directly. Run `core/update-sysinfo.sh` (macOS or
Linux) or `core/update-sysinfo.ps1` (Windows) to write a canonical fastfetch
JSON document to `<sysinfo-dir>/host.json`. Mount or copy that file where the
server can read it:

- Paper: `/sysinfo/host.json` inside the server container.
- Pumpkin: `<runtime>/plugins/data/pumpkin_fastfetch/host.json`.

`core/sysinfo-watcher.sh` and `core/sysinfo-watcher.ps1` regenerate the file
when a plugin creates a `.refresh` trigger. The exact contract is documented in
[`core/schema.md`](core/schema.md).

## Building

Paper requires a JDK:

```sh
cd paper
./gradlew build
```

Pumpkin requires the `wasm32-wasip2` Rust target:

```sh
cd pumpkin
PATH="$HOME/.cargo/bin:$PATH" cargo test
PATH="$HOME/.cargo/bin:$PATH" cargo build --release --target wasm32-wasip2
```

CI builds both implementations. See each implementation's README for deployment
details.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

See [LICENSE](LICENSE) for the licence terms.

Copyright (C) 2026 Ewan Croft (ewanc26).
