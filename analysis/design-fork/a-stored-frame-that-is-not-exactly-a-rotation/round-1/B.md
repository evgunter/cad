## For Ev

**Recommendation (likely; sure on the provenance).** At `f64` a stored frame is a rotation, and nothing reads how far its numbers sit from one. The measurement (`Frame::rounding`) and the three terms built on it are deleted, not re-homed. The frame's distance from its rotation is held in one place only: the width of the enclosure made when an `f64` frame is read at `Interval`.

I think this is one answer, not a fork. Both texts you approved say it, and the text that says otherwise was never put to you.

**Terms.**
- A *frame* is a carrier's placement: an origin and three axes (`geom::Frame`, over `RigidMotion`).
- Its *polar factor* is the exact rotation nearest its stored axes.
- A *lever* is the length an axis is multiplied by (a radius, a distance from the origin).
- A *charge* is a bound added to a reading before it is decided.
- `u` is one unit of `f64` roundoff, 1.1e-16.

**Premise check.**
- **The two texts do not conflict; one of them is not yours.** (sure)
  - "A reader that levers a frame charges its measured defect" is cited in the code as "fork 274 decision 1". PR 7323, which wrote it, calls it "the orchestrator's ruling (b′)". That PR was not an `[ev]` PR and has no comment from you.
  - What you approved for fork 274 (PR 7006, "seems good!") is the `[scalars]` sentence: a frame "is held as the claim it is … never as its entries, so no gate reads it back from entries that, at a box scalar, no longer carry it".
  - PR 7323 read "at a box scalar" as leaving `f64` free to read the entries back. `Frame::rounding` does exactly that: it computes the axes' lengths and dot products.
  - "A frame means its polar factor" is yours for the `Interval` read only (fork 295, PR 7131, "yep that's no problem").
- **The defect is rounding, not a discrepancy of the shape.** (likely)
  - Its source is the orthonormaliser's rounding, and it is zero at `Interval`.
  - Its size is a few `u`. Measured on main: at most 11u over 20,000 freshly squared frames (mean 0.9u), and at most 22u over 32 chains of 4,000 composed turns.
  - Errors of the same size and origin sit beside it uncharged: the axis's own direction is a rounded copy of the true axis, and the radius has its own spacing. A certificate that needs this term is not made sound by adding it alone.
- **A constant already bounds it.** (sure on the code, likely that every mint is covered) PR 7323 measured per reader because "composition adds rounding at every turn". Since PR 7349, every composed or moved frame is re-squared once it drifts past `check_rigid`'s margins. In the chains above `check_rigid` refused none of 128,000 frames. That bound is of the admission rule's own order (16u per metre of lever), which is the one statement about rounding.

**The final state.**
- **`f64`.** A reader assumes the axes are exactly orthonormal and reads the axes, nothing else. These go:
  - `Frame::rounding` and `RigidMotion::rounding`. The exact oracle `polar_distance` stays in test support, to test the mints.
  - `CircleSphereHarmonic::frame_error` and its three `with_charge` readers.
  - `frame_defect` and `EnvelopeTerm::Frame`.
  - `Frame::square` and `SquareFrame`'s `width`, which is 1 by the type. Its nine readers read the stored axes. Its doc says it is "kept as the arithmetic its readers' pins were taken on", which `[simple.checks]` does not allow.
- **`Interval`.** Unchanged in meaning: an `f64` frame read there is the enclosure of its polar factor, and a formula that assumes orthonormality, evaluated on that enclosure, encloses the true value. The enclosure is the bound.
- **By construction.** With `rounding` and `square` gone, no reader has a door to the defect, so there is no term to remember. A new reader that wanted one would not compile.
- **It also narrows `Interval` reads.** Measured on a tilted frame lifted to `Interval`:

  | What a reader is handed | Width |
  |---|---|
  | stored axis, seam and third axis | 2u each |
  | `square()`'s axis | 11–12u |
  | `square()`'s seam | 80–82u |
  | `v_ref()`, re-crossed from the other two on every read | 7–8u |

**Worked example** (measured on main; the "can move" figure is my estimate). A 1.6 m circle on a tilted frame passes 1e-10 m outside a 1 mm sphere.
- The frame sits 0.4u and 0.7u from its rotation.
- Today `frame_error` adds 7.5e-13 m to each extreme's bound.
- The near extreme's own rounding bound is 1.8e-15 m.
- The frame's defect can move the near extreme by about 3e-16 m (the defect times the centre distance plus the radius).
- So the charge is about 400 times the reading's own bound and about 2,900 times what it covers. At ε = 1e-12 it is 0.75 ε. With a 50 m circle it is 7.3e-10 m, 0.73 of the default ε, against about 8e-15 m.
- Why: the term bounds the squared residual over `2r` at every angle, including the far side of the circle, and is then added to the near extreme. That is the form "Float rounding" says is re-posed as a distance.
- Under the recommendation both extremes are read as computed; at `Interval` the same formula over the frame's enclosure is the bound.

**What it leaves possible that should not be.** A frame levered by a stored length past the run's rounding reach (about 5,000 km at the default ε, 5 km at 1e-12) is read past the digits its stored form has.
- That is not a frame matter: the radius's own spacing is as large there.
- "Float rounding" already says what happens: the stored form is re-minted (a conic held on its arc).
- The frame charge never covered it.

**Reversible:** yes. Nothing is built, and the oracle stays in test support.

