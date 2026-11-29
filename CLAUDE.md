# CLAUDE.md

The agent rulebook for ChamTerm. **It holds only what an agent must know before touching anything.** Rationale and
detail live in `docs/`. Before adding a paragraph here, ask: *would an agent do the wrong thing without this, on a
task it has not started yet?* If not, it belongs in a code comment or a document.

## 1. What ChamTerm is

A cross-platform terminal (Windows, macOS, Linux) built on Tauri v2, for running CLI agents such as Claude Code next
to build and test sessions, one window per directory or Git worktree.

- **What to build:** `docs/product/product-requirements.md`
- **The order to build it in:** `docs/product/build-test-deploy-plan.md`. Work follows its steps, one at a time;
  do not start a step whose predecessor is not done.

```text
src/            Frontend: TypeScript, xterm.js, the tab bar and, later, panes
src-tauri/      Tauri host: windows, commands, plugins. Glue only
crates/pty/        chamterm-pty: PTY sessions (no Tauri dependency)
crates/workspace/  chamterm-workspace: repository, branch and worktree detection
crates/config/     chamterm-config: config.toml
docs/           product/, adr/, design/, plans/, dev/
```

## 2. How to work

- **Do the work yourself; one implementation pass, one verification pass.** Spawn a subagent only when answering
  means reading across many files. Never spawn one instead of reading the code.
- **One small change, verify it, then the next.** Never break working behavior for a better architecture.
- **Ask for a requirement rather than invent one.** An unsettled choice goes in the document's `open-questions`
  and to Mark.

## 3. Response style

- Lead with the outcome in a sentence or two; detail after. No preamble, no recap.
- Use the repository's names for things. Do not coin terms.
- Report faithfully: failed tests with their output, skipped steps as skipped.
- **en-US** everywhere: prose, code, comments, commits, identifiers.

## 4. Names

- **ChamTerm** wherever a person reads it: window titles, menus, installers, documents.
- **`chamterm`** for the binary, CLI, config directory and crate prefix (`chamterm-pty`).
- Bundle identifier: **`tech.materia.chamterm`**.

## 5. Branches

| Action | Permission |
| :----- | :--------- |
| Commit or push the current work branch | Free |
| Open or push to a pull request | Ask |
| Create a branch or worktree | Ask |
| Merge or rebase | Ask, every time |
| Push to `main` | Never |
| Merge a pull request, or start or publish a release | Never: Materia gates both |

## 6. Rules that bite

- **The crates under `crates/` never depend on Tauri.** The product's later phases (file browser, editor, preview)
  must not need a change to the PTY backend.
- **Every platform difference sits behind `#[cfg(...)]` in one module**, never scattered through call sites.
- **Nothing reaches the network except the opt-in update check** in the `update_check` module. No other HTTP client, no telemetry.
- **Every window is its own process.** Never route windows through one process; a crash must stay in its window.
- **Keyboard input belongs to the program in the terminal** unless ChamTerm binds that key. Never swallow a key
  ChamTerm does not use.
- **On Windows, run builds in PowerShell**, not Git Bash.
- Package manager: **`pnpm`**. Not `npm` or `yarn`.
- **Never Deno.** Scripts run on Bun. The toolchain is the Materia standard: `docs/plans/chameleon-environment.md`.

## 7. Commands

Filled in as the plan's steps land.

| Task | Command |
| :--- | :------ |
| Run in development | `pnpm tauri dev` |
| Rust tests | `cargo test --workspace` |
| Rust lint | `cargo fmt --check` and `cargo clippy --workspace -- -D warnings` |
| Frontend checks | `pnpm check` |
| Frontend tests | `pnpm test` (Node's test runner, `tests/`) |
| Release build | `pnpm tauri build` |

## 8. Testing

- **A test that has never failed proves nothing.** Break the behavior once and see the test go red.
- **Tests control time.** No fixed sleeps; wait on a condition or a signal.
- **The PTY is tested on all three operating systems in CI.** A failure on one is a defect, never "the environment".
- Every skipped test names an issue and how to reproduce it.

## 9. Documents

Planning and requirements documents in `docs/` carry YAML front matter (`kind`, `status`, `version`, `created`,
`updated`, `owners`, `open-questions`, `related`) and end with a **Change Log** table, newest first:

```markdown
| Date       | Version | Author              | Change  |
| :--------- | :------ | :------------------ | :------ |
| YYYY-MM-DD | 1.1     | Mark Stega & Claude | **What changed** (who decided it) |
```

Any change to a document updates `updated`, raises `version`, and adds or extends today's row. The author is the
session's git user, plus `& Claude` when AI-assisted. A decision records who made it, in parentheses.
