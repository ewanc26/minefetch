# Host snapshot schema

`host.json` is the output of:

```sh
fastfetch --config core/fastfetch-config.jsonc --format json
```

It is a JSON array of module objects. Each object has a `type` string and a
`result` object or array. Readers must tolerate missing modules and fields.

## Required modules

| `type` | Fields used by the plugins |
| --- | --- |
| `OS` | `prettyName` (preferred), or `name`/`id`, `version`, `buildID` |
| `Kernel` | `name`, `release`, `architecture` |
| `Uptime` | `uptime` in milliseconds |
| `CPU` | `cpu`, `cores.physical`, `frequency.max` |
| `Memory` | `total`, `used` in bytes |
| `Disk` | array; `mountpoint`, `bytes.total`, `bytes.free` or `bytes.used` |
| `Packages` | `all` |

`Packages.all` is optional. Both plugins render the same [`display.md`](display.md) contract from these modules.

## Derived values

Readers do not require fastfetch to expose every derived value directly:

- Disk used = `bytes.used` when present, otherwise `bytes.total - bytes.free`.
- The preferred disk is the entry with `mountpoint == "/"`; otherwise use the
  first entry.
- Percentages are `used / total`, rounded to the nearest whole percent.
- Byte values use one decimal place for KiB, MiB, and GiB with binary (1024) units; raw bytes are an integer.
- Uptime is formatted as `Xd Xh Xm`, `Xh Xm`, or `Xm`.
- CPU frequency is `frequency.max / 1000`, formatted to two decimals as GHz.

## Refresh trigger

A plugin may create an empty `.refresh` file in the same directory. The watcher
removes it and rewrites `host.json` using the same fastfetch configuration.

## Example

```json
[
  { "type": "OS", "result": { "prettyName": "macOS Golden Gate 27.2.1 (26B131)", "name": "macOS", "version": "27.2.1", "buildID": "26B131" } },
  { "type": "Kernel", "result": { "name": "Darwin", "release": "27.2.0", "architecture": "arm64" } },
  { "type": "Uptime", "result": { "uptime": 718592000 } },
  { "type": "CPU", "result": { "cpu": "Apple M4", "cores": { "physical": 10 }, "frequency": { "max": 4464 } } },
  { "type": "Memory", "result": { "total": 25769803776, "used": 12884901888 } },
  { "type": "Disk", "result": [
    { "mountpoint": "/", "bytes": { "total": 2000189177856, "free": 978724810752 } }
  ] }
]
```