**The alternative, which I do not recommend.** Keep the measured term by calling the defect a real discrepancy between the stored numbers and the ideal circle.
- It makes true: an `f64` envelope covers the literal stored numbers even for a frame composed 256 times at an 87 km radius (PR 7323's row).
- It needs: your sentence on PR 8299 reversed for this term, and the `[scalars]` sentence read by its letter.
- It leaves: a term each reader must remember, the same-size errors beside it uncharged, and the over-charge above.

**Fallback, not a third choice.** If a site is ever shown to need the account inside an `f64` run, it lifts its frame and evaluates at `Interval`. None of the three sites is shown to.

**Ratified text I would change.**
- `[scalars]`, your fork-274 sentence, wording only (needs your sign-off). Proposed ending: "… never as its entries: no reader reads the claim back from them at any scalar. At a box scalar they no longer carry it; at `f64` they carry it to rounding, which nothing reads ([simple.conditioned])."
- `crates/geom-brep/README.md`, the parenthesis "and the chart frame's rounding, `Frame::rounding`". It was written by PR 7323's fix pass and goes with the code.

## For the orchestrator

**Error in the brief.** "That reading is Ev's answer to an earlier fork" is wrong, as above. I found no Ev comment or review on PR 7323 through `gh api`. The fork-log row 274's "Approved" cell describes the `[scalars]` and `[placement.frame]` clarifications only. So this may not need a fork PR at all: the one thing that waits for Ev is the `[scalars]` rewording.

**What I ran.** Two example probes in a detached worktree at `71c5a8a3ed`, with my own target directory; both are removed. Every number marked measured above comes from them.

**Not checked.**
- The figure "about 3e-16 m" in the worked example is my analytic estimate, not measured against exact arithmetic.
- Which verdicts or pins move when the terms go.
- That every non-measured mint (`aimed`, the Rodrigues mints, `squared`) sits inside `check_rigid`'s margins. The 128,000 composed frames did; I did not test the mints singly.
- That check 4's lemma reads soundly on the stored chart once the twin is gone (see below).

**The three doors are not freed by this answer alone.**
- The frame share leaves `with_charge` at `implicit.rs` and `pose.rs` (`sphere_first`), and at the pin helper in `circle_sphere_rows.rs`.
- `pose.rs` `lane_first_as` still builds `Rounded { value, error: noise }` with `noise = lane_noise(noise, A₂)`. The second harmonic's amplitude, a dropped model term, rides `Rounded.error` into `widest_bound` and `weighted_bound` in `circle_roots.rs`.
- That A₂ share is the real non-rounding term on those doors. It is a geometric range of the residual, and wants to be held as one (or dropped where A₂ is decided Zero), not as a rounding bound. It needs its own unit.

**Coupling with Q7 (a rigid motion is never exactly rigid at `f64`).**
- My answer rests on the mint invariant that every stored `f64` frame is within a fixed few `u` of a rotation.
- `measured_frame` keeps that invariant by reading `rounding_charge` margins and choosing keep-bits or re-square. That is itself an `f64` site deciding on a rounding bound.
- Whichever way Q7 goes, the invariant should be stated once, at the mint. Re-squaring every product unconditionally removes the read, but a no-op move then changes last bits, which anything keyed on bit-identical carriers would see. I did not weigh that.

**Defects off the question** (I am read-only; these belong on oneround's slate).
- `Frame::v_ref()` re-crosses `axis × u_ref` on every read while `RigidMotion` stores `v`. The polar factor a frame "means" is of `[u v w]` with the stored `v`, but every `Frame` and `Conic` reader evaluates `[u, w×u, w]`. That is two sources for one axis, and 4 times the width at `Interval`. At `f64` the two were bit-equal on the three squared frames I tried; they will differ on rotation and composed mints.
- `pcurve_cache::orthonormal_chart` builds an "orthonormalised twin" because "the stored chart's need not be one over a box (or at all)". That has been stale since fork 274. The twin, `limb2_twin`'s `square().axis`, and the Frame term look vestigial, and the twin re-squares at `Interval`. I am unsure the lemma needs nothing else from it.
- `circle_sphere_harmonic`'s `frame_error` over-charges the near extreme by about `|e|/r`, as in the worked example. This is moot if the term goes; file it if it stays.
- Rows whose premise is an `f64` rounding account, which go or move to `Interval` under the recommendation:
  - `a_composed_frames_rounding_is_charged_at_a_large_radius`;
  - `a_circles_extremes_on_a_sphere_are_their_enclosure`;
  - the `rounding` rows in `rigid_motion.rs` and `frame.rs`, which become mint tests against `polar_distance`.
- `ssi::certify::frame_direction` (`FRAME_ROUNDING`, a lifted frame direction read back at its midpoint where it is at most 16 ulps wide) is the same family, a frame claim read back from its entries. I did not examine it.
- I found no stored-form rule for a surface whose radius or slant reach passes the rounding reach. `rounding_reach` is read only by the least-turn mint; conics have the arc-held form. If none exists, it is a row in its own right.
- `RigidMotion::rounding`'s and `Frame::rounding`'s docs, `frame_defect`'s doc and `convention.rs`'s `SquareFrame` doc all cite "fork 274 decision 1" for the charging reading. They go with the code.

**Rejected without detail.**
- Storing the frame as a unit quaternion, so that a non-rotation is unrepresentable. The axes readers take are still rounded, so no `f64` reader gains anything, and `[scalars]` names the witness types.
- A typed defect that doors take. This is PR 8299's rejected typed bound in small.
