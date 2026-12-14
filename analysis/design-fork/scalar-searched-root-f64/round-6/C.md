## For Ev

1. **Not contrasted.** PR 8145 weighed the reader half of today's "no" (re-pose the trim reader; or make the run near the face the one object), but only beside the old wide reach, not beside two adjacent floats. It also took the root to be free at `f64`: it accepted that "at `f64` the root is trusted to the last bit of an ill-conditioned form". That keeping the claim costs a steepness test in every door that places a root was found only by PR 9147's review (56 bands).
2. **"No" is simpler in the long run, and this changes my answer.** With the reader, "yes" is exactly "no" plus a test in every door that places a root (closed forms included, each reading a size L, a bound on the sine, and R), a tier past the reach, and one more ratified sentence. Those act only past the reach, which models people build do not reach once the distance is computed locally; on those models both answers store the same numbers. "No" also meets your pole clause's own condition: it is for what "no re-posing removes", and asking the curve against the edge removes the sine.
- **What "no" costs:** DL5.2 says an `f64` root names which root, not how near; 8145's root 500 bands inside a trim edge reads "meets the face on that edge" instead of "inside"; the trim reader must be wired for crossings, and PR 9147's guard stays until it is.

**If a split remains:** at `f64`, does a stored root claim its place along the curve, or only which root it is?
- **Its place:** a test guards it, and a crossing past the reach refuses.
- **Only which root:** no test, and a reader asks the curve against an edge within the band.

## For the orchestrator

