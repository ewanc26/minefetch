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
| `OS` | `name` (or `id`), `version`, `buildID` |
| `Kernel` | `name`, `release`, `architecture` |
| `Uptime` | `uptime` in seconds |
| `CPU` | `cpu`, `cores.physical` |
| `Memory` | `total`, `used` in bytes |
| `Disk` | array; `mountpoint`, `bytes.total`, `bytes.free` or `bytes.used` |

`Packages.all` is optional and is only shown by the Paper plugin.

## Derived values

Readers do not require fastfetch to expose every derived value directly:

- Disk used = `bytes.used` when present, otherwise `bytes.total - bytes.free`.
- The preferred disk is the entry with `mountpoint == "/"`; otherwise use the
  first entry.
- Percentages are `used / total`, rounded to the nearest whole percent.
- Byte values are formatted as B, KiB, MiB, or GiB with binary (1024) units.
- Uptime is formatted as `Xd Xh Xm`, `Xh Xm`, or `Xm`.

## Refresh trigger

A plugin may create an empty `.refresh` file in the same directory. The watcher
removes it and rewrites `host.json` using the same fastfetch configuration.

## Example

```json
[
  { "type": "OS", "result": { "name": "macOS", "version": "27.2.1", "buildID": "26B131" } },
  { "type": "Kernel", "result": { "name": "Darwin", "release": "27.2.0", "architecture": "arm64" } },
  { "type": "Uptime", "result": { "uptime": 718592 } },
  { "type": "CPU", "result": { "cpu": "Apple M4", "cores": { "physical": 10 } } },
  { "type": "Memory", "result": { "total": 25769803776, "used": 12884901888 } },
  { "type": "Disk", "result": [
    { "mountpoint": "/", "bytes": { "total": 2000189177856, "free": 978724810752 } }
  ] }
]
```
