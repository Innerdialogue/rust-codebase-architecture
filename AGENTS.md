# rust-codebase-architecture: agent instructions

## Purpose

This repository packages the `rust-codebase-architecture` agent skill: it audits an existing Rust crate or workspace for shallow or leaky module and crate seams, presents deepening opportunities in a standalone HTML report with before/after diagrams, and refactors the candidate the user selects while preserving observable behaviour.

## Repository layout

```
rust-codebase-architecture/
├── SKILL.md                  # the skill instructions (YAML frontmatter + workflow)
├── README.md                 # usage, install, prerequisites, fixture commands, attribution
├── AGENTS.md                 # this file
├── llms.txt                  # machine-readable index of the skill and reference files
├── references/               # supporting guides loaded by SKILL.md
│   ├── rust-deepening-guide.md
│   ├── design-it-twice-rubric.md
│   ├── html-report-spec.md
│   └── rust-boundary-checklist.md
├── fixtures/                 # before/after Cargo crates and workspaces
│   ├── README.md             # what each fixture models
│   ├── verify.sh             # verification runner
│   ├── a-shallow-pipeline/         # before/ and after/
│   ├── b-interior-mutability-leak/ # before/ and after/
│   └── c-workspace-features/       # before/ and after/ workspaces
├── .github/workflows/ci.yml  # read-only CI: SKILL.md frontmatter check + fixtures/verify.sh
├── LICENSE                   # MIT licence
└── .gitignore
```

## Verifying changes

```sh
sh fixtures/verify.sh
```

The script builds each fixture in its own temporary target directory (so an inherited or shared `CARGO_TARGET_DIR` is never used) and removes it afterwards. Cargo may generate `Cargo.lock` files; the script removes only the lockfiles newly created by the run and leaves pre-existing ones alone. Do not commit `target/` or `Cargo.lock`. Some fixtures are designed to fail, and the script passes only when those expected failures happen exactly as designed (see [`fixtures/README.md`](fixtures/README.md)).

## Rules for agents editing this repository

- Keep the `SKILL.md` YAML frontmatter valid: `name` must stay `rust-codebase-architecture` (matching the folder and repository), and `description` must stay non-empty and trigger-focused (when an agent should use the skill).
- Preserve expected-fail versus expected-pass fixture semantics:
  - Fixtures A (`a-shallow-pipeline`) and B (`b-interior-mutability-leak`): every `before` and `after` crate is expected to pass.
  - Fixture C (`c-workspace-features`): `before` passes with default features, but `cargo test --workspace --features billing_core_before/strict_rounding` is an expected failure (exit 101); the `after` workspace must stay green on both legs.
- Do not weaken `fixtures/verify.sh` checks to make a run pass; fix the cause instead.
- Keep CI read-only: [`.github/workflows/ci.yml`](.github/workflows/ci.yml) must keep `permissions: contents: read`, with no deploy steps or secrets.
- Preserve the licence and attribution notices in `LICENSE` and the README Attribution section.
- Use `Innerdialogue` / `innerdialogue` only for the owner or author; never add personal names, emails, or private URLs.
