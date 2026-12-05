# The crates

Every crate of scanmem-rs, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first. The
template's `scripts/check_crates.py` (the `crates` gate) checks every manifest against the
table and the diagram below. The layers and why they exist are in
[ARCHITECTURE.md](ARCHITECTURE.md) §1 and §14; what the code doesn't follow yet is in its
§0, "Migration pending".

The crates sit at the repository root, each in the folder of its name (planned ones
included), not in `crates/`.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph l0 [Frontends: binaries]
        scanmem[scanmem]
        gameconqueror[gameconqueror]
    end
    subgraph l1 [Design system: no domain logic]
        scanmem_tui_ui[scanmem-tui-ui]
    end
    subgraph l2 [Use cases]
        scanmem_app[scanmem-app]
    end
    subgraph l3 [Domain and its IO]
        libscanmem[libscanmem]
    end

    scanmem_app --> libscanmem
    scanmem --> libscanmem
    scanmem --> scanmem_app
    gameconqueror --> libscanmem
    gameconqueror --> scanmem_app
    gameconqueror --> scanmem_tui_ui
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `libscanmem` |  |  |  |
| `scanmem-app` | `libscanmem` |  |  |
| `scanmem-tui-ui` |  |  | `ratatui` |
| `scanmem` | `libscanmem`, `scanmem-app` |  | `clap`, `tracing-subscriber` |
| `gameconqueror` | `libscanmem`, `scanmem-app`, `scanmem-tui-ui` |  | `clap`, `ratatui`, `toml`, `tracing-subscriber` |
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
| `libscanmem` | Domain and its IO | Attaching to a process, its memory maps, scanning and matching values, reading and writing memory, sessions | the terminal, argument parsing |
| `scanmem-app` | Use cases | What scanmem and gameconqueror compute the same way from what the user typed (today the scan expression), so neither copies the other; each keeps its own words | drawing, argument parsing |
| `scanmem-tui-ui` | Design system | The terminal's look: `tokens/` (the theme), `atoms/`, `molecules/`, from plain values | domain types; it never depends on a workspace crate |
| `scanmem` | Frontend | The interactive CLI: cli, settings, logger, commands | scanning logic |
| `gameconqueror` | Frontend | The terminal UI: cli, config, settings, logger, `screens/scanner` (state, keys, view model, view), `widgets/`, `ui/` (the loop over its terminal and clock ports), `app/` (start-up and the real ports) | scanning logic |

**Headless first**: everything scanmem-rs does runs without a UI, so every frontend and the
tests share it and behave the same; a frontend only reads input and draws.
