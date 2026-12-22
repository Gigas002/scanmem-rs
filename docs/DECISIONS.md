# Decisions

Why scanmem-rs is the way it is. One entry per decision: dependencies above all
(ARCHITECTURE.md §10.2), but also layouts, formats and trade-offs a newcomer would
question. Newest last. When a decision is reversed, add a new entry and point the old one
to it; don't delete history.

Format:

```markdown
## <YYYY-MM-DD> <short title>

**Decision**: <what>. **Why**: <the reason, the constraint>. **Alternatives**: <what else
was considered, and why not>. **Cost**: <weight, binary size, lock-in>, if any.
```

---

## 2026-12-05 The target architecture, from the rust template

### Layers and crate rules

**Decision** (the user, through the QA selector): scanmem-rs follows the rust template's
layers (ARCHITECTURE.md §1.1): the frontends share their use cases through `scanmem-app`,
over `libscanmem`, because several frontends would otherwise each carry a copy; the look
is the design system `scanmem-tui-ui`. The crate rules are [CRATES.md](../crates/README.md), checked
by the template's `scripts/check_crates.py`; the crates stay at the repository root and
keep their names. **Why**: the frontends only read input and draw, so behaviour is the
same everywhere and tested without a UI; the compiler enforces the boundaries.
**Alternatives**: moving every crate into `crates/` (path churn for CI and packaging), a
use-case crate in every repository (busywork for one frontend). **Cost**: the refactor in
ARCHITECTURE.md §0.

### UI: design system, screens as state + view model + view

**Decision** (the user): the UI's look lives in its own design system crate (tokens, atoms,
molecules; plain values, no domain), and each screen is state, a pure view model and a pure
view; widgets are props and render (ARCHITECTURE.md §4.1). **Why**: what a screen says is
tested without a terminal, its layout from a view model built by hand; the look is set in
one place. **Alternatives**: a design-system module inside the frontend (nothing stops
domain types leaking in), draw functions reading state directly (every test through the
screen).

### Fakes at ports, no mock library

**Decision**: what tests can't use for real (time, input, a terminal, a service) sits behind
a port with a hand-written fake (ARCHITECTURE.md §7.7). **Why**: mocks pin how code works
inside and break on every refactor; fakes are asserted on results.

### Questions through the QA selector, up front

**Decision** (the user): agents ask every open question before a job, in the question
selector, each option with its pros and cons, the recommended one first (AGENTS.md rule
9); a point enters the docs only once agreed there (rule 12). **Why**: the user decides
what matters once, with the trade-offs in view, instead of finding a guess in the code.

### Dependabot: one grouped pull request

**Decision** (the user): dependabot groups every Cargo update, majors included, into one
weekly pull request, and every GitHub Actions update into another. **Why**: one pull
request a week to review, and the lockfile moves as a whole. **Alternatives**: majors in
pull requests of their own (more pull requests). **Cost**: a major that breaks the build
holds the whole group until it's fixed in that pull request.

### Workspace lints; `unsafe` denied, not forbidden

