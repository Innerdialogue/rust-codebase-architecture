# Fixtures

Minimal, zero-dependency Cargo crates and workspaces illustrating the architecture problems targeted by `rust-codebase-architecture`. Every before/after crate uses a distinct Cargo package name so they never collide under a shared toolchain or workspace inspection.

| Fixture | Before Package(s) | After Package(s) | Friction Illustrated |
|---|---|---|---|
| `a-shallow-pipeline` | `ledger_shallow_before` | `ledger_deep_after` | Four over-exposed `pub mod` stages with leaked fields, a pass-through wrapper (`apply_tax_wrapper`), and caller-enforced call ordering collapsed into one deep `summarize_invoice` interface. |
| `b-interior-mutability-leak` | `cache_leak_before` | `cache_deep_after` | Public `Rc<RefCell<_>>` field, leaked `Ref<'_, Entry>` return value, caller-managed expiry/quota invariants, and a speculative single-adapter `SessionBackend` trait replaced with an owned `SessionCache`. |
| `c-workspace-features` | `billing_core_before`, `billing_api_before` | `billing_core_after`, `billing_api_after` | Leaked `pub mod raw_math` across workspace crates and a **non-additive** `strict_rounding` feature (enabling it breaks `billing_api_before`'s default half-up expectation via feature unification), fixed by hiding `raw_math` privately and adding `tax_cents_half_even`. |

## Verification

Run the portable verification script (POSIX `sh` + `cargo` only):

```sh
sh fixtures/verify.sh
```

`verify.sh` creates a private temporary directory via `mktemp -d`, assigns each fixture its own `CARGO_TARGET_DIR` inside that directory, cleans it up via `trap` on exit/interrupt/termination, and checks:

- `cargo test` results (including confirming `billing_api_before` fails when `billing_core_before/strict_rounding` is enabled, while `c-workspace-features/after` stays green both with default features and with `billing_core_after/strict_rounding` enabled)
- `cargo metadata --no-deps --format-version 1`
- `cargo tree --depth 2`
- Zero compiler warnings
- Optional `cargo clippy --all-targets` when installed (prints `SKIP` cleanly when missing)

No `target/` artifacts are left inside `fixtures/`.
