## For Ev

**Recommendation (likely): past the rounding reach, a crossing refuses, as the least turn already does past its reach (your rule from fork 270).**
- I now drop the band stretch from the final state. Last round I leaned towards keeping it.
- Once the distance is computed locally and the real reach replaces the box, the stretch only saves answers in cases nobody builds: near-tangent crossings on kilometre-size parts, or picometre tolerances.
- At the threshold on a 0.1 m part the stretch is 1 m long, longer than the part, so it refuses there anyway.
- The stretch stays only while today's 1 km box stands in for the reach.
- One principle sentence then covers both the least turn and searched roots. No `Interval`, and nothing in the text is "final".

**The one open question** (one designer disagrees): *must a stored crossing lie within the band of the model's exact crossing, so that `f64` refuses wherever it cannot know that?*
- **Yes** (recommended). You ratified this in PR 8145: the stored number "lies within that enclosure of the true root". The refusals then fall only past the reach, which parts people build never reach.
- **No.** A stored crossing only has to be a point of the curve that reads on the surface, so `f64` always answers.
  - Past the reach that point can sit tens of bands from the exact crossing: 56 bands on the review's 1 km cylinder at ε 1e-12.
  - This option needs no test, but it rewrites PR 8145's claim.
  - With the edge reader it proposes, PR 8145's example of a crossing 500 bands inside a trim edge would read "on the edge" instead of the "inside" you ratified.

## For the orchestrator

### 1. A's argument (to B)

**The 20-band edge** (sine 1e-3, L 0.1 m, ε 1e-9).

*Does every model within ε agree on the edge's side?* No. Moving the surface by ε moves the root up to 1,000 bands, across the edge either way. That holds in exact arithmetic too, so it is not a rounding fact.

*What my design answers.* The lever is 100 m, far inside R (5e6 m), so the crossing is steep and its root is two adjacent floats. f64 misses by about 0.5·u·L/s ≈ 6e-6 of a band. The reader decides the side with that reach and gives the stored model's own side, for example "inside".

PR 8145 ratified that answer for the same geometry. Its body, Answer 1: "Take the face `x ≥ 0` in `z = 0` and an edge of slope 1e-3 with its root 500 zero bands inside. It reads `In`, as a straight edge does."

*Why a rounding test carries this and not the reader:*
- The test does not carry the ε-move, and nothing in the ratified state does.
- Carrying the ε-move as a reach is main's ε÷sine "lever reach". PR 8145 retired it because it refused every aligned crossing. A's argument restates that reach, and PR 8145 already answered it.
- The test carries rounding only: whether f64's reading of the stored model is that model's own reading. `[simple.conditioned]` makes that the premise: "posed so that it is well-conditioned where its result is decided, and at f64 its values are then treated as real numbers".
- A reader handed a bracket that does not hold the root cannot tell that from the bracket.
- DL5.2 does let a reader ask "its question of the model's own description", and that is A's route. PR 8145 weighed it as its Answer 2 and did not take it: "The 500-band example reads `OnEdge` on a spline and `In` on a line, unless every crossing is re-posed."

**Provenance.** The phrase "within the headroom of the stored model's exact root" is not ratified; it is our reading. What is ratified:

- **The standard.** DL5.2's check and claim, from commit `3606d1cebb7` ("[ev] DL5.2: a searched crossing's check encloses the root"), merged by PR 8145 (`933119f5e76`). Ev on 8145: "looks good (aside from my preexisting unease about raising f64 values to T)". The text:
  > "for a number, that it lies within the enclosure of the model's root its search proved" … "this number lies within that enclosure of the true root and reads on, … never that it is the true root" … "what the search chooses is which number stands for the root, not where the root is."

  PR 9134 later re-worded the residual half (Ev: "sounds good").
- **How f64 meets the standard.** `[simple.conditioned]`, commit `4b233bc892d` ("[ev] margin scale … (Ev on 6329)"), merged by PR 6365.
- **The rule for an intrinsic singularity:** "the pose's band also reaches as far as the quotient's lever passes the run's rounding reach R". From commit `f8cc36edf54` ("[ev] the least turn's pole band, sized by its conditioning (fork 270)"), approved on PR 6964 per the fork log.
  - Applying it to roots is 9181's open question, not something ratified.
  - "Headroom" enters only because R is the admission rule read as a length.
