# Shared in-game display contract

Both Minefetch implementations must render the **same chat summary**: identical sections, line order, labels, values, styling, and footer. Platform-specific facts may differ in value, but never in label, position, or treatment.

[`display-fixture.json`](display-fixture.json) is the machine-readable oracle. The Paper and Pumpkin test suites both render its `values` and assert an exact match with `expected_lines`.

## Line order

```text
═══ Minefetch ═══

Host
  OS:       <host os>
  Kernel:   <host kernel>
  CPU:      <host cpu>
  RAM:      <host memory>
  Disk:     <host disk>
  Uptime:   <host uptime>
  Packages: <host packages>

Server
  Version:  <server version>
  Java:     <java runtime or unavailable>
  Players:  <online>/<max>
  Memory:   <server memory or unavailable>
  TPS:      <tps>
  Plugins:  <plugin summary or unavailable>
  Cores:    <cpu cores>

═══════════════
Support:  Ko-fi: https://ko-fi.com/ewancroft
  GitHub Sponsors: https://github.com/sponsors/ewanc26
```

Every line is always present. A platform that cannot provide a value renders `unavailable` rather than omitting the line or inserting a platform-only extra line.

## Labels

A key/value label is `Label:` padded to exactly 10 characters, preceded by two spaces. The value follows immediately. For example, `OS:` becomes `"  OS:       <value>"`. This padding is part of the contract and is asserted by the fixture.

## Value sources

Host values come from the shared [`host.json`](schema.md) snapshot:

| Line | Derived from |
| --- | --- |
| `OS` | `OS.prettyName`, or `name` + `version` (`buildID`) when `prettyName` is absent |
| `Kernel` | `Kernel.name` + `release` + `architecture` |
| `CPU` | `CPU.cpu` + `cores.physical` + `frequency.max` as GHz |
| `RAM` | `Memory.used / Memory.total (percent%)` |
| `Disk` | preferred disk `bytes.used / bytes.total (percent%)` |
| `Uptime` | `Uptime.uptime`, formatted `Xd Xh Xm`, `Xh Xm`, or `Xm` |
| `Packages` | `Packages.all` |

Byte values use one decimal place for KiB, MiB, and GiB; raw bytes are printed as an integer. Percentages are rounded to whole numbers.

Server values are platform-provided but use the same labels and order:

| Line | Paper | Pumpkin |
| --- | --- | --- |
| `Version` | Paper version | Pumpkin version |
| `Java` | `java.version (java.vendor)` | `unavailable` |
| `Players` | online/max | online/max |
| `Memory` | JVM heap used/max | `unavailable` |
| `TPS` | first Paper TPS sample | Pumpkin TPS |
| `Plugins` | `N loaded` | `unavailable` |
| `Cores` | JVM available processors | Pumpkin CPU count |

Do not add implementation-specific lines such as `MSPT` to one renderer only.

## Styling

| Element | Colour |
| --- | --- |
| `═══` and divider | `#555555` |
| `Minefetch` title | `#FFAA00`, bold |
| Section headings (`Host`, `Server`) | `#00AAFF` |
| Labels | `#AAAAAA` |
| Values | white |
| TPS value | green `#55FF55` at 19+, yellow `#FFFF55` at 15–18.9, red `#FF5555` below 15 |
| Support URLs | `#555555` |

Keep the same whitespace in both renderers. Do not bold one implementation's title without bolding the other's.

## Changing the contract

Update this document, `display-fixture.json`, both renderers, and both test suites in the same commit. CI runs `paper` tests and `pumpkin` tests; a mismatch must fail the build.
