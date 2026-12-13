# Review brief — a dual over an enclosure squares a frame through its base (PR 9137)

**PR** 9137, branch `scalar/a-dual-squares-through-its-base`, base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c`. The FROZEN HEAD is named in your prompt.
**Row** `work/scalar/a-dual-over-an-enclosure-squares-a-frame-by-the-plain-formula-where-its-base-encloses-it.md`.
**Implementer brief** `briefs/a-dual-squares-through-its-base.md` on branch `scalar/briefs`.
**Ratified text** `docs/DUAL-DESIGN.md` DL1: "a `Dual<T>` is the tangent bundle of the `T` build — its value channel IS the plain-`T` run bit-identically". DL3: a dual holds no certificate. The brief carries the orchestrator's ruling: DL1 stands and the code follows it.
**Tier** SINGLE, FULL (claims and style).

## Claims to falsify

1. **The value channel is `Interval`'s door, bit for bit, on every box, not only the tested one.**
   - The dual calls `T::square_frame` on exactly its values: no re-rounding, no reordering of columns, no transposition.
   - A `None` from `T` falls back exactly as before.
   - Probe it on boxes the PR's row does not use: point boxes; a box wide enough that `Interval`'s centred form and the plain evaluation part company on most entries; a near-degenerate pair (reference nearly along the axis); a frame whose columns are permuted.
2. **The tangent is the derivative of the map `Interval`'s door encloses.** The PR claims:
   - `Interval::square_frame` encloses `squared_columns`;
   - `squared_columns` is the same map as the `None` fallback, `RigidMotion::squared` → `squared_about(UnitVec3::squared(w), u)`.

   Check both, including the seam's spelling. ONEROUND's open PR 9006 makes `rigid_motion`'s squaring mints choose between `a × (u × a)` and `u − a(a·u)` by `T::WITNESS`. Say which spelling a `Dual<Interval>` takes now and under 9006, and whether the tangent row would stay right if 9006 lands. The two spellings are equal over the reals, so their derivatives agree in exact arithmetic but not bit for bit.
3. **Nothing changes where the base answers `None`.** At `Dual64` (and any `Dual<f64, D>`) every squared frame is bit-identical to the base. Check the generic tangent type too: a multi-tangent `D` or a nested dual, if the tree has one, takes the same code path and is correct.
4. **The stop on `enclose_rotation` and `enclose_unit` is right.** Their `None` at a dual is load-bearing. `RigidMotion::map_scalar` and `UnitVec3::map_scalar` poison a frame that crosses into `Dual` or `Sym`, which "Crossing scalars" (`linalg/rigid_motion.rs`) states and `no_read_carries_a_frame_into_a_dual_or_a_form` pins. The test of the claim: is there any way to answer them at a dual without a read carrying a frame into a lane, and does the measurement on the row (9 of 9 entries apart, at tangents 0 and 1) reproduce?
5. **The sweep's two filed doors are measured right.**
   - `chosen_point`: the dual answers the whole enclosure where `Interval` answers a point.
   - `meet_readings`: the dual answers `first` where `Interval` answers the intersection.

   Note that BOXFINISH's open PR 9047 deletes `Real::chosen_point`. Say whether the filed row's `chosen_point` half stands on its own or dies with 9047, and whether the row's P1 is earned: does any production path reach either door at `Dual<Interval>` with a result that a reader then compares against the base build?
6. **The copy-out row pins the change.** `sweep`'s `review_copy_out_differential::curved_bodies_with_live_tangents_copy_out_at_dual_interval` now asserts equality. Revert the dual's `square_frame` to the default and confirm the row goes red. Then mutate the tangent alone (zero it) and say which row, if any, goes red, both in `geom-core` and in `sweep`.
7. **Prose.** Check `Real::square_frame`'s rustdoc, the defaults of `enclose_unit` and `enclose_rotation`, `Witness`'s doc and DUAL-DESIGN against the new behaviour. Look for any sentence that still says a dual over an enclosure squares by the plain formula, or that a dual's value channel differs from its base here.

## Context the PR does not carry

- The unit edits two `work/scalar/` row files: it files a new P1 row and adds a dated section to its own row. Rows are the orchestrator's to adjudicate; judge the content (is the measurement true and reproducible), not the status.
- A conflict with another program's open PR is not a finding of this review. A shared hunk that changes meaning is one.
