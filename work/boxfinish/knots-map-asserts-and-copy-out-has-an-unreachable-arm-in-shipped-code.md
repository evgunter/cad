---
id: knots-map-asserts-and-copy-out-has-an-unreachable-arm-in-shipped-code
kind: issue
title: Two shipped panics the two-doors review met: Knots::map's plain assert! on a moved breakpoint, and copy_out's unreachable! on a plain surface that refuses as approximating
status: open
opened: 2026-12-19
priority: P3
cost: E
---


Found by PR 9104's review (the two-doors unit). Neither is that unit's code; both are left as they were.

- **`geom_core::spline::Knots::map`** (`crates/geom-core/src/spline/knot_values.rs:339`) is a public constructor that re-validates, and returns a `Result`. Where `f` moves a point breakpoint to another point, it panics on a plain `assert!` in every build, beside its own `Err` path. Its doc calls that "the caller's lift contract, broken". A typed `SplineError` would refuse loudly without a panic in a shipped build. That is the fail-loud way the rest of the door takes.
- **`topo::copy_out`** (`crates/topo/src/copy_out.rs:150`, main's since approx-slot, PR 9197) matches a surface's projection. It hands every arm but `Surface::Approx` to `SurfaceSlot::plain`, then answers that door's `UncertifiedApprox` refusal with `unreachable!`. The invariant holds by the arm above. But the refusal is typed and the match could take it as the arm it is: the approximating surface's own arm, or the copy-out's error.

**What would close it.** `Knots::map` refuses a moved breakpoint by a `SplineError`, and the copy-out's match has no unreachable arm.
