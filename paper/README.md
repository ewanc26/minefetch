# Minefetch for Paper

The Paper/Kotlin implementation of Minefetch. It adds `/minefetch` (alias
`/sysinfo`) and shows host and server information in chat.

This is one half of the [Minefetch monorepo](../README.md). It reads the same
host snapshot as the [Pumpkin plugin](../pumpkin/README.md), produced by
[`core/`](../core/README.md), and renders the exact same in-game summary defined
by [`core/display.md`](../core/display.md).

- Permission: `minefetch.use` (granted to everyone by default).
- Built against Paper API 26.3 and declares `api-version` 1.21.

## Host information

The plugin does not query the host itself. Run `core/update-sysinfo.sh` or
`core/update-sysinfo.ps1` to write `host.json` into a shared directory, then
mount or copy that file to `/sysinfo/host.json` inside the server. See
[`core/schema.md`](../core/schema.md) for the contract.

`/minefetch` writes a `.refresh` trigger beside the file. Run
`core/sysinfo-watcher.sh` or `core/sysinfo-watcher.ps1` to handle those
on-demand refreshes, or schedule the one-shot collector instead.

## Building

Requires a JDK. From this directory:

```sh
./gradlew build
```

`scripts/install.sh [plugins-dir]` builds the plugin and copies it into a
server's plugins folder.
