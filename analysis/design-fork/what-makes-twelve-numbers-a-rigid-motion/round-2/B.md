## For Ev

**Recommendation as it now stands (likely).** A rotation stays stored as its three axes (nine numbers). Every mint that multiplies frames re-squares its product, at `f64`, by one *polar step*. The polar step is `M − ½·M·(MᵀM − I)`: it moves a nearly orthonormal matrix to within about a roundoff of a rotation. No door turns twelve numbers from outside into a motion, because nothing in production needs one. If a source of matrices ever appears, it gets the door one of the other reports describes, decided at the input band. STEP always builds its placements by `build_axes`, and `PlacementReMinted` goes. Point by point:

1. **What is stored: the columns, not a quaternion.**
   - **Gained:** a stored quaternion makes every value a rotation, with nothing to measure.
   - **Lost:** `w` would no longer be the caller's axis bit for bit, and the symbolic lanes would lose their node-for-node expressions. Exact frames would also have to be special-cased by which arm built them.
   - **Not gained:**
     - The "two curves a rounding apart" problem does not go away. At `f64`, `R(q)` is itself computed with rounding, while `Interval` encloses the exact `R(q)`. That is the same rounding-sized gap that columns re-squared by a polar step have.
     - Under `[simple.conditioned]` ("well conditioned, then exact") that gap is what is treated as exact in either representation, so the quaternion wins nothing there. (likely)

