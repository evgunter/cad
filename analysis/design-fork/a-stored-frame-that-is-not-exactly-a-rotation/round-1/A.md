## For Ev

**Recommendation (likely).** A stored frame means one rotation, the polar factor `R` of its stored axes, at every scalar. At `f64` its stored axes are read as `R`, with nothing measured or charged. At `Interval` the frame is the enclosure of `R` (already what `Frame::map_scalar` builds), and that enclosure is the bound. These go:
- `RigidMotion::rounding` and `Frame::rounding`;
- `CircleSphereHarmonic::frame_error` and its `with_charge` calls;
- `pcurve_cache::frame_defect` with `EnvelopeTerm::Frame`;
- the pcurve certifier's "orthonormal twin" (`orthonormal_chart`: the stored chart is its own twin);
- `Frame::square` / `SquareFrame`.

"By construction" comes from two things the code already nearly holds:
1. **Every door that makes a `RigidMotion` stores axes within a fixed few rounding units of a rotation.** It is a constructor guarantee, not a reading.
2. **Rounding is accounted at one crossing only**, `f64 → Interval`, where `Real::enclose_rotation` reads the stored axes' actual distance from `R` exactly.

So no reader can forget a term, because no reader has one. This applies your PR 8299 principle as it stands. It changes no DESIGN.md text. It retires one code-doc clause that you never wrote (below).

**Premise check (sure on provenance, likely on the rest).** The brief sets two approved texts against each other: "a reader charges the frame's measured defect" (fork 274 decision 1) and "nothing at `f64` holds a rounding bound" (PR 8299). They are not two rulings.
- What you approved on fork 274 (PR 7006, 2026-11-16, "seems good!") is the `[scalars]` sentence: a claim "is held as the claim it is (a frame as a `RigidMotion` or `UnitVec3`, never as its entries), so no gate reads it back from entries".
- The charge clause ("a reader that levers a frame charges these in place of reading the frame's convention off its entries") was written by the implementer in commit `84e9dd4672` (PR 7323). Nobody commented on it, and it cites the fork as its authority.
- It also cuts against the sentence you did approve. Measuring the Gram defect off the stored entries *is* reading the claim back from its entries, only at a point scalar.

So the conflict is between your principle and agent text, and the principle wins. **Is this a question for you at all?** Barely. The one real choice is option B below. The rest follows from rulings you already made.

**A second premise error, in the code's own text (likely).** `RigidMotion::rounding`'s doc says the defect must be measured because "composition adds rounding at every turn and no constant bounds it". That is false on main. `compose`, `carried_by` and the other product mints go through `measured_frame`, which re-squares a product once it drifts past a rounding charge, "so a chain of compositions does not drift off rigid". The defect is therefore bounded by a constant times machine rounding, whatever the frame's history. A defect of that size is exactly the kind of well-conditioned rounding `[simple.conditioned]` treats as exact.

**What the charge actually measures, and why it buys nothing (likely).**
- It measures how far the stored axes are from *their own* nearest rotation, not how far they are from the rotation the document means. After a mint the two differ by the same few ulps, and no charge sees the second.
- So it guards nothing the contract ("every stored point within ε of the real shape") asks for. A few ulps of a coordinate's size is already inside ε.
- Worked example: a unit circle whose centre is 1 m from a unit sphere's centre. `frame_error ≈ (|e|² + ρ²)·‖GᵀG − I‖/2r ≈ 2·(4·10⁻¹⁶)/2 ≈ 4·10⁻¹⁶ m`. That is the same order as the rounding in the residual's own `lo`/`hi`, which the principle already leaves uncharged. Charging the frame's share and nothing else is incoherent either way.

### The options, as final states

**A. The frame means `R`; `f64` reads it as `R`; nothing measures it.** (recommended, likely)
- *Makes true:*
  - one meaning of a frame at every scalar;
  - one place rounding is accounted (`map_scalar` into `Interval`);
  - the harmonic readers and the pcurve envelope lose a term, and three `running` doors lose the callers that carry it.
- *Also removes `Frame::square`.* It re-squares axes the type already guarantees square, and its own doc says it is "kept as the arithmetic its readers' pins were taken on". That is code kept for tests. At `Interval` it is also wider than the witness, because it widens by dependency.
  - One of its readers decides `COC_SEAM_OFF_AXIS` ("the cone's seam lies along its axis within the tolerance") on `SquareFrame::width`, which is 1 on every `RigidMotion` frame. That refusal can never fire, and it goes too.
- *Leaves possible:* a reader at `f64` that amplifies the few-ulp defect through an ill-conditioned formula (say, dividing by `1 − |u|²`). Under the principle that formula is re-posed. It does not get a charge.
- *Reversible:* yes. The measurement is about 30 lines and could come back.