**Decision** (2026-12-06): the workspace warns on `missing_docs` and denies `unsafe_code`;
the places that need it allow it with their safety argument: libscanmem's `ptrace(2)` and
`waitpid(2)` calls (`process/ptrace.rs`), the test target's `prctl` and volatile read
(`bin/fake_target.rs`), and one test's `raise(3)`. **Why**: one place for the lints every
crate follows; `forbid` cannot be lifted where the platform needs it, and those calls have
no safe form in std or rustix. **Alternatives**: no workspace lint for unsafe code (nothing
stops it spreading).
(Since 2026-12-22 `waitpid(2)` and `prctl` go through rustix: see "rustix over libc where it
can" below.)

### `scanmem-app` holds the scan expression; the words stay in each frontend

**Decision** (2026-12-06): `scanmem-app::scan::expr(data_type, match_type, value)` turns
the value text into a `ScanExpr` for both frontends; it returns an `ExprError` and each
frontend says it in its own words (scanmem's `ParseError`, gameconqueror's status line).
The vocabularies (scanmem's `i32`/`=` tokens, gameconqueror's cycling panel and
`config.toml` names) stay in the frontends, and so do attaching and writing, which are
already one `Session` call each. **Why**: the two frontends had each written the same
rules (bytes and strings only equal-to, ranges need two bounds, comparisons with the last
scan take no value) and had drifted: gameconqueror called two numbers an invalid number.
**Alternatives**: moving the whole scan loop with its threads (gameconqueror runs scans on a
thread, scanmem inline; nothing left to share past the expression).

### `scanmem-tui-ui`: the theme moves, its loading stays

**Decision** (2026-12-06): the design system crate owns `Theme` (its fields, defaults, the
monochrome form for `NO_COLOR`, the focused border) and the pieces every panel repeated:
centring a popup, a field with its cursor, a progress ratio, a panel's block, a table with
a bold header, the status bar, a dialog and a gauge. gameconqueror keeps reading
`theme.toml`'s colour strings into a `Theme`, deciding whether colour is on, and the
labels and titles, which name its panels and scanmem's types. **Why**: the look in one
place, testable without the app; the crate never sees libscanmem or the config format.
**Alternatives**: parsing colours in the design system (it would then own a file format's
errors, which `config.toml` reports with the key's name).

### gameconqueror: a screen, widgets, and a loop over a terminal and a clock

**Decision** (2026-12-06): `app/` (state, messages, `update`) becomes `screens/scanner`
(`ScannerScreen`, formerly `AppState`), with the key handling in its `keys/`, a view model
of widget props and a view; each panel, the status bar and the overlays are widgets in
`widgets/`. `ui::run` drives the screen over two ports, `Terminal` (draw, next key within a
timeout) and `Clock`; the real ones (crossterm, the system clock), the panic hook and the
theme's resolution are start-up, in `app::tui`. The resolved theme is handed to the
terminal and down to each widget instead of living in a process-wide `OnceLock`. **Why**:
the loop's timing (ticks, the wait for a key) is tested with a scripted terminal and a fake
clock instead of not at all; widgets are tested from plain props. Scans, attaching and
writing stay in `update`, over libscanmem's `Session`, as the plan says (the ports the user
agreed to are the key source and the clock). The Match View's props borrow the match list
and format only the rows on screen, so a frame stays as cheap with a million matches.
**Alternatives**: a work port for scans and attaching (a larger change the plan didn't
include; scans already run on a thread and report through a channel).

## 2026-12-21 Quick gate per commit, all gates before a push

**Decision**: every commit passes `scripts/gates.sh quick` (formatting, clippy and tests at
the default level); the full `scripts/gates.sh` runs once, before a push and before an
agent reports a job done (AGENTS.md rule 1, ARCHITECTURE.md §11). **Why**: the full run
builds clippy and the tests three times, too slow for small commits; the quick gate still
keeps each commit building and passing its tests, so commits can be cherry-picked and
bisected. **Alternatives**: the full gates on every commit (slow, and it pushes towards
bigger commits); only `cargo check` and fmt per commit (a commit with a failing test can
land). **Cost**: a failure at another feature level, in the docs or in `cargo deny` shows
up at the end of a job instead of at the commit that caused it.

## 2026-12-21 `cargo update` at the start of every job

**Decision**: every job starts with `cargo update`; a changed `Cargo.lock` passes the quick
gate and is committed on its own, `chore: bump deps`, before any other change (AGENTS.md
rule 7, WORKFLOW.md phase 0). **Why**: the work is built and tested against current
dependencies, and the bump can be cherry-picked or reverted apart from the work.
**Alternatives**: updating once before a push (the work was tested against stale
dependencies; a break shows up late); folding the lock into the first change (unrelated
churn in that commit). **Cost**: one more commit in most jobs.

## 2026-12-21 Manual upgrades weighed, never silent

**Decision**: after `cargo update`, agents check what it could not apply (new majors) and
new APIs of updated crates; each that would improve the project goes to the user in the QA
selector with its pros, cons and price, and is done only if picked (AGENTS.md rule 7,
WORKFLOW.md phase 0). **Why**: a major upgrade can remove code or speed things up, but it
can also break an interface or raise the MSRV; the user decides with the trade-off in
front of them. **Alternatives**: waiting for dependabot's weekly pull request (no
assessment of what the upgrade buys); upgrading majors without asking (surprise breakage).
**Cost**: one more question in jobs where an upgrade is worth it.