**1. F1: confirmed, with two corrections** (8145's body via `gh api`).
- **Confirmed:** Ev's comment and the "last resort" note; the four answers weighed; "If you do not, … re-posed as an edge × edge meeting instead"; Answer 2's three grounds.
- **Correction 1: a miss was known, though not its law.**
  - Designer A's premise check: "main's rebuilt walk stands 12 zero bands from the metred residual's root" (thin torus); the case list: "about 12 on the rebuilt walk, up to 244 on the old one".
  - The body accepted that gap as the form's conditioning: "the kernel's own frontier", and "trusted to the last bit of an ill-conditioned form, which is `[simple.conditioned]`'s general bargain".
  - What was not known is that the gap is u·L ÷ sine in general, growing with L/s, and that it comes from the residual's own rounding and not only from a lossy form.
  - PR 8161's reviews (2026-12-04, recorded on the P1 row `a-spline-crossing-on-a-trim-edge-within-its-reach-refuses`) measured the walk's bracket 12 and 3.3 bands from the `f64` residual's root.
- **Correction 2: alternative C is today's "no" in shape.**
  - C is "the run near the face the one object for every crossing, closed form included, with the stored parameter only a representative".
  - It lost on: "a body still needs one determined place to split at and a tangent at a dual, so the root and its enclosure are needed anyway."
  - Today's "no" keeps the stored number to split at and its tangent, so the first half of that ground falls. The second half ("its enclosure") assumed the `f64` bracket is the enclosure, which is the claim now in question.
  - So: considered in shape, not contrasted against the cost now known.

**Answer 2's three grounds, against today's "no":**
- **"Searched and closed form read differently unless every crossing is re-posed."** Falls: "no" re-poses every crossing alike. (sure)
- **"No run on a cone or a spline face."** `run_on` still covers only plane, sphere, cylinder and ring torus; `carrier_distance::reach` gives `None` for cone, spindle, NURBS and Approx (main `807d2b9d995`).
  - The ground holds if the reader is SPLICE's stretch reading.
  - It falls if the reader is the boundary pass's curve × edge meeting (`curve_pair::meet`, every carrier pair), with the walk's monotone piece vouching that the curve between that meeting and the root stays in band. (likely; unbuilt)
- **"The thin torus's stretch is a millimetre."** That was a cost of the stretch as the reach. Under "no" the reach stays adjacent floats, and the reader fires only where an edge actually comes within the band. Falls as stated. (likely)

**2. Mechanisms in the long run.**

**"Yes":**
- **Every door that places a root** reads L from above, a lower bound on the sine, and R through `Tol`. Those doors are:
  - the composite walk, `spline_face` `settle`, the conic bisection, the line × chart cell, the foot (9203) and the conic walk (9001);
  - for consistency, the closed-form crossings too (`pose.rs` `plane_line` has the same u·L ÷ sine exposure).
- **Two tiers:** steep (adjacent floats, or the closed form read as reals), and past R (a refusal typed like the least turn's, or the stretch).
- **Readers, unchanged:** `contain::placed_within_reach`, the end rule, the roots-apart chord. **Text:** the pole clause restated to cover roots, plus a DL5.2 clause. **Optional:** the curve-against-edge reader, if SPLICE's in-band pass is ever closed.

**"No":**
- **Doors:** adjacent floats or the closed form, with no root-place test and no R at the root step. `slope_lever` stays, because "which root" rests on the monotone verdict.
- **Readers:** one principle (ask the feature against the band, never the root's place against the feature) at three sites (point 4).
- **Text:** DL5.2 reads "which root, not how near" at `f64`, plus one principle sentence. `[verdicts]` ("amplified by a vanishing quantity … re-posed, never covered by K") and the pole clause stay as they are, since the reader is the re-posing both ask for.
- **Interim:** 9147's guard (the pose against the box, the stretch past it) until the trim wiring and the steep-path end run land.

**Directly.** If the reader is built under both, "yes" is "no" plus the test in every door that places a root, the tier past R, R threaded to those doors, and one more sentence.

What the root's side does under "yes" that the reader does not, all of it past R only:
- It keeps independently computed copies of one root agreeing, or refusing: 8145's "leaf against witness", and DL5.2's "two solved corners agreeing". Under "no", that reading must be re-posed too, as the run between the corners read against the band (unchecked).
- It reads an in-band pass as the stored model's side.

**3. Without the reader, under "yes".**
- **The case:** default ε, a crossing at sine 0.01 (0.6°) whose root lands 50 bands inside a trim edge. The curve passes 0.5ε from the edge. Imported data toleranced near 1e-7 makes this.
- **What the user sees:** "inside". The body builds, and the curve passes within the band of the trim edge with no vertex there.
- **By 8145's standard:** not wrong (it is 8145's own 500-band example) and not a refusal. It is a latent band inconsistency, closed forms included, which SPLICE has carried since 8145 ("SPLICE's to open").
- **Would it be built under "yes"?** Nothing in the root question forces it. The P1 row names this re-posing, but its motivating refusal (every crossing on a trim edge refuses) went with 8145 and 9147. I would expect it only when a model, or a validity check, hits the in-band pass.
- Whether CONTACT's edge-on-face census already flags such a pass is unchecked. So "I would build it either way" is my preference, not a fact of "yes". The answer to Ev's question 2 holds either way: without the reader, "yes" is the test plus the tier plus a gap, against "no"'s reader and no gap.

**4. Under "no", one principle at three sites.** Line references are from the orchestrator's facts at `1b831db5cf4`.
- **Trim edges: new wiring.** Ask whether the curve comes within the band of the trim edge near the crossing.
  - Exists: `curve_pair::meet` for every carrier pair; the boundary pass calls it (`curve_face.rs:314-341`), wired only into SPLICE's stretch reading (`stretch_reading.rs:232-276`).
  - New: wiring it for strict crossings at `face_reading.rs:324-372`, ahead of `contain::placed_within_reach`, and at `reduce.rs`'s spline interior arm.
- **Span ends: extend what exists.**
  - `near_end` reads the end's point against the band first. But its test absorbs a root only within ε of arc (`walk.rs:1246-1249`).
  - The ε ÷ sine case lives only on the shallow path (`Closing::Joined`, and the end rule's run in `span.rs:840-851`).
  - New: that run applied on the steep path too, so an end reading ON absorbs a crossing in its in-band run.
- **Two close roots: existing for the composite.**
  - The walk splits at the slope's sign changes and reads each piece's end against the band; an in-band end is a tangency window (`Reading::refused`). Closed forms decide it by their tangent pose.
  - Possibly new: the roots-apart chord in `cross.rs` reads stored places. Under "no" it should read the piece end between the two roots instead. (unsure)
- **"Two solved corners agreeing"** belongs to the same principle (point 2). Owed, unchecked.

**5. What a user sees differently** on models people build, which after the local re-pose all lie within R:
- The stored numbers are identical.
- The one difference is the in-band pass of point 3: "yes" without the reader reads "inside" and leaves the edge pass unmet; "no" reads a meeting on the edge.
- Past R, in the unnatural rows only: "yes" refuses, and "no" answers on the band's terms.
- So nothing differs on built models except where "no" gives the band's answer. Simplicity decides, for "no".

**6. Position.**
- I move to "no" in the long run. I split now from B, who moved to "yes" with a refusal past R in round 5. B and I crossed: I had moved to B's round-4 stretch.
- My round-5 reasons for "yes" do not survive Ev's two questions:
  - "Ev ratified it": 8145 did not weigh this trade, and it accepted `f64`'s ill-conditioned root as the general bargain.
  - "Nothing new to build": an interim advantage only; in the long run "yes" is "no" plus the test and the tier.
- **Order of work:** wire the trim reader for strict crossings; apply the end run on the steep path; then take out 9147's pose and stretch. File "two solved corners" and the roots-apart chord as owed by the principle.
- **To check before this goes to Ev:** whether the walk's monotone piece really vouches the run between a curve × edge meeting and the root (ground 2's fall depends on it); the roots-apart chord; CONTACT's census on an in-band pass.
