# gameconqueror

The `gameconqueror` binary: a terminal UI over [libscanmem](../libscanmem/README.md), after
the GTK GameConqueror: pick a process, scan, narrow the matches, keep the ones you want in a
cheat list (feature `cheat-list`) and edit memory in a hex view (feature `hex-view`). How
to use it is in [docs/gameconqueror.md](../docs/gameconqueror.md).

May depend on: `libscanmem`, `scanmem-app`, `scanmem-tui-ui`; restricted libraries:
`clap`, `ratatui`, `toml`, `tracing-subscriber` ([docs/CRATES.md](../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli` | The `clap` arguments |
| `config` | `config.toml` (feature `config`) |
| `theme` | `theme.toml`'s colors, as text (feature `config`) |
| `settings` | What the app needs, resolved once in `main` |
| `logger` | The log file |
| `app` | The state, the messages that change it (`update`), and the start-up |
| `ui` | The terminal: the loop, the keys and the panels (feature `tui`) |