2. **Doors that take twelve numbers: none today.**
   - The production holders of a matrix are the viewer's layout file and gesture (display metadata, "never read by evaluation") and `viewer::display::rigid_of`. `rigid_of` is a second door: it squares whatever map it is given and refuses nothing.
   - In the final state the display frame is a `RigidMotion<f64>` from end to end. Gestures mint it, and `rigid_of` goes. The layout file stores origin, axis and reference, and loading rebuilds them by `build_axes`, so loading is a construction with nothing left to decide.
   - **On the band arithmetic, both readings are right, each for its own band:**
     - Decided at ε, an honest full-precision rotation lands between ε and Kε at the least admitted ε and is refused. It moves a box point about 8e-13 to 1.4e-12 m; at K = 10, ε_min ≈ 2e-13 m.
     - Decided at the input band K·ε (`[tolerance.recourse]`'s ε_input), it passes in every admitted run. The admission rule makes (K−1)·ε at least 16u·box ≈ 1.8e-12 m, which is above the honest figure even at the box's far corner.

     So my first round's objection to a band-levered door is answered for a door decided at the input band. That is the door I would build if a matrix source appears: store the nearest rotation, and refuse a stretch the input band decides apart.
   - I still would not build it now: it has no caller, and adding it later is easy.

3. **What a product does: one polar step, unconditionally, at `f64`.** At an enclosure scalar the product is stored as computed. I measured a model of the `f64` arithmetic, with the defect `MᵀM − I` read exactly, over 3,000-product chains:

   | Product rule | Worst defect after 3,000 products | Re-applying it moves bits |
   |---|---|---|
   | Bare product | 195 u | 0% |
   | Polar step | 1.4 u | 87% |
   | Gram–Schmidt about `w` | 4.8 u | 44% |

   - **Why not the bare product:** its defect grows without bound, and the skin's station carry and `Framed` chain products to any depth.
   - **Exact frames stay exact.** A frame whose entries are only 0 and ±1 satisfies `MᵀM = I` exactly, so the step returns it bit for bit (checked). A product of exact factors is exact, so `compose` needs no way to know a factor's form.
   - **What is lost:** a rounded frame composed with an exact quarter turn moves a last bit. Under `[simple.conditioned]` that is rounding. I found no production reader that compares frame axes by their bits; `[one-way.readings]` exempts that comparison only where no topology depends on it.
   - **Why the polar step over Gram–Schmidt:** it does not change the rotation the frame means (over the reals the polar factor is unchanged), and it gives a tighter bound.
   - **Mints that store without squaring:** Rodrigues, the aim mints, `inverse` (a transpose) and the signed permutations. Each is one formula, so its defect is bounded.

4. **STEP's `PlacementReMinted` report goes.**
   - `build_axes` is what the fields mean (ISO 10303-42), so nothing moves.
   - The report measured the build against the matrix `[ref, axis×ref, axis]`, a reading the reader itself disclaims.
   - The version that fires "where the band decides the move is not zero" still measures against that disclaimed reading. If you want a writer's sloppiness flagged, it should be a diagnostic, not a normalization. (likely)

5. **New text for `ASSEMBLY.md` A6:** "A placement frame is a rigid motion. The display frame is persisted as origin, axis and reference, read as `build_axes` reads them, so a mirror, scale or shear has no spelling."
   - This keeps your substance ("every pose is proper; a mirror is a construction") and enforces it by the type instead of by refusal.
   - The sentences being replaced (the general linear part, and `check_rigid` as the one predicate) are agent text from PRs 5607 and 6717.

**What goes** (all three reports agree): `check_rigid`'s charged test, `charged_margins`, `within_rounding`, the keep / square / poison decision in `measured_frame`, `SQUARING_REACH` for frames, `FrameFault::NotRigid`, the `transform_rigid_*` rows, and `display::rigid_of`.

**Confidence:**
- Columns plus the polar step: likely.
- No door now: likely.
- The band arithmetic: sure, from `eps_min` and the measured defects.
- No reader needs a product's bits: likely (checked by grep only).

## For the orchestrator

**What moved me**
- The input-band door, with its arithmetic. My first report rejected a band-levered door outright. That holds only at the ε band, and I now name the input-band door as the form for any future door.
- `viewer::display::rigid_of` (I had missed it) and the viewer's sketch use of it. They strengthen "the display frame is a `RigidMotion<f64>`".
- The point that the polar step is not idempotent. It is real (87% in my model), but it causes no harm: exact inputs are fixed points of the step, so no form-tracking is needed.

**What did not move me**
- The quaternion. Its central claim, that the two-curves issue "stops existing", fails: `R(q)` at `f64` is a rounded evaluation, which is the same class of gap.
- The door decided at ε. It refuses honest rotations at the least ε.
- The bare product, kept. It drifts about 195 u per 3,000 products, against the admission floor of 16 u.
- Firing `PlacementReMinted` at the band. It reads the wrong meaning of the file's numbers.

**Is my first argument answered?** In part.
- The door rejection is answered, and corrected above.
- "No production caller needs a door" stands. The other reports' production holders are display frames and `rigid_of`, and both disappear once the display frame is a motion.

**Measurement**
- A Python model of the `f64` arithmetic, run with `-I`, with the defect read in exact rationals.
- 5 chains of 3,000 random Rodrigues products per rule, and 2,000 re-application trials.
- The exactness check was on a quarter turn about z.
- The crate was not built.
- My scratch directory under `~/.local/share/cad-work/` is removed, and `/home/user/cad` is untouched.

**Still to check when building**
- That no reader depends on `RigidMotion::compose` equalling `Affine3`'s product bit for bit. Only the test `compose_is_the_affine_product_bit_for_bit` was seen.
- Whether `spun_onto` must keep "`u` is the placed sketch direction bit for bit" (`swept::sketch_right_vector`). If so, that reader should read the frame's own axis, not rely on bit equality.
- That the re-squaring kernel is one function, shared with the cross-product squaring unit in flight.
- That the test door `test_support::rigid` lifts by the polar enclosure instead of a point box. `measured_frame`'s `Exact` slack exists only for that door.

**Off-question, same class:** `UnitVec3::measured` and `through_isometry`, and the stretched line parameter in `topo::transform` (`map_carrier_stretched`). The same treatment applies there: normalise unconditionally at `f64`. That needs its own question.
