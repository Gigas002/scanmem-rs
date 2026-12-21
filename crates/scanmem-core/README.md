# scanmem-core

scanmem-rs's library, without a terminal or a command line: attaching to a process with
`ptrace(2)`, reading its memory maps, scanning its memory for values and narrowing the
matches scan after scan, and reading and writing its memory. Both frontends (`scanmem`,
`gameconqueror`) drive it through a `Session`.

May depend on: no workspace crate; no restricted library
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `session` | `Session`: one attached process, its matches and options; `ScanExpr`, `MatchView` |
| `scanroutines` | `ScanDataType`, `MatchType` and the comparison of each width |
| `value` | `Value`, `UserValue` and the parsing of numbers, byte patterns and strings |
| `swath` | The match store: runs of recorded addresses with their last bytes |
| `maps` | `/proc/<pid>/maps` as `Region`s |
| `process` | Attaching, stopping and resuming a process; the only unsafe code (`ptrace`) |
| `interrupt` | `StopFlag` and `ScanProgress`: stopping a scan and following it from elsewhere |
| `sets` | Index sets such as `1,3..5` or `!0` |
| `error` | `ScanmemError`: what a session call can fail with |

`src/bin/fake_target.rs` is a test target with a known value at a known address.
