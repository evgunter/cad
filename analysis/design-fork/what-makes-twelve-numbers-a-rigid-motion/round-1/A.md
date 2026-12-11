## For Ev

**Recommendation (likely).** The question can't be answered well while a rotation is stored as nine numbers. Nine `f64` numbers cannot satisfy the six orthonormality equations, so "these columns are a rotation" is never exactly true of what is stored. Today two things make up for that:
- **The `f64` door** (`check_rigid`, which admits a raw matrix from outside the kernel) measures each rigidity margin against a rounding charge. A *margin* is a column's squared length less 1, a dot product between columns, or det − 1. A *charge* is a computed bound on rounding.
- **`measured_frame`**, which sits behind every mint that multiplies motions, measures each product the same way.

I recommend storing a rotation in a form that has no equations to satisfy. Then "this is a rotation" is true of the stored numbers read as reals, and nothing measures it.

**Option B, recommended.** `RigidMotion` stores an origin and an **unnormalised quaternion** `q`: four numbers, any nonzero one of which is exactly one rotation, `R(q)`. That matrix is a rational formula in `q`, divided by `|q|²`.
- Quarter and half turns about the axes, and all 24 rotations of the cube, have small whole-number `q`, so their matrices come out as exact 0 and ±1.
- `u`, `v` and `w` are the columns of `R(q)`, worked out from `q`. They can be cached at the mint, as a derived value that is never mutated.
- **`compose`** is the quaternion product, then a rescale of `q` by an exact power of two so a long chain cannot overflow. The product of two rotations is a rotation by type, so there is nothing to measure, square or poison.
- **`inverse`** is the conjugate.
- **Every mint** forms `q` directly:
  - `aimed` as `(1 + c, −b, a, 0)`, the divisor it already uses;
  - an axis and angle by the arm `(1 + cos θ, sin θ·a)` or `(sin θ, (1 − cos θ)·a)`, whichever is well away from zero. That choice is a selection between two formulas, as `aimed` already makes one;
  - the column-built mints (an aim with a reference, the squaring mints) by converting columns to a quaternion with the branch on the largest diagonal term (Shepperd's method).
- **What it makes true:**
  - A mirror, a shear or a scale cannot be represented. Only `q = 0` is invalid, and only overflow or a non-finite input reaches it.
  - The `f64` reading and the `Interval` reading are one formula evaluated at two scalars, as for every other carrier. Today the `Interval` lane encloses the *polar factor* of the stored columns, while the `f64` lane sums the columns as stored, and those are two curves a rounding of their size apart. The open issue `a-stored-frame-reads-as-two-curves-a-rounding-of-the-size-apart` measures them as more than ε apart at ε = 1e-9 from about 3 km, and at every size at ε = 1e-12. That issue stops existing; it is not just patched. (The *polar factor* is the rotation nearest a matrix.)
  - `Real::enclose_rotation` goes, and so does tier 3 check 1's reading of a frame's unit-ness.
- **What it costs in the final state** (unsure, not measured):
  - a dozen operations per frame read, unless the matrix is cached;
  - possibly wider `Interval` frames from a wide `q`, because of the quadratic form's dependency;
  - `w` is no longer the given aim bit for bit. Under the run's rounding rule ("well conditioned, then exact", below) that is no loss.
- Reversing it would be a representation change of the same size.

**Option A, defensible.** Keep the columns. Every mint at a point scalar ends in a construction that leaves its frame within a fixed few roundings of a rotation, whatever its input:
- `compose`, `carried_by` and `spun_onto` always square their product about its `w` (Gram–Schmidt), instead of only when a charge is exceeded. That is exact on frames whose columns are 0 and ±1.
- At `Interval` the product of enclosures is kept as it is. That branch is on the scalar's kind, not on any measured value.
- Nothing measures, so `charged_margins`, `within_rounding` and the √ε poison arm go.

A is much smaller and consistent with this week's agreed reading: a stored frame means the polar factor of its columns. But it leaves the stored numbers and their meaning a rounding apart, so the two-curves class above survives. It is a patch of the representation, not a cure.

**Under either option, the `f64` door** (sure that today's door is the wrong shape; likely on the replacement). A matrix from outside the kernel asks a real question: did the writer mean this rotation, or a scale or shear? That is a question about distances, so ask it the way every other one is asked:
- decide the margins against the run's band, levered by the session box, so a matrix is admitted only if reading it as its rotation moves no in-box point beyond ε;
- refuse a determinant that is not positive;
- refuse loudly where the band cannot decide;
- store the minted rotation (B: its `q`; A: it squared), never the twelve numbers.

This is the answer two designers agreed on for fork 256, prompted by your PR 6589 comment that admitting a near-orthonormal matrix bit for bit "seems like a real problem". Fork 258 then replaced it with "within rounding, bits kept, no band" without going to you.

**Premise check.**
- **Is `check_rigid` an instance of the admission rule?** No (sure). The admission rule compares (ε, K) with a constant once per run, and that is what lets every site ignore rounding. `check_rigid` instead holds a rounding bound per margin at `f64` and decides on it, which is exactly what PR 8299's sentence rules out.
- **What the charge really bounds.** It bounds how far an honest *producer* leaves its frame from a rotation (the 0.47, 0.81 ratios measured in its doc). That is a guarantee of the mint, measured at the consumer. It is not this computation's rounding.
- **Does the agreed polar-factor reading rest on `measured_frame`?** The brief says it does (likely). It rests on every mint staying within a constant of a rotation, and `measured_frame` provides that by measuring. Option A provides it by construction, and option B makes it unnecessary.
- **The door's real production callers are fewer than its docs suggest** (sure):
  - STEP's placements, where `build_axes` *is* the meaning (ISO 10303-42), so the door is used only to keep bits;
  - the viewer's layout and gesture frames (`placement::Frame::admission_fault`), which are display frames.

  Every other caller is a test. Under either option STEP always builds by `build_axes` and reports a move only where the band decides that the reference was not perpendicular to its axis. The library or layout matrix door is the one that stays.

**Ratified text I would change.**
- `check_rigid`'s contract ("within rounding … no band … nothing re-minted") and `measured_frame` (PR 7349, 2026-11-23) are agent-written, with no ruling from you (sure: fork log rows 256 and 258).
- `editor-core/ASSEMBLY.md` A6 and `placement.rs` ("a general linear part, so an improper map stays representable and refusable"): under B, a layout can store `q` and an origin, and an improper frame becomes unrepresentable instead of refused.
- The README rule this applies: crates/geom-core/README.md, "Float rounding", which states DESIGN `[simple.conditioned]`: "Well conditioned, then exact", where at `f64` values are treated as real numbers and nothing charges rounding. That rule stays as written; both options apply it, and B applies it to frames literally.

**Confidence.**
- That the issue is the overdetermined representation: likely.
- B over A: likely on semantics, unsure on its `Interval` width and per-read cost.
- That the door should decide on the box-levered band: likely.

## For the orchestrator

- **Provenance checked.**
  - `check_rigid`'s current contract is from `0b52e6ad6d` (PR 6717, fork 258, "not to Ev").
  - `measured_frame` is from `8da785e16c` (PR 7349, a review-time rule change, `0f379f4d10`).
  - Your own words on PR 6589 are the only ruling. The decision text that follows them there ("re-minted at its door, levered by the session box") was an agent's reply.
- **Not measured (B's risks):**
  - `Interval` width of `R(q)` against today's column enclosures;
  - per-read cost, and whether a cached matrix is needed;
  - whether any reader depends on `w` being the given aim bit for bit (coaxiality by stored bits, `[one-way.readings]`' exemption for "identity of stored bits").

  A lane should probe all three before B is built. If B is rejected, A is the fallback, and it fits `oneround/frame-rotation` as it stands.
- **Same class, off the question:**
  - `UnitVec3::through_isometry` measures a direction's image against a charge, with `SQUARING_REACH` as a √ε poison arm, and accepts any `Mat3`. It is the same overdetermined pattern (three numbers, one equation). The line's parameter stretch in `topo/src/transform.rs` follows from it.
  - `RigidMotion::reflected_by` takes a raw `Affine3` and relies on `measured_frame` to poison a map that is not an isometry. It should take a reflection type, which needs a geom-core home for `topo::Reflection`'s data.
  - `RigidMotion::square_to_rounding` holds a `2⁻³⁰` charge at an assertion.
  - The suites' door `test_support::rigid` admits point boxes of rounded frames (`as_given`). That is the only reason `measured_frame`'s `Exact` arm checks anything; it should lift by the polar enclosure, or under B build `q`.

  None of these is filed. They belong with the rounding-charge removal track.
- **Fixture rows that pin today's rule:** `sweep/tests/a_frame_within_its_rounding_is_kept_and_one_beyond_it_refuses.rs` and `topo/src/transform.rs`'s `a_brick_moved_by_a_motion_off_rigid_keeps_its_frames_and_its_ends`. They would be rewritten under either option.
- `origin/main` was read at `863b3823a0`. `git fetch` failed to lock the ref, so this is the local copy. No worktree was made.
