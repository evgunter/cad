## For Ev

**Recommendation.** At `f64`, a crossing's root is where its `f64` search (or closed form) puts it only when the crossing is steep enough for the run's tolerance. "Float rounding" already has the test, and you approved it: a quantity that is singular at a pose is decided as that pose, and the pose's band reaches as far as the quotient's lever passes the run's *rounding reach*. A root qualifies: its place along the edge is its residual divided by the crossing's sine, which is singular at tangency. Build that test for every crossing. PR 9147 is right for steep crossings. It should merge together with the shallow case, not before it.

**Terms.**
- *Band*: within ε is the same point; beyond Kε is apart. The *headroom* is (K−1)ε.
- *Rounding reach* R: box·(K−1)ε/admission floor. It is the longest lever over which a short `f64` computation's rounding still fits the headroom. At K = 10 it is 5,000 m at ε 1e-12 and 5,000 km at the default ε 1e-9.
- *A root's lever*: L/sin. Here sin is the crossing's angle with the surface. L is the size of the coordinates the residual is computed from: a cylinder's or sphere's radius, a torus's major radius, or a curve's distance from a plane's stored point.
- *Steep / shallow*: the lever is within R / past R.
- *Bracket*: two parameters the search proved lie on opposite sides of the surface. *Reach*: how far along the edge readers must allow the root to lie.

