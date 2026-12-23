---
id: knots-and-weights-lift-cross-scalars-unchecked-outside-the-sealed-walk
kind: issue
title: Knots::lift and Weights::lift cross a spline's held knots and weights between scalars through any closure, public for the NURBS doors' walk
status: closed
opened: 2026-12-13
priority: P1
cost: M
branch: boxfinish/knots-weights-seal
pr: 9692
closed: 2026-12-21
---


Found by `boxfinish/two-doors`'s second-pass sweep. That sweep looked for every `fn` that takes `Fn(T) -> U` across scalars, whatever its name.

`geom_core::spline::Knots::lift` (`crates/geom-core/src/spline/knot_values.rs`, `lift`) and `geom_core::spline::Weights::lift` (`crates/geom-core/src/spline/weights.rs`, `lift`) are public, and each takes a caller's closure. Each re-reads a spline's held knots or weights at another scalar and carries the structure without checking it. A `Knots` holds a witness: breakpoints that are points, and a structure its constructor validated. So a closure that moves a point breakpoint, or reorders two, yields a value `Knots::new` would refuse. `Knots::map` re-validates and returns a `Result`, so it is a constructor, and it stays.

Callers, at `two-doors`'s head:

- The NURBS doors' own walk, in `geom`: `NurbsCurve2`/`NurbsCurve3::walk_by` (`curves/nurbs.rs`) and `NurbsSurface::walk_by` (`surfaces/nurbs.rs`). These are crate-private in `geom` and reached only through the sealed record walk (`MapScalar::walked`), the test build's `fixture_at`, and `NurbsCurve3<Interval>::bracketed`.
- Tests:
  - `geom-core` `spline/plan_inputs.rs` (5, in its test module);
  - `geom` `curves/nurbs.rs` (2, test rows);
  - `topo` `spline_trim.rs` (1, a test row).
- Nothing else: no projection, inclusion or same-scalar carry calls them outside the walk.

Why `two-doors` did not seal them: the walk that calls them is in `geom`, and `Knots`/`Weights` are in `geom_core`, so neither can become crate-private to its walk. Sealing them means giving `Knots` and `Weights` a record map of their own (`MapScalar::walked`, sealed), with the closure body private to `geom_core`. It also means moving the NURBS walk from a closure to a `Walk` throughout. `NurbsCurve3<Interval>::bracketed`, the memo's re-read of a net through its brackets, then needs a walk of its own, or a ruling that the decoration cap it applies is not read (`two-doors` found no production reader of `Def` against `Com`). The seal `two-doors` landed covers the named doors (`map_scalar` on every family, `OverScalar::map`, `MapScalar::crossed_to`). This row is what it leaves open.

What would close it: `Knots` and `Weights` cross by the sealed walk only; the test callers build their fixtures through a test-support door or through `Knots::map`.

- 2026-12-19 (PR 9104's review): **the target can be a dual.** Both doors are bounded `U: Real`, and `Real` includes the duals.
  - `Knots::lift(|x| Dual64::new(-x, 1.0))` mints a knot vector whose breakpoints run backwards and carry a tangent. `Knots::new` and `Knots::map` refuse the order: breakpoints must ascend (and `map` must keep each point). A tangent they admit: a knot held as a `Dual` variable is C6's design.
  - `Weights::lift` mints a non-positive weight the same way, which `Weights::new` refuses by sign; a tangent-carrying positive weight it admits.
  - So the hole is wider than "a closure that moves a point": these doors reach a scalar no `f64` spline may enter (DUAL-DESIGN DL5.2: no door embeds `f64` geometry into a dual).
  - `NurbsCurve3<Interval>::bracketed`, named above as a caller, is gone: it retired in the fix pass for `read_brackets`, which is the identity at `Interval`. The decoration-cap question it raised is answered: no reader is above `Def`.
- 2026-12-20 (PR 9692's review, n5): the addendum above said `new` refuses tangents. It refuses order and sign only, and is corrected in place.
