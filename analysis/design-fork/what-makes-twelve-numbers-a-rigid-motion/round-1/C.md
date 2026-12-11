## For Ev

**Recommendation.** Twelve `f64` numbers are never a rigid motion (only the 24 axis-aligned ones are exactly orthonormal); they *name* one: the rotation nearest their linear part, with the translation as written. Three changes follow, and no `f64` site reads a rounding charge after them.

1. **The door becomes a mint with one decision.** `check_rigid` is replaced by a door that stores the nearest rotation of the stated numbers, never their bits. It decides the input's *stretch* over the session box at the input band, and refuses a mirror by the determinant's sign. (likely)
2. **A product stores the rotation nearest it.** At `f64`, `compose`, `carried_by` and their neighbours apply the same formula to their product, unconditionally. `measured_frame`'s keep / re-square / poison decision goes. (likely)
3. **STEP always builds by `build_axes`,** as DESIGN `[import]` already says of every placement; its two `check_rigid` calls go. (likely)

Terms:
- *Nearest rotation*: the polar factor `R` of the stated linear part `M`. This is what a stored frame already means (this week's neighbouring answer) and what the `Interval` lane already reads (`Real::enclose_rotation`). The formula is `M − ½·M·(MᵀM − I)`: no division, no square root.
- *Stretch*: how far `M` is from `R`, dimensionless; to first order `½(MᵀM − I)`. Its diagonal is a scaled axis, its off-diagonal a shear.
- *Input band*: DESIGN `[tolerance.recourse]`'s ε_input = K·ε, "the least precision a user might care about" when interpreting input.

**Premise check.**
- *The door asks a question with no answer at `f64`.* The brief's own observation shows it: without the charge, every honest rotation refuses. The question that does have an answer is which rotation the numbers name, and whether reading them so moves anything. (sure)
- *The door is a site that charges, not an instance of the admission rule.* It reads a fixed 16 roundoffs whatever the run. The admission rule is a statement about the run's (ε, K). The two agree numerically only at the smallest admissible ε. (sure)
- *No production caller needs the stated bits kept.* (sure, by reading)
  - `geom::Frame`'s constructor from a map is test-only; `topo/transform.rs` and `profile` only mention the door.
  - The viewer asks `Frame::admission_fault`, discards the motion, and squares the map again itself (`display::rigid_of`).
  - STEP's first call is a bit-keeping shortcut around a mint that could always run, added so pins would not move; its second gates a report.
- *`measured_frame` does hold frames near a rotation through a chain,* but it is there mainly so the door's rounding-tight test admits the kernel's own products. Its PR pins the worst margin at 0.99999 of the charge "by construction". (sure)
- *Provenance.* `check_rigid`'s contract is PR 6717, from a fork not sent to you; `measured_frame` is a review fix in PR 7349. Neither PR has a comment from you. Your words on this door are on PR 6589: admitting a nearly orthonormal matrix bit for bit against a metre band "seems like a real problem".

**The door, as a final state.** One function in `geom-core`, at `f64` only, for numbers from outside the kernel.
- It refuses a non-finite entry.
- It decides each stretch entry, levered by the session box, at the input band:
  - within ε_input: read as its rotation;
  - decided apart: `NotRigid`, "it scales an axis" or "it shears";
  - between: refused as undecided, which `RigidMotionError::Undecided` already says.
- It refuses "it mirrors" by the sign of the determinant, which is ±1 once the stretch is within.
- It stores the nearest rotation.

Why the input band and not ε:
- An honest `f64` rotation is up to about 7 roundoffs from a rotation (measured below), which is 8e-13 m at the box edge.
- The admission rule guarantees that K·ε covers 16 roundoffs over the whole box in every admitted run. So honest matrices pass at every admitted (ε, K), and the number that passes them is the run's, not a site's.
- Decided at ε instead, honest matrices land in the band at ε below about 1e-12. That is what PR 6717's review rejected.

What it leaves possible: a matrix whose stretch moves a box point by less than K·ε is read as a rotation (at the defaults, a stretch up to 1e-11). Nothing stored is off by that, because the stored motion is a rotation to rounding. This is the difference from the pre-6717 door you objected to, which kept such a matrix as given.

**Worked example** (ε = 1e-9, K = 10, box 1 km), a turn of 0.3 rad about `z`:
- Typed to 17 digits: stretch about 1e-16, 1e-13 m at the box. Admitted; stored axes may differ from the typed digits in the last place.
- Typed to 12 digits: about 3e-13, 3e-10 m. Admitted as its nearest rotation. Today: refused.
- Typed to 7 digits: about 3e-8, 3e-5 m. Refused `NotRigid`, with today's recourse (full precision, or an axis and an angle).
- First column stretched by 1e-12 (today's test row, which refuses): 1e-9 m. Admitted, stored rigid.
- First column stretched by 1e-10: 1e-7 m. Refused. `(x, −y, z)`: "it mirrors". `diag(2, 1, 1)`: "it scales an axis".

**Products, as a final state.**
- At a point scalar (`f64`, a dual over it), every mint that multiplies a held frame stores the nearest rotation of its product. No measurement and no threshold.
- At an enclosure scalar the product is kept: its enclosure is the bound.
- The type's claim is then closed under its own operations. Measured on a model of the arithmetic: after 10,000 products the stretch is under 1 roundoff; the bare product reads 6,077.
- The poison arm's one real job, catching a non-isometry passed in as a bare matrix, moves into signatures. `reflected_by(&Affine3)` and `UnitVec3::through_isometry(Mat3)` take the reflection or motion type.

Its cost:
- `compose` is no longer `Affine3`'s product bit for bit.
- The formula is not idempotent. Measured: re-applying it moved a last place in 80% of frames, and 21% never settled, wandering within about 4 roundoffs.
- So an arm that is exact must be exact by form, not by re-minting. A factor with no turn (a translation, the identity) or a written turn (entries 0 and ±1) multiplies exactly, and that product is kept as it is. `translated`, `with_origin` and `with_signed_axes` are already such arms. How the general `compose` knows a factor's form (a field its mints set, or separate arms) I am unsure of.

**The other defensible answer for products:** keep the bare product and nothing else.
- For: it is the plainest reading of "treat `f64` as exact". It is exact wherever the arithmetic is, with no forms to track. The points a chain of motions moves drift at the same rate, and nothing re-mints points.
- Against: the stretch grows with chain length without bound and nothing sees it. This week's neighbouring unit pins "every mint within a fixed few roundoffs of a rotation", which is then false of products. `Framed` composes placements to any depth before a body is mapped once.
- I lean to re-minting: a type documented as "cannot be non-rigid" should not drift under its own product. Both are reversible.

**Callers.**
- *STEP.* `build_axes` is what the fields mean. The report `PlacementReMinted` fires where the build's move over the box is not zero at the band, instead of "beyond rounding". Re-importing the kernel's own export may then move a frame's last place; I found no ratified promise against that (`[persistence]`'s bit-exact round trip is documents, which hold no frame).
- *Viewer and editor.* A display map is a `RigidMotion<f64>` end to end. A layout file's numbers enter at the one door. `admission_fault`'s own determinant test and `display::rigid_of` go; `rigid_of` is a second door from twelve numbers that squares whatever it is given and refuses nothing. `placement::Frame` stays as the read-back shape.

**Ratified text.** None of your own words changes.
- `crates/editor-core/ASSEMBLY.md` A6 names `Frame::admission_fault` and `check_rigid` as the one predicate. The page is ratified (#333); that sentence was re-worded by PR 6717 without your comment. It would be re-worded to the door above.
- PR 6717's "bits kept within rounding, no band" conflicts in spirit with your principle (PR 6329, PR 8299). I change the former outright and do not look for a text satisfying both.

## For the orchestrator

**Errors in the brief.**
- "Its callers on main are the doors where numbers arrive from outside the kernel" overstates it:
  - `geom::Frame::admitted` is `cfg(any(test, feature = "test-support"))`;
  - `topo/src/transform.rs` and `topo/src/instance.rs` hold docs and test rows only;
  - `profile/src/lib.rs` is a doc sentence.
  - Production calls are `editor-core` `Frame::admission_fault` (callers: `viewer/src/layout.rs`, `viewer/src/display.rs` `preview_free_move`) and the two in `step-import` `placement_built`.
- `from_linear` routes the Rodrigues mints, `inverse`, `turned` and the least turn through `measured_frame` as well as the products. Under the recommendation those owe nothing: a transpose adds no rounding, and Rodrigues is within a fixed constant by its formula.

**What I assumed.**
- The input band for a native door is a `Band` whose zero edge is K·ε. I did not find a named constructor for it; STEP has `FileCoincidence` for ε_in. If none exists, the door needs one, read through `Tolerance`.
- `Lever::session_box()` is 1000 m (`predicate.rs`), so the arithmetic above uses the box extent, not its corner.

**Claims I could not check.**
- Nothing was compiled or run in the tree. The numbers come from a Python model of the three formulas (Rodrigues, 3×3 product, `M − ½MG`) at `f64`, with the Gram defect read in exact rationals: 4,000 Rodrigues matrices, worst stretch 7.07u, 1.9u after one re-mint; the chain and idempotence figures above. The chain is one sample turn (0.37 rad).
- "Honest matrices pass at every admitted (ε, K)" is arithmetic from `eps_min` and those measurements, not a test.
- Whether any production pin or reader needs a product's bits to equal `Affine3`'s, or needs `spun_onto`'s `u` to be the placed sketch direction bit for bit (its doc says so; `swept::sketch_right_vector`). I did not trace the readers.
- ASSEMBLY A6's sentence before the history graft near 2026-11-01.
- For a mint that turns a frame about an axis it keeps (`spun_onto`, a spin about its own `w`), I assumed the re-mint is the squaring about that axis, in whatever form the cross-product unit lands, so the axis keeps its bits. That unit's branch was not read.

**Considered and dropped.** Storing the turn as a quaternion makes every value a rotation with no re-mint and no drift. It loses "`w` is the caller's axis bit for bit" and the node-for-node expressions the symbolic lanes rely on.

**Off the question; none filed, I am read-only.**
- `UnitVec3::measured` and its doors (`kept_or_squared`, `checked`, `held`, `stated`, `through_isometry`, `half_turned`) make the same keep / square / poison decision on `rounding_charge` and `SQUARING_REACH`, for one direction. They are widely called (16 sites each in `topo/src/transform.rs` and `injective.rs`, 8 each in `step-import/src/build.rs` and `geom-brep/src/intersect.rs`). The same answer probably applies; I did not design it. If the census has no question for it, it needs one.
- `through_isometry` returns the length it divided by, and `topo::transform::map_carrier_stretched` reads it to rescale a line's parameter, its span, its chart image and its pcurve rows. That is a rounding-size number held and combined by a site, which PR 8299's sentence rules out. It belongs with the item above.
- `viewer::display::rigid_of` (also `viewer/src/sketch.rs:2172`, over `map * plane.frame().to_affine()`) flattens motions to `Affine3`, multiplies and re-squares. Belongs with the viewer's doors track.
- `RigidMotion::square_to_rounding` holds a site constant, `2⁻³⁰`, as a debug premise.
- The suites' doors (`admitted_for_a_suite`, `as_given`, `geom::Frame::admitted`) keep stated bits, and at `Interval` admit point boxes that enclose no rotation. `measured_frame`'s enclosure arm carries its charge slack only for them (`[simple.checks]`). Under the recommendation a suite mints at `f64` and lifts by the polar read.
- `editor-core` `Frame::compose` multiplies general affines with nothing holding them rigid. The open P3 rows `chain-turns-projects-a-matrix-that-is-no-rotation-silently` and `the-python-frame-constructors-feed-no-api-that-admits-a-frame` both close naturally if the display map is a `RigidMotion`.
- Tests that flip under the recommendation: sweep `a_frame_within_its_rounding_is_kept_and_one_beyond_it_refuses` (the kept-bits assertion, and the 1e-12 row at the default ε); geom-core `the_f64_door_admits_within_rounding_and_refuses_beyond_it`, `compose_is_the_affine_product_bit_for_bit` and the deep-composition row; step-import's placement row. The mirrored-loft row holds as written.