**Premise check.**
1. **The PR reads only half of `[simple.conditioned]`.** The clause says computations are "posed so that it is well-conditioned where its result is decided, and at `f64` its values are then treated as real numbers". The residual (the distance to the surface) is a well-conditioned value. Its zero is not, at a shallow crossing: the root moves by the residual's rounding divided by the sine. The PR applies the second half of the clause without the first. (sure)
2. **Every row of the table is one effect.** Each miss is 0.46 to 0.89 × u·L/sin, with u = 1.1e-16. The miss is fixed in metres. The 1 km cylinder at sin 1e-3 misses by 5.6e-11 m: that is 0.056 band at ε 1e-9 (the PR's own row measures 0.057) and 56 bands at 1e-12. Whether a miss matters is whether L/sin is within R. The review that agreed with the PR measured only steep fixtures (default ε, sin ≥ 1e-3, lever ≤ 2e6 m < 5e6 m). Every miss over one band in the table is shallow. Both measurements stand, and R is the line between them. (sure on the arithmetic; likely on each fixture's L)
3. **Steep misses are harmless; shallow ones are not.** On a steep crossing the miss is at most the headroom, so a reader's "within ε" or "past Kε" stays true of the model. On a shallow one it is not: 56 bands is past Kε, so "on the trim edge" can be read where the model's root is definitely apart. Main refuses there, because its lever reach covered the miss; PR 9147 decides. (likely: this follows from the readers' rule; no body was built)
4. **"Searched" is not the class.** A closed-form root at `f64` carries the same error and has no reach at all. A line crossing a plane is placed at `mid − offset/lead`, and nothing compares the lead against R (by inspection). The class is every root placed at `f64`. Today the conic doors are protected only by rounding charges, which your PR 8299 ruling removes. The rule replacing them (step 1 of the root step on PR 9001, `[ev]`) is this same pose. (likely)
5. **The deleted term was the only steepness measure.** The lever PR 9147 deletes was the only place the ring composite knew how steep a crossing is. It was misused as a reach at every angle, which PR 8145 retired. But the quantity in it, a lower bound on the crossing's sine, is exactly what the pose needs. (sure)

**The final state.** One root step for every crossing, generic over the scalar:
- **The pose comes first.** It compares the root's lever (L, read from above, over a lower bound on the sine across the bracket) against R. R is handed down from where the run's tolerance is held.
- **Steep: PR 9147 as it stands.** The `f64` bracket (two adjacent floats) or the closed-form value is the root. The reach is about zero, the door admits only inside the bracket, and readers read through it.
- **Shallow: the run cannot place the root within the band.** Two coherent states:
  - **A (I lean this way, likely, narrowly): place it with an honest bracket.** Close the bracket on residual signs decided *at the band*, past Kε at each end. By the admission rule alone, a value decided past the band has its true sign. So this bracket holds the model's root at `f64` with nothing charged, and it is about 2Kε/sin long.
    - It is the crossing's enclosure and its reach. The door admits only inside it and re-reads its ends the same way. Readers decide for every candidate or refuse, as they do now.
    - The crossing builds unless a trim edge, a span end or another root lies within that reach.
    - A closed-form root on the shallow side states the same bracket.
    - The walk already has the loop for this: `sign_change`'s straddle path.
  - **B: refuse it as a near-tangency.** The refusal is a window over that same bracket. This matches how the least turn refuses past R and how PR 9001's step 3 refuses.
    - It is simpler, it is the sentence read literally, and closed forms need no reach.
    - But it refuses crossings that the run does locate in a bracket and that nothing nearby depends on.
    - It refuses at the cause, with a clear recourse. Under A, some failures may instead show up later, where another computation of the same point meets this vertex (unsure whether any such second copy exists).
- **Where the shallow side starts.** At ε 1e-9: sin below 2e-7 for a 1 m part, below 2e-4 for 1 km. At ε 1e-12: below 2e-4 for 1 m, below 0.2 for 1 km. At the default ε no ordinary part reaches it.
  - The admission floor is 16 rounding units against a real miss of about one, so the test is about 20 to 35 times cautious. The 1e-4 row (0.73 band) counts as shallow.
- **Worked example.** A 1 km cylinder, a crossing at sin 1e-3, and a trim edge one ε from the stored point.
  - At ε 1e-9 the crossing is steep (lever 1e6 m < R 5e6 m). It reads OnEdge, with the model's root 0.06 band away.
  - At ε 1e-12 it is shallow (lever 1e6 m > R 5e3 m). Under A the reach is about 2e-8 m, so it refuses. Main also refuses; PR 9147 reads OnEdge with the model's root 56 bands off. A trim edge 1e-6 m away is decided.
- **Rejected:**
  - A reach of rounding/sin: tighter, but it is a rounding bound held at `f64`, which PR 8299 excludes.
  - PR 9147 as it stands, plus its P3 wording: that would write the misreading into DL5.2.
- **Tightening the shallow bracket is PR 9001's question.** If you allow a double-double sign there, or an `Interval` read inside an `f64` door, the same tool tightens this bracket for every crossing.
- **Reversible.** B to A is additive: a window becomes a placed root with that window as its reach.

**Ratified text I would change** (both agent-written):
- **"Float rounding" / `[simple.conditioned]`.** The rounding-reach sentence is written for "the least turn's pole" (fork 270). You approved it on PR 6964 with "ok this sounds good!", after asking what the admission floor is.
  - I would state it as what "well-conditioned where its result is decided" means, and name a root's place over its crossing's sine as a case.
  - On PR 8299 it was described to you as the nearest thing to a pad. I read it as the admission rule itself, read as a length. Without it the clause has no test for "well-conditioned".
- **DL5.2** (`crates/geom-core/README.md`), the sentence "within the enclosure of the model's root its search proved", gets a clarification:
  - at `f64`, a sign change read as exact proves that enclosure only for a steep crossing;
  - for a shallow crossing, the enclosure's ends are signs decided at the band (under B: it refuses).
  - Provenance: PR 8145, which you approved "aside from my preexisting unease about raising f64 values to T". A shallow root is the case that unease is about.
- **The PR's P3 row** proposes the opposite wording. It should be replaced, not ratified.

**Merge: not only sequencing.** PR 9147's code is the steep half of this state and stays. But on its own it moves the composite's shallow crossings from refusing to deciding, some wrongly outside the band. The closed P0 on circle × torus (PR 4357) was this defect. It should land together with the pose. (likely)

**Confidence:**
- that the pose is required and already ratified: sure;
- that it is the whole fix at `f64`: likely;
- A over B: likely, narrowly.

## For the orchestrator

- **Measurements to name (I ran nothing):**
  1. The brief's body, built: a 1 km cylinder, ε 1e-12, sin 1e-3, a trim edge one ε off. Run it on PR 9147's head and on main against the exact oracle, to confirm a wrong OnEdge outside the band.
  2. The same u·L/sin check on `half_angle::Bisected` with the conic slack charge removed, on `line_patch::Advance`, and on `spline_face::settle`'s Krawczyk box at `f64`. All are the same class and all unmeasured.
  3. A shallow line × plane (`pose.rs` `plane_line`) with a far plane origin at the default ε, against an oracle. My claim there is by inspection only.
  4. What the pose moves on the `ci` suite at the default ε. I expect nothing.
- **Coordinate with ONEROUND.**
  - Its parked unit `a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol` does the same plumbing this needs: R handed to `curve_face::cross`/`pose` beside the band, with no `Band::rounding_reach`.
  - PR 9001's step 1 is this pose, and its step 3 is option B.
  - Build one root step for both programs, not two. Ev's answers on PR 9001 (decision 1, and the `Interval` read inside an `f64` door) set how tight the shallow bracket is for all doors.
- **Replace the P3 row** `work/scalar/dl5-2s-proved-enclosure-at-f64-is-the-real-number-readings.md`: its conclusion ("settled by `[simple.conditioned]`") is the misreading. In its place:
  - the shallow-side unit, on PR 9147's stack;
  - the DL5.2 and "Float rounding" wording, as an `[ev]` PR.
- **Build notes for the unit:**
  - `Bracket` must record which reading closed it, so the door (`certify.rs`'s `changes_sign`) re-reads its ends the same way.
  - At `Interval` both sides already close on enclosure-proved signs, so state the side reading as a per-scalar method rather than a pose read at every scalar. A dual takes the base scalar's choice; `Sym` has no bracket.
  - In the shallow case `decide_each` returns `Stretch`, so its readers refuse. That is sound.
- **Defects off the question:**
  - Closed-form `plane_line` has no rounding-reach pose (by inspection; file it under the class unit).
  - Near parameter 0 the composite's halving closes on its count, not on adjacent floats: already filed on `scalar/a-legs-section-side-reads-every-candidate`.
  - `Along`'s doc ("at `f64` a float step or a few") holds only for steep crossings.
- **A possible interim, not recommended:** using the session box in place of R is sound with no plumbing, but it makes crossings below sin 1e-3 on 1 m parts shallow at the default ε.
- **Assumptions:**
  - the band's zero is ε and a sign is definite past Kε;
  - the residual chain's rounding is within the admission floor for in-box coordinates (the design's premise);
  - each fixture's L is the carrier's radius;
  - fork 270's approval is as the DESIGN-FORK-LOG row records it (`git log -S` timed out in this checkout).
- **Gaps in the brief:** none of substance. It frames the class as "searched", but closed-form roots are in it too.

