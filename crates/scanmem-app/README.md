# scanmem-app

What scanmem's frontends compute the same way, over
[scanmem-core](../scanmem-core/README.md), so neither copies the other. Each frontend
keeps its own words (scanmem's command grammar, gameconqueror's panels and `config.toml`)
and its own messages for the errors returned here.

May depend on: `scanmem-core`; no restricted library
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `scan` | `expr`: a `ScanExpr` from a data type, a match type and the value typed |
