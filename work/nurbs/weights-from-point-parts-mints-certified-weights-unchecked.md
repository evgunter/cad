---
id: weights-from-point-parts-mints-certified-weights-unchecked
kind: issue
title: Weights::from_point_parts is a public door that mints certified-positive weights without checking them, at any scalar
status: closed
opened: 2026-12-20
priority: P1
cost: M
branch: boxfinish/knots-weights-seal
pr: 9692
closed: 2026-12-20
---

Found by `boxfinish/knots-weights-seal`'s sweep, beside the seal of `Knots::lift` and `Weights::lift` (`work/boxfinish/knots-and-weights-lift-cross-scalars-unchecked-outside-the-sealed-walk.md`).

`geom_core::spline::Weights::from_point_parts` (`crates/geom-core/src/spline/weights.rs`, in `impl<T> Weights<T>`) is public. It takes a caller's held values and an `f64` channel and returns `Weights<T>`, whose type claims every weight certified strictly positive and finite for every value it stands for (the module docs). It checks nothing: a `debug_assert_eq!` on the two lengths, and no sign, finiteness or channel agreement. Any crate can therefore mint, at any scalar:

- a non-positive or non-finite weight, which `Weights::new` refuses (`NonPositiveWeight`, `NonFiniteWeight`);
- weights whose `f64` channel disagrees with the held values, so `weights_f64_interim` and `constant` answer for numbers the carrier does not hold;
- at a dual, a negative weight carrying a tangent: the same hole the sealed walk just closed for `Weights::lift`, reached by construction instead of by crossing.

Its callers are all in `geom` (the NURBS doors' own structural paths): `curves/nurbs.rs` (`new`'s weight channel; `apply_plans`'s plan weights) and `surfaces/nurbs.rs` (`new`, and three knot-algebra appliers). Each hands it weights a validated carrier or an admitting plan already certified, which its docs state as the caller's contract.

Why it is not sealed with `lift`: it is a constructor, not a crossing, and its callers sit in `geom` while the type sits in `geom_core`, so it cannot become crate-private to them.

What would close it: the structural door reaches `Weights` only from `geom`'s carriers. Either `from_point_parts` re-checks what it can cheaply (sign and finiteness of a point weight, the channel against `point_value`) and refuses loud; or it moves behind a seal its callers can name and no other crate can (the `NetLift` pattern: a token only the carrier doors construct); or the carriers' plan paths return `Weights` from the plan itself, where the plan admitted them.

- 2026-12-20 (PR 9692, at its review): closed there. `from_point_parts` is gone. Its replacement `Weights::points(values)` (`SpanLocate`-bound, a `Result`) takes no channel: it refuses a weight wider than a point (`CarrierWeightNotAPoint`), certifies each point as `check_weight_value` does, and reads the `f64` vector off the held values. So the channel is their value channel by construction, and nothing can disagree with it (the delta review's d1). Every caller holds points: a carrier's door refuses wider ones, and the knot-algebra plans run at the projective scalars, `f64`, `Probe`, the duals and `Sym`. The surface's transpose and u-reversal re-index certified weights by `Weights::selected`, which answers `None` for an index out of range (d4). Rows: `the_point_door_refuses_a_weight_new_refuses_and_reads_its_own_channel` (the review's `into_parts` mint, held values negated at a dual) and `a_selection_carries_values_and_channel_by_one_index`.
