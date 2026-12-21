# Plan: scanmem-rs

## Goal

Bring scanmem-rs onto the layered architecture of [ARCHITECTURE.md](ARCHITECTURE.md) (§0,
"Migration pending") without changing what a user sees: scanmem's commands and output, and
gameconqueror's keys and screens cell for cell, the same state after each key. Done when §0
lists no pending item and `scripts/gates.sh`, with the `crates` gate, passes.

## Decisions

Asked (the user, 2026-12-05, QA selector): the full migration, not boundaries only;
dependencies to their latest versions, majors included; dependabot groups all updates
into one pull request.

Chosen (details in [DECISIONS.md](DECISIONS.md) as each lands):

- `scanmem-app` holds what both frontends compute the same way: a scan expression built
  from a data type, a match type and the value typed. Each frontend keeps its own words
  (scanmem's command grammar, gameconqueror's panel and `config.toml`) and its own error
  messages, mapped from the use case's errors. Attaching, scanning and writing stay calls
  to libscanmem's `Session`, which both use directly.
- gameconqueror keeps its shape: keys become messages (`Msg`) that `update` applies. The
  loop's sources become ports: the key source with its wait, and the clock that schedules
  the cheat freezer's ticks.
- The theme (the resolved styles, `theme.toml`'s colors, `NO_COLOR`) moves to the design
  system's tokens; reading `NO_COLOR` and the terminal stays in the frontend.

## Interface

Unchanged: [README.md](../README.md), [gameconqueror.md](gameconqueror.md). One message may
change, recorded in the CHANGELOG when it does: gameconqueror's scan value with several
numbers where one is expected.

## Architecture

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| libscanmem | all | As today |
| scanmem-app | `scan/` | A `ScanExpr` from a data type, a match type and the value text |
| scanmem-tui-ui | `tokens/` | The theme: its styles, resolved from colors as text, without color for `NO_COLOR` |
| scanmem-tui-ui | `atoms/`, `molecules/` | A panel's frame, a centred area; a status bar, a prompt, a dialog |
| scanmem | all | As today; its scan command builds its expression with scanmem-app |
| gameconqueror | `ui/` | The loop over the key source and the clock |
| gameconqueror | `screens/scanner/` | State and messages (`update`), keys, `view_model/`, `view/` |
| gameconqueror | `widgets/` | The panels (processes, scan, matches, cheats, hex), the status bar, the overlays |
| gameconqueror | `app/` | Start-up: the terminal, the theme, the real ports |

**Crate rules**: [CRATES.md](../crates/README.md) as agreed; no change.

## Risks and unknowns

| Risk | Check | Decides |
| ---- | ----- | ------- |
| The split changes what gameconqueror draws or does | 7 states (empty, processes, attached with matches, an error, typed scan input, cheats, the hex view) × 56 key scripts × 6 sizes: frames and a state log per script, captured before at three feature levels and compared after | Nothing ships until identical, or the difference is the one intended |
| scanmem's scan grammar changes | Its parser tests, and the same errors for each bad input | As above |

## Milestones and steps

### 1. The layered architecture

- [x] 1.1 Dependencies updated, dependabot grouped (ee0bf3e).
- [x] 1.2 Workspace lints; public items documented; module folders with sibling tests;
      crate READMEs.
- [x] 1.3 `scanmem-app`: the scan expression; scanmem and gameconqueror build theirs with it.
- [x] 1.4 `scanmem-tui-ui`: the theme, atoms and molecules, each tested on its own;
      gameconqueror draws with it. Done when the frames are identical.
- [x] 1.5 gameconqueror: the loop with its ports in `ui/`, `screens/scanner` as state +
      view model + view, `widgets/`, the fakes. Done when the frames and logs are identical.
- [x] 1.6 The template's scripts and the `crates` gate in CI; AGENTS.md's commands; §0's
      Migration pending emptied.

## Progress

- 1.1 ee0bf3e: lockfile only; every direct dependency was on its latest major.
- 1.2: workspace lints (`unsafe_code` denied, allowed at the `ptrace` calls, the test
  target and one test's `raise`); every public item documented; crate READMEs.
- 1.3: `scanmem-app::scan::expr`; scanmem's messages unchanged (20 scan lines, old vs new
  binary), gameconqueror's goldens identical at 3 levels; one gameconqueror message fixed.
- 1.4: `scanmem-tui-ui` (the theme with its monochrome form; popup, input and progress
  atoms; panel, table, status bar, dialog and gauge molecules; 12 tests); every panel draws
  with it; goldens identical at 3 levels.
- 1.5: `screens/scanner` (state, `keys/`, `view_model/`, `view/`), nine widgets with props,
  `ui::run` over `Terminal` and `Clock` ports with fakes in `testing.rs`, start-up and the
  real ports in `app::tui`; the theme is passed down instead of a global. Goldens identical
  at 3 levels; pty check old vs new binary.
- 1.6: `scripts/` from the template, the `crates` job in lint.yml, release binaries
  stripped; §0's Migration pending emptied; AGENTS.md's commands.
