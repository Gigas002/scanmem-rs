# scanmem

The `scanmem` binary: an interactive command line (or a script on stdin) over
[scanmem-core](../scanmem-core/README.md), modelled on C scanmem's commands. How to use it is in
the [README](../../README.md).

May depend on: `scanmem-core`, `scanmem-app`; restricted libraries: `clap`,
`tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli` | The `clap` arguments |
| `settings` | What an invocation needs, resolved once in `main` |
| `logger` | Logging to stderr |
| `commands` | The command grammar (`parser`) and what the commands print (`formatter`) |
| `app` | The session and the command loop: interactive (`repl`) or a script (`script`) |