**B. As A, plus the product mints always re-square instead of keeping or re-squaring on a charge.** (lean towards it, unsure)
- `measured_frame` today decides whether to keep the product's bits or re-square it by comparing the rigidity margins against a rounding charge at `f64`. That is itself an `f64` rounding charge: a decision the principle says nothing at `f64` makes.
- If `compose`, `carried_by` and the other product mints always re-square about the product's `w` (a well-conditioned map near a rotation), the constructor guarantee in A holds with no charge read anywhere. "Every stored frame is one squaring's rounding from a rotation" then becomes a sentence about the mints, not about measurements.
- *Cost to semantics:* exact frames (quarter turns about exact axes) must still come out exact. That holds where `squared_about` of an exact unit `w` and an exact square `u` is exact, which I have not checked for every case.
- This choice is about the mints, not about readers, and can be taken separately from A.

**C. Keep the measured charge, written as a stated exception to the principle.**
- *Makes true:* the status quo, now ratified.
- *Leaves:*
  - two meanings of a frame at `f64` (stored axes for evaluation, `R` minus a measured gap for levering);
  - a term every frame-levering reader must remember (the 80-site problem stays);
  - a measurement that tracks nothing the contract asks for (above).
- Not recommended (likely).

**D. Store frames so that they are a rotation by definition at `f64`, e.g. as a unit quaternion read as `q/|q|`.**
- The meaning becomes exact with no polar factor at all. But every reader still evaluates a rounded matrix, so nothing changes for readers, and `enclose_rotation` already does this job at the crossing.
- Considered and rejected (likely): a representation change with no reader-visible gain.

### Ratified text I would change

None in DESIGN.md. The code docs that cite "fork 274 decision 1" for a charge (on `RigidMotion::rounding`, `Frame::rounding`, `frame_defect`, and the doc on `circle_sphere_harmonic`) are agent text and go with the code. `geom::convention`'s `SquareFrame` doc goes with its type.

**Confidence:**
- recommendation A: likely;
- the provenance of the charge clause: sure;
- "the defect is bounded by a constant on main": likely (read from `measured_frame` and the `compose`/`carried_by` docs, not exercised);
- the pcurve lemma stays sound when applied to the stored chart at `Interval`: likely (by inclusion monotonicity over an enclosure that contains `R`; not checked line by line);
- B: unsure.

## For the orchestrator

**Sources.** I read `origin/main` only and ran nothing. Provenance:
- `git log --all -S'fork 274 decision 1' -- crates` finds `84e9dd4672` (2026-11-22, PR 7323, merge `3f49951b01`). PR 7323 has no comments from `evgunter`.
- On PR 7006, Ev's words are: "i'm not sure quite what this means…", "ah ok. these seem like the right things to do, but also like DESIGN.md should have already prescribed them…", and "seems good!" (on the `[scalars]` / `[placement.frame]` clarifications). On PR 8299: "yes, i want to keep this principle" / "with re-posing is good".
- The fork log has two rows numbered 274 (lines 165 and 452 of `docs/DESIGN-FORK-LOG.md`, dated 11-15 and 11-10). That is a log defect worth a renumber. The brief's row is the 11-15 one.

**What landing A deletes or changes, by name:**
- `geom_core::RigidMotion::rounding` and its tests (around `rigid_motion.rs` 5550–5680);
- `geom::Frame::rounding`;
- `CircleSphereHarmonic::frame_error` and its readers in `implicit.rs` (`circle_residual_extremes`, plus a test near the `frame_error > 0.0` assert), `curve_face/pose.rs` `sphere_first`, and `curve_face/conic_quadric/circle_sphere_rows.rs`;
- in `pcurve_cache.rs`, `frame_defect`, `EnvelopeTerm::Frame` and `orthonormal_chart`, with its call at the certifier and at the `+ frame_defect(surface, v_sup)` sum near the closed-form lemma doc;
- `projected.rs`'s `EnvelopeTerm::Frame`;
- `limb2_twin`'s use of `square()`;
- `Frame::square` / `geom::convention::SquareFrame`, whose readers are in `intersect.rs` (the `ApexFan`, cone×cylinder `COC_SEAM_OFF_AXIS`, and two apex sites), `pair_section/cones.rs`, `pair_section/ruling.rs`, `topo/src/boolean/section_cert.rs`, and `step-import/src/build.rs`.
- The test `crates/geom-brep/tests/pcurve_frame_premise_rows.rs` exists for this term and goes or is rewritten.

**Not checked:**
- whether any frame-levering reader on the 80-site list amplifies the defect through an ill-conditioned formula, which would make it a re-posing site rather than a deletion;
- whether `squared_about` keeps exact frames exact (B's premise);
- whether the pcurve lemma's `Interval` evaluation reads frame entries only monotonically.

**Adjacent sites in the same family (not checked in depth):**
- the pcurve lemma's "Sense drift" term `||sense| − 1|` (`pcurve_cache.rs`, the closed-form lemma doc) looks like the same shape: a stored unit quantity charged for its rounding off unit;
- `RigidMotion::check_rigid` and `measured_frame` both compare margins against rounding charges at `f64`. `check_rigid` is arguably the admission door `[simple.conditioned]` allows. `measured_frame` is option B.

**Errors in the brief:**
- It presents fork 274 decision 1 as Ev's text. The charge clause is not Ev's text: Ev ratified holding the witness.
- It suggests a frame's defect is unbounded by history. `measured_frame` bounds it on main, and `RigidMotion::rounding`'s doc contradicts `compose`'s doc on this. That contradiction is a code-doc defect to fix whatever is chosen.
