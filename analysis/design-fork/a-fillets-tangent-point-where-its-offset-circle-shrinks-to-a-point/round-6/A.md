## For Ev

**Recommendation (likely): the near-tangent crossing gets two answers, one for each side.**
- **Half-turn side** (the fillet sweeps nearly a half turn): its centre's place moves the fillet arc itself. The fillet refuses, with the tangency's band reaching to the rounding reach, as the least turn's pole does.
- **Small-sweep side** (the fillet sweeps nearly nothing): the centre's place moves no point of the loop. Nothing refuses for it. Fit stops reading it and reads how far the loop would move if the fillet ended exactly at the leg's end.
- **The tangent joint:** my recommendation stands, with its condition now stated (end of section 3).

I have moved on the small-sweep side. My round-5 state is silent there, and under it the verdicts measured to change with the frame would still change.

Terms:
- **ρ** is a circular leg's offset radius.
- **P** is the fillet centre: a crossing of the two offset curves, the legs moved by the fillet radius r.
- **θ** is the angle at which those offset curves cross at P. It equals the angle between the fillet's two joint normals, so θ is near 0 on the small-sweep side and near π on the half-turn side.
- **g** is the offset curves' clearance, which the existing gates decide.
- The **rounding reach** is the one `Tolerance` door. It is read, not fitted.

### 1. What moved, and is my round-5 argument answered?
- **My round-5 argument stands on the half-turn side.** There the centre is not a point of the loop. The fillet circle translates with it, and the arc's apex moves by the full slide.
  - Measured by both other reports: 96 to 7,102 ε at the unit's head, and 3,500 ε at g = 3e-11 against 80-digit truth.
  - The exact fillets of two frames' own rounded inputs already differ by 240 to 800 ε, so no re-posing removes this.
- **It is answered on the small-sweep side.** I wrote "the crossing lever moves the shape" as if it held for every crossing. It does not:
  - With the sweep near zero, the drift along the lens runs along both legs. Modelled with 60-digit arithmetic: the centre and joints move up to 28,000 ε between frames while the loop moves 0.03 ε.
  - Measured on the head at ε = 1e-12 (two nested legs, sweep 2e-5 to 6e-5 rad): build against refuse changes with the frame at runs of 100 to 1,000 ε past the joint. Main refused all of these through the deleted gate.
  - My fit reads min(R, |ρ|)·Δθ, which is the centre's displacement, so it carries the slide divided by sin θ. Under my round-5 state those frame-dependent verdicts stand.
- **The "Float rounding" text re-read on `origin/main` settles which side is which.** Its new sentence reads: "A crossing's root's place along its curve … is a quotient of this kind, its residual over its crossing's sine, but a re-posing removes it: what is decided from that place is asked with none of that crossing's sine in it (DL5.2), so the pole's reach does not apply to it."
  - The small-sweep side is exactly that case: the place is a selection, and what is decided from it is re-posed. So it is not banded. That rules out the "band both sides" alternative, on ratified text.
  - The half-turn side is outside that sentence. Its place is consumed by a construction that moves points of the loop, not only by decisions. So the pole's sentence applies: "where what is decided is singular at that pose and no re-posing removes it".
  - The PR should say both sentences apply, each to its own side.
