# Unit brief — a dual over an enclosure squares a frame through its base

**Branch** `scalar/a-dual-squares-through-its-base`, from base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c` (origin/main).
**Row** `work/scalar/a-dual-over-an-enclosure-squares-a-frame-by-the-plain-formula-where-its-base-encloses-it.md`.
**Ratified text** `docs/DUAL-DESIGN.md` DL1: "a `Dual<T>` is the tangent bundle of the `T` build — its value channel IS the plain-`T` run bit-identically".

## The ruling this unit works under (the orchestrator's)

DL1 stands, and the code follows it. `Real::square_frame`, `Real::enclose_unit` and `Real::enclose_rotation` at `Dual<T>` answer through `T`'s own door on the value channel. The tangent channel is the derivative of the map `T`'s door encloses, which is the tangent the plain formula's dual arithmetic computes: a squared frame's value is enclosed by the centred form and its tangent is the derivative of the squaring, so the probe's zero tangent (`BOXFINISH`'s) is not the answer. Where `T` answers `None` the dual answers `None` and squares by the plain formula, as now. The rustdoc on the three defaults that says "a dual or form over an enclosure … squares by the plain formula" changes with it.

**Check the premise per door before building**: that the map each door encloses is the same map the plain formula computes (the squaring of `RigidMotion::squared`; `v/|v|`; the polar factor of a stated frame), and what each door's callers do with `None` (`enclose_rotation` poisons a frame it cannot enclose, inside `RigidMotion::map_scalar` across kinds, which BOXFINISH's open work is reshaping: read `work/boxfinish/log.md`'s tail). If a door's plain tangent is not the derivative of what `T` encloses there, or the dual's `None` is load-bearing, do the doors that are clean and STOP on that one with the measurement. `Sym<T>` over an enclosure is not covered by DL1: change nothing there; say what it does.

## Rows

`sweep`'s `review_copy_out_differential::curved_bodies_with_live_tangents_copy_out_at_dual_interval` holds BOXFINISH's filleted D-rod witness to `Held::Finished` and goes red the day the dual's copy-out equals the plain `Interval` build: move it to equality. Add a `geom-core` row per door: at `Dual<Interval>` the value channel equals `Interval`'s door bit for bit, and the tangent equals the plain formula's dual tangent (and a finite difference of the `f64` squaring, within its error) on a frame whose tangent is not zero.

## Coupled lanes running now

`scalar/pcurve-door-carries` and `scalar/edge-door-folds-into-the-bridge` edit `geom-core/src/real.rs` (`Carries`'s bound), not these doors. BOXFINISH owns `sweep`'s copy-out rows and `geom_core::scalar_map`; its open PRs are 9104 (two doors between scalars) and 9108.
