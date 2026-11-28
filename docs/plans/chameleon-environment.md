---
kind: plan
scope: materia
status: draft
confidence: medium
version: '1.2'
created: 2026-11-28
updated: 2026-11-28
last-reviewed: 2026-11-28
owners:
  - Mark Stega
open-questions: []
blocked-on: null
related:
  - docs/product/build-test-deploy-plan.md
tags:
  - toolchain
  - bootstrap
  - ci
---

# Chameleon environment

**One development environment for every Materia repository, kept in one place.** Today it lives in chameleon
(`toolchain.jsonc`, `startup.ps1`/`.sh`, `scripts/bootstrap-environment/`, and the helpers in `scripts/runtime/`),
and a second repository would have to copy it, so the copies would drift. This plan moves it into its own
repository, which every other repository uses by version.

This plan lives in ChamTerm until the new repository exists, and then moves there.

## Table of Contents

- [Why one standard, not one per repository](#why-one-standard-not-one-per-repository)
- [Requirements](#requirements)
- [Design](#design)
- [Phases](#phases)
- [Risks](#risks)
- [Change Log](#change-log)

## Why one standard, not one per repository

Some tools exist once per machine whatever directory a shell is in: the .NET SDKs, the GitHub CLI, rustup's default
toolchain, proto itself. Two repositories that pin them differently would fight over the machine. So Materia sets
**one standard**, one `toolchain.jsonc`, and every repository builds with it (Mark, 2026-11-28). A repository does
not carry its own `toolchain.jsonc`.

Until this repository exists, ChamTerm keeps a verbatim copy of chameleon's `toolchain.jsonc` at its root, so the
standard it builds with is written down beside it (Mark, 2026-11-28). The copy goes in Phase 3.

## Requirements

- [ ] **One repository holds the standard and the code that installs it:** `toolchain.jsonc`, the bootstrap, the
  verify scripts and the startup scripts: `materia-technologies-inc/chameleon-environment`, public, MIT (Mark), so
  ChamTerm's outside contributors can read and run it.
- [ ] **Releases are tagged** (`v1.0.0`, …). A change to the standard is a new tag, never a change under an existing
  one.
- [ ] **A machine has one version of the standard installed**, at a fixed location
  (`~/.materia/chameleon-environment/`, a checkout of a tag).
- [ ] **Each repository declares the lowest version it builds with**, in a one-line file
  (`.chameleon-environment`, holding `v1.0.0`). Its startup fails, naming both versions, when the machine's is older,
  and says how to move the machine forward. A newer machine version is fine.
- [ ] **Each repository keeps only its own steps:** chameleon's website and testsite installs and its
  `CHAMELEON_LICENSE_TOKEN` check, ChamTerm's `pnpm install`. The standard's startup runs them as a hook,
  `scripts/setup-repository.ts` in the repository, after the machine is ready.
- [ ] **Everything runs on Bun.** Deno is retired: the shell scripts install proto and Bun, and Bun runs every
  TypeScript step. The conversion finishes in chameleon (`deno-to-bun`) before the code moves, and ChamTerm never
  uses Deno (Mark).
- [ ] **The standard includes both TypeScript pins**, `typescriptBuild` (7.x) and `typescriptApi` (6.x), until the
  tools that need TypeScript's API (typescript-eslint and the others) support version 7 everywhere; then they become
  one pin (Mark).
- [ ] **GitHub Actions use the same standard** through a composite action in the same repository,
  `uses: materia-technologies-inc/chameleon-environment/setup@v1.0.0`, with an input naming the tools a job needs
  (`rust,node,pnpm`), so a job does not install .NET to run `cargo test`.
- [ ] **Files that other tools read stay in a repository, and are checked against the standard:**
  `rust-toolchain.toml`, `.node-version` and `package.json`'s `packageManager`. They let rustup, CI and an outside
  contributor without the standard get the right version. `verify-environment` fails when one disagrees with the
  standard, and `--apply` rewrites them, so they cannot drift.

## Design

```text
materia-technologies-inc/chameleon-environment   (tagged v1.0.0, v1.1.0, ...)
├── toolchain.jsonc                 the Materia standard
├── startup.ps1, startup.sh         machine setup: proto, Bun, then the TypeScript bootstrap
├── src/                            bootstrap, verify-environment, prune, runtime helpers (Bun)
└── setup/action.yml                the GitHub Action

any Materia repository
├── .chameleon-environment        "v1.0.0": the lowest standard it builds with
├── startup.ps1, startup.sh         ~30 lines: find or fetch the machine's standard, check the version,
│                                   run it, then run this repository's hook
├── scripts/setup-repository.ts     this repository's own steps
└── rust-toolchain.toml, .node-version, ...   written from the standard, checked by verify-environment
```

**What happens to chameleon's `toolchain-sync`:** it copies one worktree's pins to every other worktree. With one
standard per machine there is nothing to copy, so it retires. Its other job, finding the machine's worktrees, moves
to the pruning step, which removes an old tool version only when no known checkout still declares a standard that
uses it.

## Phases

### Phase 1 — The repository exists and installs a machine

- [ ] Chameleon's Deno-to-Bun conversion is complete, and its bootstrap runs on Bun alone.
- [ ] The repository is created by Mark, with `main` protected as ChamTerm's is.
- [ ] The code moves from chameleon, with its history (`git filter-repo` on the moved
  paths), so `git blame` still explains each line.
- [ ] Chameleon-only steps move out to chameleon's hook.
- [ ] `v1.0.0` installs a clean Windows, macOS and Linux machine, and `verify-environment` passes on each.

### Phase 2 — Chameleon uses it

- [ ] Chameleon's startup scripts become the thin version, with `.chameleon-environment` and its hook.
- [ ] Chameleon's workflows use the action.
- [ ] Chameleon's copy of the bootstrap, `toolchain.jsonc` and `toolchain-sync` are deleted.
- [ ] A gating run is green on the change.

### Phase 3 — ChamTerm uses it

- [ ] ChamTerm gets the thin startup scripts, `.chameleon-environment` and a hook for `pnpm install`.
- [ ] ChamTerm's CI uses the action.
- [ ] ChamTerm's copy of `toolchain.jsonc` is deleted.
- [ ] `verify-environment` checks ChamTerm's `rust-toolchain.toml`, `.node-version` and `packageManager`.
- [ ] `CONTRIBUTING.md` offers an outside contributor the standard's startup script, with the caveat that it sets
  machine-wide defaults (rustup's default toolchain, the .NET SDKs) and removes versions it does not use; or, instead,
  installing just the versions that `rust-toolchain.toml`, `.node-version` and `packageManager` name (Mark).

### Phase 4 — Every other Materia repository

- [ ] Each repository that builds code is listed with its state: using the standard, or not yet.

## Risks

- **Moving the standard forward moves every repository on the machine at once.** That is the point of one standard,
  but a repository that breaks on the new version blocks the others. A new tag is tried in each repository's CI
  through the action before machines take it.
- **The bootstrap sets machine-wide defaults** (`rustup default`, global .NET SDKs) and prunes old versions. That
  suits Materia's machines, and not every outside contributor's, so Phase 3 offers the script with that caveat.
- **Fetching the standard needs the network once per version**, on a machine's first startup and on each move
  forward. Later startups use the installed checkout.

## Change Log

| Date       | Version | Author | Change  |
| :--------- | :------ | :----- | :------ |
| 2026-11-28 | 1.2     | Mark Stega & Claude | **ChamTerm copies chameleon's `toolchain.jsonc`** (Mark) until this repository serves it; the copy is deleted in Phase 3 |
| 2026-11-28 | 1.1     | Mark Stega & Claude | **Named `chameleon-environment`, public, MIT** (Mark); the checkout is `~/.materia/chameleon-environment/` and a repository's version file `.chameleon-environment`<br><br>**The Bun conversion finishes in chameleon first** (Mark), as the first item of Phase 1; ChamTerm never uses Deno<br><br>**Both TypeScript pins are in the standard** (Mark) until TypeScript 7 works everywhere<br><br>**Outside contributors are offered the script with its caveat** (Mark), or the versions the pinned files name. No open questions remain |
| 2026-11-28 | 1.0     | Mark Stega & Claude | **Created**, in ChamTerm until the repository exists. **One Materia standard** (Mark): one `toolchain.jsonc` for every repository, because some tools exist once per machine; repositories declare the lowest standard they build with; their own steps run as a hook; Bun replaces Deno; a GitHub Action for CI; `rust-toolchain.toml` and its kind kept in a repository and checked against the standard. Four phases, four open questions |
