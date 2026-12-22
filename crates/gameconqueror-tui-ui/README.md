# gameconqueror-tui-ui

gameconqueror's terminal design system: how things look, from plain values (strings,
numbers, styles), never from scanmem-core's types. gameconqueror's widgets build on it.

May depend on: no workspace crate; restricted libraries: `ratatui`
([crates/README.md](../README.md)).

| Module | What |
| ------ | ---- |
| `tokens::theme` | `Theme`: every style the UI uses, its defaults, and its monochrome form for `NO_COLOR` |
| `atoms::popup` | Centring a popup in an area |
| `atoms::input` | A field being typed, with its cursor |
| `atoms::progress` | A progress ratio that never leaves `0..=1` |
| `molecules::panel` | A panel's border, highlighted when focused |
| `molecules::table` | A table with a bold header and the selection style |
| `molecules::status_bar` | The one-line status bar |
| `molecules::dialog` | A popup over the screen: the error dialog, a prompt |
| `molecules::gauge` | A progress gauge in a panel |
