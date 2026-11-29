# Contributing to Minefetch

A multi-platform plugin suite that shows host system information in-game.
Thanks for wanting to help!

## Repository layout

- `core/` — the shared host snapshot pipeline. Changes here affect both plugins.
- `paper/` — the Paper/Kotlin plugin.
- `pumpkin/` — the Pumpkin/WASM plugin.

## Getting started

Paper:

```bash
cd paper
./gradlew build
```

Pumpkin:

```bash
cd pumpkin
cargo test
cargo build --release --target wasm32-wasip2
```

`paper/scripts/install.sh [plugins-dir]` builds the Paper plugin and copies it
into a server's plugins folder. See `pumpkin/README.md` for deploying the WASM
plugin.

## Notes for this project

- **The plugins don't query the host themselves.** `core/update-sysinfo.sh` (or
  `.ps1`) captures fastfetch output into a shared directory that gets mounted
  into the server. Keep that separation; adding direct host access would break
  the container boundary this project is designed around.
- The shared JSON shape is defined in `core/schema.md`. A change to that shape
  must update the config, all shell/PowerShell collectors, and both plugin
  readers in the same commit.
- The in-game output is defined by `core/display.md` and `core/display-fixture.json`.
  Both renderers must produce the exact fixture output; do not add a line to one
  platform without adding the same line to the other.
- `core/sysinfo-watcher.sh` and `core/sysinfo-watcher.ps1` must stay in step with
  the one-shot collectors; both write `host.json` atomically.
- Paper: Paper API 26.3, api-version 1.21; permission `minefetch.use` is granted
  to everyone by default — keep the command harmless without it.
- Pumpkin: permission `pumpkin_fastfetch:command.fastfetch` is allowed by
  default; the server whitelist remains the access control.
- Test with a real `host.json` fixture from `core/`; both plugins' host display
  depends entirely on that one file. The pure renderer tests use
  `core/display-fixture.json` to prove the two implementations stay 1:1.

## Before opening a PR

- `cd paper && ./gradlew build` passes, and you tested `/minefetch` on a Paper
  server with a mounted `host.json`.
- `cd pumpkin && cargo test && cargo build --release --target wasm32-wasip2`
  passes, and you tested `/fastfetch` on a Pumpkin server.
- If you changed `core/`, regenerate a real snapshot and verify both plugins
  against it.
- Conventional commits; focused PRs; describe the test.

## Licence

See [LICENSE](LICENSE). Contributions accepted under the same terms.