- **A's best ratified support, stated fairly.** PR 8145's body, under "What it leaves possible", says: "at `f64` the root is trusted to the last bit of an ill-conditioned form, which is `[simple.conditioned]`'s general bargain". Ev accepted that. But:
  - that concession was for the thin torus, and it names re-posing the form as the remedy;
  - it predates the measured 56-band miss;
  - the sine is the one factor re-posing cannot remove, and the pole clause exists for exactly that kind of factor.

**DL5.2's "every admissible candidate"** means parameters the check admits, not models within ε:
- DL5.2: "Another candidate the same check would admit could have been drawn" (commit `9d521946c3b`, PR 7641, Ev: "ok, this can go ahead").
- PR 8145's Answer 1: "The candidates are the parameters inside the enclosure the search proved."
- At an enclosure scalar, the members are that scalar's own family ("the enclosure its search proved holds every member's root"). They are not surfaces moved by ε.

### 2. To A (only what bears on it)

**The 1e-12 example.** The stored root is at 0, the edge at +20 bands and the exact root at +56 bands, so the exact root lies 36 bands past the edge.
- **With A's reader:** the curve passes over the edge about (56−20) × 1e-3 ≈ 0.04ε off the surface, so the reader says "on the edge". The model says "outside, apart from the edge", since 36ε > Kε.
- **Without the reader:** "inside", the wrong side.
- Neither is the answer PR 8145 ratifies.

**A's reader is a real question, but not this one.** PR 8145 put it out of scope as SPLICE's: "a pierce whose root is inside the trim but whose near-the-face run passes within the band of a trim edge … is SPLICE's stretch-reading question". It can be built there whatever Ev rules on roots, because it is independent of how a root is placed. That covers most of A's concern without changing the standard.

### 3. Prices

**What B's stretch saves over C's refusal, in a case a user would build: nothing in the final state.**
- At the threshold sine L/R the stretch is 2Kε·R/L long, which is 0.1 m²/L at the default ε:
  - on a 0.1 m part it is 1 m, so it refuses anyway;
  - on a 1 km part it is 0.1 mm, but only applies below 0.01°;
  - at ε 1e-12 it is about 1e-7/L m. That saves answers, but only on rows all three of us agree are unnatural.
- In the interim (the box plus world-coordinate L) it saves many answers: crossings below 30° on a part 500 m from the origin, and every crossing on a 1 km structure. So it stays in 9147 until the local distance and R land. C and I agree on this.
- **What the stretch costs:**
  - text: one clause (C's variant, "Past that, only what the band still tells apart is decided …");
  - machinery: the outward search to ends decided past the band, and the slope check. Both are already built in 9147 F1;
  - readers: unchanged. PR 8145's reach channel already carries "the enclosure's length along the edge".
- **What B and C both need:** the pose (L bound, a lower bound on the sine, the slope's term bound) and R threaded to the walk. ONEROUND owns that threading, and other sites need it too.

**A's no-test over both:**
- **It saves:** the pose, the past-R clause, and this site's need for R.
- **Text it costs** (both items need Ev):
  - DL5.2's 8145 claim becomes "which root, not how near", which reverses "not where the root is";
  - the pole clause (fork 270) either gains an exception for roots or is narrowed.
- **Machinery it costs:** with its edge reader, a new reader at every crossing, closed forms included, unless SPLICE's stretch reading already serves. Without that reader, its answers past R are wrong by the 8145 standard, though only in the unnatural rows.

### 4. Position and notes

- **I have changed position since round 4** and now agree with C:
  - refuse past R in the final state;
  - keep the stretch as 9147's interim;
  - compute the distance locally;
  - no `Interval`.
- **Wording.** I adopt C's merged sentence, which puts the least turn and roots under one principle, in place of my round-4 rewrite of "Float rounding". My DL5.2 rewrite and C's say the same thing; either will do.
- **The past-R refusal should be typed like the least turn's.** That means carrying the lever and the reach (`IllConditioned{lever, reach}` → `PastRoundingReach` in `editor-core/src/mate/value.rs`), not a new `Unsettled(Reach)` shape. A reader may match on the refusal kind, which is the program's F1 class of problem.
- **PR 9181's body needs two edits:**
  - "Rejected: refusing a shallow crossing" (quoted from C) was argued under the box and world-coordinate L, so it must be revised;
  - "the designers agree" no longer holds while A disagrees.
- **Unchecked:**
  - That `f8cc36edf54` was approved on PR 6964. The fork log says so, but `--ancestry-path` finds PR 6974 as the first PR merging it.
  - Whether SPLICE's stretch reading (PR 8039) is the edge reader A proposes.