## 2026-12-21 Smallest commits, one changelog commit per job

**Decision**: each commit is the smallest change that stands on its own (builds, passes the
quick gate, carries its tests and the docs it makes true); CHANGELOG lines are written
together in one `docs: update changelog` commit before a push (AGENTS.md rule 2,
WORKFLOW.md § Commits). **Why**: small commits can be cherry-picked onto other branches and
reverted alone; a CHANGELOG line in each commit makes nearly every cherry-pick conflict on
`CHANGELOG.md`. **Alternatives**: the changelog line in each commit (complete commits, but
conflicting cherry-picks); tests, code and docs in separate commits (a fix could be picked
without its regression test, and a test-only commit fails on its own). **Cost**: a
cherry-picked change needs its changelog line picked or written by hand.

## 2026-12-21 The user picks the branch

**Decision**: agents always ask, in the QA selector, which branch a change goes into (a new
branch, the current one, or another), even when nothing else is open (AGENTS.md rule 9).
**Why**: where a change lands (a pull request, a release branch, straight onto the default
branch) is the user's decision, and a wrong guess means moving commits around.
**Alternatives**: always a new `feat/`/`fix/` branch (wrong when the user works on one
branch, or wants the change on an existing one). **Cost**: one question in every job.

## 2026-12-21 Skills in `.agents/skills`, linked for Claude Code

**Decision**: the skills live in `.agents/skills/`, which Codex and Antigravity read; the
symbolic link `.claude/skills` points there for Claude Code, which reads only
`.claude/skills/`. **Why**: one copy of each skill for every agent; the vendor-neutral path
is read by two of the three without help. **Alternatives**: a copy per agent (they drift
apart); `.claude/skills` as the real directory and `.agents/skills` as the link (the same,
with the link on the side of the agents that read the shared path). **Cost**: a Windows
clone without symbolic links enabled (`core.symlinks`) gets a text file instead of the
link, and Claude Code finds no skills there.

## 2026-12-21 One `AGENTS.md` for every coding agent

