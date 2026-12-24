# rust-codebase-architecture

[![CI](https://github.com/Innerdialogue/rust-codebase-architecture/actions/workflows/ci.yml/badge.svg)](https://github.com/Innerdialogue/rust-codebase-architecture/actions/workflows/ci.yml)

A portable AI agent skill (`SKILL.md`) for improving the architecture of an **existing** Rust crate or workspace. It audits modules and crate seams for shallow or leaky structure, presents deepening opportunities in a standalone HTML report with before/after diagrams, and refactors whichever candidate the user selects while preserving observable behaviour.

## When to use this skill

Use this skill when the user wants to improve the architecture of existing Rust code, including:

- **Over-exposed `pub` surfaces:** `pub` structs with raw fields, `pub use` re-exports of internal helpers, or items that only need `pub(crate)`, `pub(super)`, or private visibility.
- **Leaked interior mutability or locks:** `Rc<RefCell<_>>`, `Arc<Mutex<_>>`, or guard types (`Ref<'_, T>`, `MutexGuard<'_, T>`) exposed across public seams, and locks held across `.await`.
- **Pass-through layers:** thin wrapper modules, single-field wrappers, or single-implementation traits that forward calls without hiding invariants or policy.
- **Tangled crates and feature flags:** premature crate splits, dependency cycles or duplicates, and non-additive Cargo features.
- **High-churn areas:** modules that git history shows changing often and that are hard to change or test.

The skill stays read-only through discovery, diagnosis, and reporting, and edits code only after the user picks a candidate. It is not intended for greenfield project design, read-only diff or pull-request review, or fixing a specific compiler error or failing test.

## What's inside

| Path | Purpose |
| --- | --- |
| [`SKILL.md`](SKILL.md) | Core agent workflow: hot-spot discovery, Rust boundary diagnosis, deletion test and seam ratings, HTML report, and user-selected refactor with verification |
| [`references/rust-deepening-guide.md`](references/rust-deepening-guide.md) | Dependency categories, seam discipline, interior-mutability containment, and replace-don't-layer testing |
| [`references/design-it-twice-rubric.md`](references/design-it-twice-rubric.md) | Comparing alternative Rust interfaces on depth, locality, ownership, and semver impact |
| [`references/html-report-spec.md`](references/html-report-spec.md) | Offline-safe standalone HTML report scaffold with inline SVG diagrams (optional Mermaid only on request) |
| [`references/rust-boundary-checklist.md`](references/rust-boundary-checklist.md) | Rust visibility, interior-mutability, crate/feature, and verification command checklist |
| [`fixtures/verify.sh`](fixtures/verify.sh) | Verification runner for the before/after fixture crates, including the expected non-additive feature failure |
| [`fixtures/README.md`](fixtures/README.md) | Individual fixture crates and what each before/after pair illustrates |
| [`.github/workflows/ci.yml`](.github/workflows/ci.yml) | Read-only CI (`contents: read`) validating `SKILL.md` frontmatter and running `fixtures/verify.sh` |

## Quick install

Clone or copy this repository as `rust-codebase-architecture` into your coding agent's skills directory (keeping `SKILL.md`, `references/`, and `fixtures/` together):

```sh
# Generic / shared agents directory
git clone https://github.com/Innerdialogue/rust-codebase-architecture.git .agents/skills/rust-codebase-architecture

# Claude Code
git clone https://github.com/Innerdialogue/rust-codebase-architecture.git .claude/skills/rust-codebase-architecture

# Cursor
git clone https://github.com/Innerdialogue/rust-codebase-architecture.git .cursor/skills/rust-codebase-architecture
```

Or point your agent directly at [`SKILL.md`](SKILL.md) and describe the Rust crate or workspace to review.

## Repository layout

```
rust-codebase-architecture/
├── SKILL.md                                # the skill instructions
├── references/
│   ├── rust-deepening-guide.md
│   ├── design-it-twice-rubric.md
│   ├── html-report-spec.md
│   └── rust-boundary-checklist.md
├── fixtures/                               # before/after Cargo crates and workspaces
│   ├── README.md
│   ├── verify.sh
│   ├── a-shallow-pipeline/                 # before/ and after/
│   ├── b-interior-mutability-leak/         # before/ and after/
│   └── c-workspace-features/               # before/ and after/ workspaces
├── .github/
│   └── workflows/
│       └── ci.yml                          # read-only CI: metadata check + fixtures/verify.sh
├── README.md
├── LICENSE
└── .gitignore
```

## Prerequisites

- Read access to the Rust crate or workspace being reviewed. Static review works without running Cargo.
- A Rust toolchain with `cargo`, needed to run the fixture crates and the skill's verification commands.
- A POSIX shell (`sh`) to run the fixture verification script.
- `git` is optional and only used for hot-spot discovery from commit history; the skill has a fallback for non-git or shallow-history projects.

Optional tools:

- `cargo-clippy`, for lint checks (`cargo clippy --all-targets`).
- `cargo-public-api` with a nightly toolchain, for public API diffs.
- `xdg-open`, `open`, or `start`, only to open the generated HTML report.

The fixtures were tested with `rustc 1.85.1` / `cargo 1.85.1`.

## Running the fixture tests

From the repository root:

```sh
sh fixtures/verify.sh
```

The script builds each fixture in its own temporary target directory, so it also works when `CARGO_TARGET_DIR` is set to a shared location, and removes that temporary directory afterwards. It checks `cargo test` results, `cargo metadata --no-deps --format-version 1`, `cargo tree --depth 2`, and that no compiler warnings are produced. When `cargo clippy` is installed it also runs `cargo clippy --all-targets -- -D warnings` on each fixture; otherwise it prints `SKIP` for those checks.

The `before` and `after` crates for fixtures A (`a-shallow-pipeline`) and B (`b-interior-mutability-leak`) are all expected to pass their tests. Fixture C (`c-workspace-features`) demonstrates a non-additive feature: `before` passes with default features, but `cargo test --workspace --features billing_core_before/strict_rounding` is expected to fail (exit 101) on `computes_default_half_up_total`. The script passes only if that failure happens exactly as designed. The `after` workspace stays green with default features and with `strict_rounding` enabled.

Running `cargo` in the fixtures generates `Cargo.lock` files. `verify.sh` removes any `Cargo.lock` it created when it exits, and leaves lockfiles that already existed before the run untouched. `**/Cargo.lock` is also listed in `.gitignore`.

Individual fixtures are described in [`fixtures/README.md`](fixtures/README.md).

## Continuous integration

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs on pushes and pull requests to `main` with read-only repository permissions (`contents: read`). It checks that `SKILL.md` has valid frontmatter with non-empty `name` and `description` fields, prints the Rust toolchain and Clippy versions, and runs `sh fixtures/verify.sh`. Because `verify.sh` runs `cargo clippy --all-targets -- -D warnings` itself whenever Clippy is installed, the Clippy checks are covered by that same run on runners that have Clippy.

## Tested Hosts

Cross-host assistant testing: **Not yet tested**.

The fixtures were verified locally with `rustc 1.85.1` / `cargo 1.85.1`. `cargo clippy` and `cargo public-api` were not installed locally, so the Clippy checks in `verify.sh` were skipped there. No assistant-level evaluation or A/B benchmark of the skill has been run.

## Attribution

Adapted from [mattpocock/skills](https://github.com/mattpocock/skills) (MIT licence, Copyright (c) 2026 Matt Pocock): `skills/engineering/improve-codebase-architecture` and `skills/engineering/codebase-design`. The overall workflow, shared vocabulary, deletion test, seam guidance, HTML report approach, and design-it-twice framing come from those skills; the Rust-specific guidance, references, and fixtures were written for this repository.

## Licence

[MIT](LICENSE)