- **PR 8299's sentence** ("a rounding bound is not a value a site holds … evaluated at `Interval`") does not change my answer. The band reads the reach through the one door and decides its margin on its enclosure, as `least_turn` does; no site holds a bound. It does confirm that `LEVER_ULPS` goes.
- **The "Where an iteration stops" bullet** has no bearing: no iteration is involved. It confirms again that a count standing for an error is held nowhere.
- **The proposed admission-floor restatement** (32u of the session box's diagonal) would change only the numbers read through the door, about a factor of 2. Every figure below is at today's reach and is indicative.

### 2. The small-sweep side
- **The difference between the reports' final states is what fit reads there.**
  - Two states, mine included, read the centre's displacement, so fit inherits the crossing's 1/sin θ and changes with the frame.
  - One reads the loop's displacement and does not.
- **I choose the second, on two grounds.**
  - `[intrinsic.epsilon]` asks for a margin that is "a distance at which that does or does not hold": a distance points of the loop move.
  - The new README sentence requires what is decided from a crossing's place to be asked without its sine.
- **The fit's margin:** how far the loop moves if the fillet is made to end exactly at the leg's end.
  - On a run x past the joint of a nested leg, the centre moves about x·|ρ|/R along its own offset curve.
  - Under a quarter turn, the loop moves by that times sin θ. In practice that is the distance of the fillet tangent at the leg's end from the other leg, read directly, with no crossing in it.
  - From a quarter turn up, it is the whole centre displacement, which is the unit's margin. The two agree at θ = π/2.
  - The 60-digit model has the frames agreeing to 0.06 ε on this margin, against 28,000 ε for the unit's.
- **A Zero fit** should emit the fillet tangent at the authored anchor. Its other joint is that fillet's foot on the other carrier, within ε of tangency by the margin itself. This avoids leaving the anchor off the stored circle by ε²R/(2r|ρ|·sin²θ). (likely; unbuilt)
- **Reach** keeps the sign of P's side of the line through the leg's centre and the corner. On the small-sweep side the corner slides with the centre, but the flatness read already refuses sweeps small enough to flip that sign. That is reasoned only; it should be pinned when built.

### 3. My final state on both sides
- **Shared:**
  - The centre is placed by geom-core's `Circles`; on line × arc, by the product form.
  - `LEVER_ULPS`, the least-lever law, its tripwire and `FilletOffsetLeverTooShort` go.
  - ρ is classified once per circular leg, and a ρ within its band refuses.
- **Half-turn side** (θ > π/2, read as the joint normals opposed):
  - Offset curves decided tangent (g within ε): the one centre on the line of the legs' centres, as today.
    - It is well conditioned and the same in any frame.
    - It is the fillet the endorsed largest-tangent radius builds, so it is kept.
    - Its rims carry g/2 each.
  - g in band: escalates, as today.
  - g decided positive: the crossing's conditioning is decided next, as `reach·sin θ − box` on its enclosure, through the one door, in `least_turn`'s shape.
    - Not positive refuses, typed: "the fillet turns so nearly a half turn that its legs do not place it".
    - The recourse names both ways out: the largest radius that fits (which builds), or a radius far enough below it.
    - It joins the corner's envelope entries, because the pair's twin corner may build.
  - Beyond that, the centre is within the headroom of exact in any frame. Fit and joints are as below.
  - The arm is `box` because what rounds is the inputs' own placement. If the door ever computes in coordinates local to the corner, that is the reach question, settled in one place.
- **Small-sweep side and everything between the two sides:** no conditioning decision. The centre and joints are selections. Fit reads the loop's displacement (section 2) and reach reads P's side.
- **Joints everywhere:** P's feet on the carriers, on their carriers to ulps. Their place along the leg is promised to the stretch where fillet and leg agree within ε.
- **Condition, to be stated in the PR:** a place is a selection only if no verdict reads it and its rounding moves no point of the body.
  - The joint passes both tests once fit is pointwise.
  - The centre passes both on the small-sweep side.
  - The centre fails the second on the half-turn side, so it is claimed and banded.
- **Doors:**
  - `arc_fillet_trims` gives the typed refusal and the fit above. It classifies fit only for corner-side candidates, the fix already in the unit.
  - The path doors relay corner entries.
  - The verify layer and `Profile::validate` are unchanged.
  - The `Interval` lane escalates where an enclosure straddles zero.

### 4. Corrected sentence for the newly refused class (replaces "every run it drops lies within ε of the fillet's own circle")
> Newly refused against main:
>
> (1) A fillet whose leg runs on past its joint by too little for its fit to be decided. Fit reads how far the loop would move if the fillet ended exactly at the leg's end. On a nested leg a run x moves the centre by x·|ρ|/R, and the loop by that times sin θ for a fillet under a quarter turn. So the window is K·ε·R/(|ρ|·sin θ) along the leg: 1.4 times wider at a 45° fillet, ten times at 6°. Within ε the fillet ends on the authored anchor, tangent there, and the loop moves by at most ε. Between ε and K·ε it refuses and drops nothing. Such a run can stand up to K²ε²R/(2r|ρ|) off the fillet's circle: 3.78 ε at |ρ| = 1.2·K·ε.
>
> (2) A fillet within asin(box/reach) of a half turn whose offset curves are not decided tangent, because its centre's place moves the fillet arc itself. At today's reach that is within 0.011° at ε = 1e-9 and within 11.5° at 1e-12. Main refused some of these through the deleted gate, built others uniformly (centre within 2.2 ε at ε = 1e-9), and built others differently by frame.
>
> (3) A leg whose ρ is within the band of zero.
>
> Nothing refuses on the small-sweep side for the centre: main refused those bodies through the deleted gate, and they now build wherever fit decides.

### 5. The decision for Ev
The joint sentence already put to you stands. Its companion sentence decides the crossing:

**Selection (recommended):**
- The sentence, beside the pole's sentence in geom-core's "Float rounding": "A place along curves that agree within ε is a selection, and what is decided from it reads how far points of the body would move. A place whose rounding moves points of the body is claimed, and where no re-posing removes its lever its pose's band reaches to the rounding reach (a fillet near a half turn, as the least turn's pole)."
- Makes true:
  - Every fillet whose loop is right builds, except near a half turn.
  - No verdict outside the band changes with the frame, on either side.
- Costs:
  - A new fit margin, unbuilt.
  - A fit window wider by 1/sin θ for fillets under a quarter turn.
  - The half-turn refusal: 11.5° at 1e-12 at today's reach.

**Band both sides:**
- The sentence: "A crossing's place is claimed wherever it is built from; its pose's band reaches to the rounding reach on either side."
- Makes true: one rule, and fit stays as built.
- Costs:
  - Every fillet sweeping under asin(box/reach) also refuses (0.011° at 1e-9, 11.5° at 1e-12), though its loop is right to rounding.
  - It contradicts the README's own crossing-root sentence (DL5.2), which would have to change.
- I recommend against it.

**Shared cost:** the half-turn price at small ε is the box charge, as for `least_turn`. The diagonal restatement moves it by about a factor of 2. Easing it is a question about the reach.

**Confidence:**
- The two sides need the two answers above: likely.
- The pointwise fit: likely in principle, unsure in its details (unbuilt).
- The numbers: indicative, read at today's reach.

## For the orchestrator
- **Nothing run.** Measurements are the other reports' (head `6492acfea621`, main `991ad00ba9`, six frames, ε = 1e-12) and the review's. The small-sweep "loop moves 0.03 ε" and "pointwise fit agrees to 0.06 ε" figures are from a 60-digit model, not the crate. The single figure that would confirm the choice: the pointwise fit margin, prototyped on those 84 rows across six frames.
- **Differences between the reports, resolved:**
  - Two states left fit reading the centre on the small-sweep side. That is now ruled out by the README's DL5.2 sentence, not by preference.
  - On the decided-tangent arm of the half-turn side, one report left the forward question open. I keep the arm: at g = 0 the answer is unique, and it is the endorsed largest-tangent recourse.
- **Open for the builder:**
  - Which side of the line of centres the anchor's fillet lies on.
  - Whether the half-turn refusal aborts the resolve or joins the envelope; near the pose both candidates are in band.
  - The valued radius recourse (linear in the clearance for a lens, quartic in general).
  - Whether line × line carries the same lever through `Line2::meet`.
- **PR text:**
  - Drop the review's "the loop's shape is right" for the half-turn body.
  - Restate "0 verdicts differ between frames" as conditional on both fixes.
  - Correct the tracker row `work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md` on three points: a body exists; main's gate covered it; only the half-turn side moves the loop.
- This file is the only thing written. `/home/user/cad` is untouched.
