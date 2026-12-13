---
id: a-dual-over-an-enclosure-squares-a-frame-by-the-plain-formula-where-its-base-encloses-it
kind: issue
title: A dual over an enclosure squares a frame by the plain formula where Interval encloses it, so its value channel is not the Interval build
status: closed
opened: 2026-12-12
priority: P1
pr: 9137
branch: scalar/a-dual-squares-through-its-base
closed: 2026-12-13
---


## Finding

DUAL-DESIGN DL1 (`docs/DUAL-DESIGN.md`) says: "a `Dual<T>` is the tangent bundle of the `T` build — its value channel IS the plain-`T` run bit-identically". At `T = Interval` it is not.

`Real::square_frame`, `Real::enclose_unit` and `Real::enclose_rotation` (`crates/geom-core/src/real.rs`, the defaults) answer `None` at every scalar but `Interval`, which overrides them with the centered form (`crates/geom-core/src/interval.rs`). `Dual<Interval>` takes the defaults (`crates/geom-core/src/dual.rs`'s `impl Real for Dual<T>`), so it squares a frame by the plain formula on its value channel, and its value channel holds a wider enclosure than the `Interval` build.

**Witness**: a D-profile rod filleted on one crease (`sweep::test_support::rod_d_profile_at`, `rod_creases`, `sweep::blend::fillet_edges`), built at `Dual<Interval>` and at `Interval`. Copied out to `Interval` (`topo::copy_out::copied_out`), the dual body's copy differs from the `Interval` build's own copy in 2 edges (description, carrier, params, turn) and 2 rows.

**Cause, confirmed by a probe** (BOXFINISH body-scalar-map, not committed): `Dual<T>::square_frame` answering through `T::square_frame` on the value channel, with a constant tangent, makes the two equal on every field. Without it they differ.

**The row that pins it**: `sweep`'s `review_copy_out_differential::curved_bodies_with_live_tangents_copy_out_at_dual_interval` holds the filleted rod to finish only (`Held::Finished`). It goes red the day the two agree, to be held to equality then.

## The question

How a dual over an enclosure should answer the three doors. On the value channel, what does the tangent of a squared frame become? The probe gave it zero, which is no derivative. Or is DL1's sentence restricted to point bases?

## 2026-12-13: measured on the unit's base (`3220734c95f`), one door built and two stopped

**`Real::square_frame` is clean, and built.** `Interval::square_frame` encloses `linalg::squared_columns`, the centred form of that same map met with its plain evaluation. The dual's fallback when the door answers `None` (`RigidMotion::squared`, through `squared_about(UnitVec3::squared(w), u)`) is the same formula. So the plain dual tangent is the derivative of the map `T` encloses. `Dual::square_frame` now answers `T`'s door on the value channel and the plain squaring's tangent, or `None` where `T` answers `None`. The filleted D-rod's copy at `Dual<Interval>` equals the `Interval` build's own copy.

**`Real::enclose_rotation` and `Real::enclose_unit` are stopped: the dual's `None` is load-bearing.** Each door has one caller, which crosses witness kinds: `RigidMotion::map_scalar` for the first, `UnitVec3::map_scalar` for the second. "No read carries a frame into `Dual` or `Sym` from another scalar's lane" is the contract stated in the module docs (`linalg/rigid_motion.rs`, "Crossing scalars"; `linalg/unit_vec.rs`), and `no_read_carries_a_frame_into_a_dual_or_a_form` asserts the dual's `None`. A `Some` would open that read. There is also no plain formula at the dual to take a tangent from: the `None` arm poisons and does not compute.

**What the stop leaves in place, measured.** `RigidMotion::squared` with directions that are certified points still differs between the two builds. At `Interval` it takes `squared_as_stated`: a mint at `f64`, read in by `enclose_rotation`. At `Dual<Interval>`, `Real::stated_point` is the default `None`, so the squaring goes through `square_frame` on point boxes. Squared from `w = (0.3, −0.4, 0.86)` and `u = (0.9, 0.2, 0.1)` by a throwaway row, all 9 entries differ, with a tangent of 0 and with a tangent of 1. The dual's entries are a few ulps wider. `squared_about_stated` reads the same way, and so does `UnitVec3::held` (`linalg/unit_vec.rs`): at `Interval` it keeps stated points as they are, and at the dual it measures them and may square them. Closing that difference needs `Dual::stated_point` to forward and a read of an `f64` frame into the dual. The read is the contract above, and that is the design question this stop leaves open. A point-stated frame's tangent would also be lost through the `f64` mint, so forwarding is not a free choice.

**Sibling doors** (`Interval` overrides them and the dual takes the default) are filed as `a-dual-over-an-enclosure-chooses-and-meets-on-its-value-channel-apart-from-its-base`: `chosen_point` and `meet_readings`, both measured apart.

## Closed (2026-12-13)

By PR 9137. `Dual::square_frame` answers `T`'s door on the value channel and the plain squaring's dual tangent, which is the derivative of the map `T`'s door encloses (`linalg::squared_columns`). The filleted D-rod's copy at `Dual<Interval>` is held to equality with the `Interval` build's own copy.

The PR's rows:
- `geom-core`'s `dual::tests`: one box, nine box shapes, and a slotted tangent.
- `sweep`'s `review_copy_out_differential::a_squared_frames_tangent_at_dual_interval_holds_dual64s`: a tilted prism whose wall frames are squared from boxes. The `Dual<Interval>` tangent holds `Dual64`'s, and a zero tangent goes red there.

The stop's remainder is a stated frame squaring apart from its base at a dual. It moves to `a-frame-squared-from-stated-points-at-a-dual-is-not-its-bases-mint` (P2): no production reader compares the two builds there, and closing it needs a read the "Crossing scalars" contract forbids.
