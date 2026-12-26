---
id: a-test-binary-run-by-hand-below-the-least-tolerance-passes-at-the-default
kind: issue
title: A test binary run by hand, or by cargo test, at a tolerance the kernel does not admit passes at the default one without a word
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: E
branch: ssi/no-tolerance-fallback
---

Found by the lane of PR 10888, whose rows "at 1e-12" had all run at 1e-9.

`CAD_TOLERANCE_EPS=1e-12` is below the least ε a run admits (1.37e-12 at
K = 10, `.config/least-eps`). `Tol::witness` then commits the default ε and
records the refusal (`Tolerance::env_init_errors`,
`crates/geom-core/src/tolerance.rs`), as its doc says, and nothing prints
it. `nextest` stops such a run before its first test
(`scripts/admitted-eps.py`). That script names what it does not cover:
`cargo test`, pncad-py's Python tests and the demos. A test binary run by
hand is another.

Only geom-core's own suite asserts that the record is empty
(`global_get_env_sanity_and_once_semantics`), so any other crate's tests
pass at an ε that nobody asked for.

**Not a few lines.** `Tol::witness` is documented as infallible and total,
and the library is not to panic over it (D9), and binaries call it too. So
the check belongs where only tests go: a door in `test-utils` that every
suite's `all.rs` runs first, or the test-support feature of geom-core.

**Done when** `cargo test` at an ε the kernel refuses fails, and names the
least one.

## Closed (2026-12-26)

`cargo test`, a test binary run by hand and nextest all stop at the first
`Tol::witness`, whose panic names the variable, its text and the least ε.
The nextest setup script (`scripts/admitted-eps.py`) is retired: it
restated the kernel's rule beside it, for one of the ways to run a test,
and could not say what the kernel says at another K.