**Decision**: `AGENTS.md` holds the instructions for every agent, with a table of what
each one reads, where its skills are and which tool is its QA selector (Claude Code
`AskUserQuestion`, Codex `request_user_input`, Antigravity `ask_question`), and how to
ask without one. `CLAUDE.md` only imports it (`@AGENTS.md`), because Claude Code reads
`AGENTS.md` itself only when there is no `CLAUDE.md`. **Why**: Codex, Antigravity and most
other agents read `AGENTS.md`; one file means no two agents follow different rules
(AGENTS.md rule 12). Procedures stay in `docs/agents/` and the skills, so `AGENTS.md`
stays short, well under Codex's 32 KiB and Antigravity's 24 KB per-file limits.
**Alternatives**: a file per agent (`CLAUDE.md`, `GEMINI.md`, ...) with copied rules
(they drift apart); a symbolic link `CLAUDE.md` → `AGENTS.md` (no place for lines only
Claude Code needs, and Claude Code's editing tools refuse to write through it).

## 2026-12-21 Crates in `crates/`

**Decision**: the crates sit in `crates/`, each in the folder of its name, as in the
template; they were at the repository root. **Why**: the user asked for it: the root keeps
the workspace, docs and scripts apart from the crates, and the layout matches the
template's other projects. **Alternatives**: the crates at the root (the old layout).

## 2026-12-21 `libscanmem` is `scanmem-core`

**Decision**: the domain crate is `scanmem-core` (folder `crates/scanmem-core`, Rust path
`scanmem_core`), the template's name for it, instead of `libscanmem`. **Why**: the user
chose the template's names for this project. crates.io keeps `libscanmem` at its last
version; `scanmem-core` is a new name there. **Alternatives**: keep `libscanmem` (no
rename for dependents, but unlike the template).

## 2026-12-21 crates.io publishing off for now

**Decision**: `deploy.yml`'s crates.io job is commented out; a tag makes the GitHub
release only. **Why**: the user stopped crates.io publishing until they decide what
happens there to the renamed crates. **Alternatives**: keep publishing (it would publish
the new names before that decision).

## 2026-12-21 The crate rules in `crates/README.md`

**Decision**: the crate rules (the graph, what each crate may depend on, who owns what)
moved from `docs/CRATES.md` to `crates/README.md`, where the template keeps them.
**Why**: the user asked for a README at the `crates/` level, as in the way* projects; the
rules are what that README says, so one file holds them. **Alternatives**: keep
`docs/CRATES.md` and add a short `crates/README.md` pointing to it (two files to keep in
step).

## 2026-12-22 `gameconqueror-tui-ui`

**Decision** (the user): the terminal design system is `gameconqueror-tui-ui` (folder
`crates/gameconqueror-tui-ui`, Rust path `gameconqueror_tui_ui`), renamed from
`scanmem-tui-ui`. **Why**: it is gameconqueror's design system and only gameconqueror uses
it; the name says whose look it is, as the other crates' names say what they serve.
**Alternatives**: keeping `scanmem-tui-ui` (reads as the `scanmem` command's UI, which has
none).

## 2026-12-22 rustix over libc where it can

**Decision** (the user): system calls go through `rustix` wherever it has them: `waitpid(2)`
(with `__WALL` as an externally defined flag), the test target's `PR_SET_PTRACER`
(`set_ptracer`), errno values (`Errno`), and gameconqueror's `O_NOFOLLOW` (`OFlags`).
`libc` stays in `scanmem-core` only for what rustix doesn't have: `ptrace(2)` with its
request constants, `__WALL` and `PTRACE_EVENT_STOP`, and one test's `raise(3)` (rustix's
safe signal call targets the whole process, which a multi-threaded test runner may hand to
another thread). gameconqueror no longer depends on `libc`. **Why**: safe, typed calls; two
`unsafe` blocks fewer (`waitpid`, `prctl`). **Alternatives**: keeping `libc` everywhere
(more `unsafe`, raw integers for flags and errors).


## 2026-12-22 Requirements name the major only

**Decision** (the user): dependency requirements in the `Cargo.toml` files name the major
only: `"1.2.3"` and `"1.2"` become `"1"`; before 1.0 the minor (`"0.32"`); `0.0.z`
requirements and those with an operator (`=`, `~`, ranges) are unchanged. **Why**: the
user's choice: an update within a major changes only `Cargo.lock`, which keeps the exact
versions; the manifests change for a new major. **Alternatives**: full `x.y.z`
requirements (every update edits the manifests). **Cost**: the manifests no longer state
the lowest version the code works with; a minimal-versions resolution could pick a release
without an API the code uses.

## 2026-12-22 The signal test raises through signal-hook

**Decision** (the user): the SIGINT test raises its signal with
`signal_hook::low_level::raise` instead of `libc::raise`. **Why**: the same thread-directed
`raise(3)` behind a safe function, from a crate `scanmem-core` already depends on for the
`signals` feature; one `unsafe` block fewer, and `libc` is left for `ptrace(2)` alone.
**Alternatives**: rustix's signal call (targets the whole process, which a multi-threaded
test runner may hand to another thread). **Cost**: none.

## 2026-12-22 The test target polls an atomic

**Decision** (the user asked for every `unsafe` block that has a safe form without losing
speed to go): `bin/fake_target.rs` keeps its value in an `AtomicU32` and polls it with a
relaxed load, instead of a `u32` read through `ptr::read_volatile`. The crate needs no
`allow(unsafe_code)` for it. **Why**: an atomic load is a real memory read on every
iteration, just as the volatile read was, so a value the harness writes through
`/proc/<pid>/mem` is still seen; it needs no `unsafe`. **Alternatives**: keeping the
volatile read. **Cost**: none measurable; the value still lives on the stack, at the
address the target prints.
The `ptrace(2)` requests stay `unsafe`: `nix::sys::ptrace` has safe forms, but its
`detach` takes a `nix::sys::signal::Signal`, which has no real-time signals, so a tracee
stopped by one would lose it on detach.
