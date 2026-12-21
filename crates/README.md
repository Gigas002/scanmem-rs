# The crates

Every crate of scanmem-rs, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first. The
template's `scripts/check_crates.py` (the `crates` gate) checks every manifest against the
table and the diagram below. The layers and why they exist are in
[ARCHITECTURE.md](../docs/ARCHITECTURE.md) §1 and §14; how they map onto this repository,
its §0.

The crates sit in `crates/`, each in the folder of its name.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph l0 [Frontends: binaries]
        scanmem[scanmem]
        gameconqueror[gameconqueror]
    end
    subgraph l1 [Design system: no domain logic]
        gameconqueror_tui_ui[gameconqueror-tui-ui]
    end
    subgraph l2 [Use cases]
        scanmem_app[scanmem-app]
    end
    subgraph l3 [Domain and its IO]
        scanmem_core[scanmem-core]
    end

    scanmem_app --> scanmem_core
    scanmem --> scanmem_core
    scanmem --> scanmem_app
    gameconqueror --> scanmem_core
    gameconqueror --> scanmem_app
    gameconqueror --> gameconqueror_tui_ui
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `scanmem-core` |  |  |  |
| `scanmem-app` | `scanmem-core` |  |  |
| `gameconqueror-tui-ui` |  |  | `ratatui` |
| `scanmem` | `scanmem-core`, `scanmem-app` |  | `clap`, `tracing-subscriber` |
| `gameconqueror` | `scanmem-core`, `scanmem-app`, `gameconqueror-tui-ui` |  | `clap`, `ratatui`, `toml`, `tracing-subscriber` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: the workspace
  crates and restricted libraries its tests may add (`[dev-dependencies]`: a live test
  driving a compositor or a bus). Anything else is an error.
- **Restricted dependencies** are the libraries that decide a terminal, a toolkit, a
  display protocol, a command line, a file format or a backend. Each may appear only in the
  crates that list it; every other library is free to use by the rules of ARCHITECTURE.md
  §10. The restricted libraries:
  <!-- restricted:begin -->
  `clap`, `crossterm`, `dirs`, `ratatui`, `serde_json`, `toml`, `tracing-subscriber`
  <!-- restricted:end -->
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Crate | Layer | Owns | Never |
| ----- | ----- | ---- | ----- |
| `scanmem-core` | Domain and its IO | Attaching to a process, its memory maps, scanning and matching values, reading and writing memory, sessions | the terminal, argument parsing |
| `scanmem-app` | Use cases | What scanmem and gameconqueror compute the same way from what the user typed (today the scan expression), so neither copies the other; each keeps its own words | drawing, argument parsing |
| `gameconqueror-tui-ui` | Design system | The terminal's look: `tokens/` (the theme), `atoms/`, `molecules/`, from plain values | domain types; it never depends on a workspace crate |
| `scanmem` | Frontend | The interactive CLI: cli, settings, logger, commands | scanning logic |
| `gameconqueror` | Frontend | The terminal UI: cli, config, settings, logger, `screens/scanner` (state, keys, view model, view), `widgets/`, `ui/` (the loop over its terminal and clock ports), `app/` (start-up and the real ports) | scanning logic |

**Headless first**: everything scanmem-rs does runs without a UI, so every frontend and the
tests share it and behave the same; a frontend only reads input and draws.
