# gameconqueror

The `gameconqueror` binary: a terminal UI over [scanmem-core](../scanmem-core/README.md),
after the GTK GameConqueror: pick a process, scan, narrow the matches, keep the ones you
want in a cheat list (feature `cheat-list`) and edit memory in a hex view (feature
`hex-view`). How to use it is in [docs/gameconqueror.md](../../docs/gameconqueror.md).

May depend on: `scanmem-core`, `scanmem-app`, `gameconqueror-tui-ui`; restricted libraries:
`clap`, `ratatui`, `toml`, `tracing-subscriber` ([crates/README.md](../README.md)).

| Module | What |
| ------ | ---- |
| `cli` | The `clap` arguments |
| `config` | `config.toml` (feature `config`) |
| `theme` | `theme.toml`'s colors, as text (feature `config`) |
| `settings` | What the app needs, resolved once in `main` |
| `logger` | The log file |
| `screens::scanner` | The screen: its state, the messages that change it (`update`), its keys, view model and view |
| `widgets` | The panels, the status bar and the overlays: props from the screen, drawn with `gameconqueror-tui-ui` (feature `tui`) |
| `ui` | The loop, over two ports: the terminal and the clock (feature `tui`) |
| `app` | Start-up: the screen from the settings, then the real ports (`app::tui`: crossterm, the system clock, the theme) |
