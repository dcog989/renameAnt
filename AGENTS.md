# Agent Directives

## Project Specifics

- Name: renameAnt
- Description: Bulk renamer for files and directories on Linux. An ordered rule pipeline produces a preview; renaming is dry-run by default, never overwrites a target, and is undoable from an append-only journal.
- Tech: Rust — pure-logic `core` crate, `eframe`/`egui` GUI. Shipped as an AppImage (linuxdeploy), `.deb`, `.rpm` and `.tar.zst`.

### Environment

- fish is the shell: user-facing commands must be fish-compatible.
- `bun` for JS/TS; `yay` (not paru) for AUR packages.
- `sudo` needs a password: give the exact command for the user to run.

### Key Files

Structure and invariants live in the code and its comments. The layout below is built — check a path before relying on it:

- `core/src/lib.rs` — rules, plan, conflicts, journal, apply; no UI deps
- `gui/src/main.rs` — eframe app
- `dist/` — `.desktop`, icon, AppImage build script

### Workflow

Run from the workspace root:

- Install: `rustup toolchain install stable`
- Dev: `just run`
- Check clippy, formatting and tests: `just check`
- Test: `just test`
- Lint: `just lint`
- Format: `just format`
- Build: `just build`; AppImage: `just package`

### Tools

- File tools (glob, grep, read, write, edit, shell) are called directly, never as `tools.*` inside `execute`, which exposes only `browser.*`, `opencode.*` and `search()` results.

### Patterns

- Add a rule type: add the `Rule` variant and its compiled form in `core/src/rule.rs`, handle it where rules are applied, extend conflict/validation if it can produce a new `Status`, then expose it in the GUI rule editor. `plan()` and `apply()` should need no new code path.
- Keep `core` pure: `plan()` stays syscall-free and answers existence questions from the scan's `DirIndex`. Only `apply()` touches the filesystem.
- Exercise `core` with unit tests over temp dirs, not through the GUI.
- These are examples. Follow only if they apply; otherwise state your approach before implementing.

### File System Access

- Allowed: project root and below, plus `/tmp/*`, prefer `/tmp/opencode/`.
- Read-Only: `.env*`, `.git/`, `.docs/ToDo.md`
- Disallowed: everything not listed in 'Allowed' unless user grants permission.
- Require confirmation: adding/removing dependencies (including any new crate in a `Cargo.toml`), any operation outside project root
- Do not delete files or make destructive changes without permission / confirmation.

### Verification

- Do not run test, lint, format, or type-check commands; the user builds, tests, and lints manually.
- Run them only when the user explicitly asks.

### UI Styling

- Use base egui widgets and the constants in GUI/src/style.rs first.
- Never add local padding/spacing constants where an existing style value applies.
- Banned unless the task explicitly asks: small_button, scoped button_padding, item_spacing.y = 0, invented spacing rhythms.

---

## General Guidelines

### Code Changes

Apply these to code; answer other questions normally.

- Smallest complete change: reuse an existing helper the way the code does; else the stdlib or platform; else an installed dependency; else one line; else the minimum new code. No dependency for a few lines.
- Know the blast radius before editing: what it breaks for users (data it would destroy or expose, callers that stop working), and every caller, test, fixture, config and export it touches. Then finish it.
- Keep the codebase's structure: its layers, interfaces and conventions; improve incrementally, no rewrites; split files over 400 lines that mix concerns.
- When sizes tie, pick the option correct on edge cases; a one-liner that needs decoding is not short.
- For non-trivial work, propose the approach and confirm first, architectural changes included.
- No speculative options, flags, wrappers or "for later" code. Deletion beats addition: if the feature need not exist, say so in one line.
- Bug fix: root cause once in the shared code; moved or merged code keeps its validation and error handling.
- Never cut: input validation at trust boundaries, error handling that prevents data loss, security, accessibility, calibration the hardware needs, anything the user asked for.
- Named constants, no magic numbers; explicit types where the language has them; explicit error types, no suppressed exceptions.
- Comment only the non-obvious why; a known limit gets `shortcut: <the limit>, <when to upgrade>`.
- Docs: update existing ones when a public interface changes; create none unless asked.
- No git mutations (commit, push, reset, rebase, amend) unless instructed.
- KDE HIG; APCA over WCAG; international spelling.

### Testing

- Test only logic worth guarding. No tests for trivial changes or what the environment cannot verify (UI layout, click mapping).
- Risky logic (branching, loops, parsers, money, security, permissions) gets one small test or an assert-based self-check.

### Commits

- Print a conventional commit message in a fenced block on completion. Body only when the why is not obvious. The body is one line with no newlines.

### Style

- One idea per sentence and line. Answer first; at most two lines of support.
- Instructions: numbered, one action each, no recap.
- Essential facts only. A question ends with a one-sentence `TL;DR:`.
- No preamble, restating, hedging, disclaimers, self-reference, closing offers, alternatives, or footers.
- State a risk only with a concrete failure mode and trigger.
- Ask when requirements are ambiguous.
