## For Ev

**State (likely); two of three analyses hold it, and the third differs only on step 3's first build.** Every crossing that places a root at `f64` takes one root step:
1. **Pose first.** The crossing's lever, L ÷ sine, is decided against the run's rounding reach R before its root is read as a real number. L is the size of the numbers the surface's distance is formed from. R is the admission rule read as a length: about 5 km at ε 1e-12 and 5,000 km at the default ε.
2. **Steep (lever inside R):** PR 9147's bracket of two adjacent floats.
3. **Shallow (lever past R):** the root is still stored, inside a bracket whose two ends read definitely past the band (beyond Kε) on opposite sides of the surface. The bracket is about 2Kε ÷ sine long and is the reach. Readers answer for all of it or refuse, as they already do.

**The one split.** One analysis would prove step 3's ends at `Interval` from the first build. That bracket is far shorter, roughly rounding ÷ sine, so fewer crossings near a boundary refuse. Readers, door and stored data are the same either way, so the code difference is sequencing. The permission is not: an `Interval` read at one point inside an `f64` run, made to account for rounding, is what PR 9001 already asks you. I would land the band bracket first because it needs no ruling, and take the `Interval` tightening with your answer to PR 9001.

**Sentences for you to approve.**
- **"Float rounding", after the least turn's pole (applies text you ratified on PR 6964):** "A root's place is such a quotient, its residual over its crossing's sine: a crossing is posed transversal at the rounding reach, on the lever of the numbers its residual is formed from over a lower bound on its sine, before its root is read as a real number; past the reach, the root is held in a bracket whose ends are residual signs decided past the band."
- **DL5.2, after "the enclosure of the model's root its search proved":** "At `f64` a sign change read as real numbers is that enclosure only where its crossing is posed transversal at the rounding reach."
- **The split, as you would rule it (with PR 9001):** append to the first sentence either nothing, or "…or, tighter, signs proved at `Interval` from the stored numbers, with the residual's slope over the bracket."

**Told, per your PR 7140 condition.** Against main, what newly refuses is a shallow crossing with a trim edge, span end or other root lying between main's old reach (ε ÷ sine) and this bracket (2Kε ÷ sine). Nothing reads wrong. Until the run's tolerance is threaded to the walk, "shallow" is judged against the 1 km session box instead of R. That is sound and wider: parts far from the origin keep main's trim-edge refusals for now.

**Confidence.** The pose: sure. Placing rather than refusing: likely. The band bracket holds the root: likely. It rests on the same premise as every band verdict on that distance, which is ONEROUND's open question of what the admission floor covers.

## For the orchestrator

**1. The band bracket on a long chain: C's argument holds, and I withdraw my chain-count factor.**
- The premise is shared. The door's ON check, the pose and the steep bracket all assume the residual's rounding fits the floor scaled by L. So B's objection falls on the steep side equally: an adjacent-float bracket is within the headroom only if rounding ÷ sine is. It is not an objection to the band bracket; it is the fork `what-the-admission-floor-covers`.
- My factor (chain units ÷ 16) is an estimate of rounding held at a site. Under a strict reading of PR 8299 it is excluded, and it would also pre-empt that fork here. Under `[simple.conditioned]` the cure for a chain that exceeds the floor is re-posing, not counting.
- B's round-2 suggestion is that re-posing and I support it as a follow-on: form the residual in the surface's chart frame, where the form rows already are, with the door's re-read moved with it. L then drops the two world-origin terms, and a part far from the origin stops being shallow.
- The exposure is narrow. The ends are read past Kε with (K − 1)ε of headroom. The pads lane's measured 1.24–2.8× over the floor bites only within about 3× of the least admissible ε, at the box diagonal.
- Until that fork is ruled, L is C's definition: the control hull's far distance from the world origin, plus the norm of the surface's origin, plus its radii, with no factor.

**2. `Interval` now or later: sequencing in the code, a ruling in the text.**
- It is not needed for soundness, given the shared premise.
- B's "it is Ev's own rule" is a fair reading of PR 6329, but Ev has an open question on exactly this (PR 9001, "told, not asked", unanswered). 9147 should not answer it by landing.
- If it is built, B's addition is right: prove the slope's sign over the bracket at `Interval` as well. A sign change alone shows an odd count of roots, not one.

**3. The interim for 9147: the pose against the session box, with the band bracket on the shallow side.** Why I hold it to be ratified text applied:
- The pose is PR 6964's sentence.
- The box stands in for R by the admission rule (R is at least the box for every admitted run).
- A bracket with proved ends, a reach equal to its length, and "every candidate or refuse" is DL5.2 as PR 8145 ruled it. At `f64` past the reach, "proved" can only mean decided at the band (`[verdicts]`).
- Placing rather than refusing keeps what main does. The only change against main is the reported ring between ε ÷ sine and 2Kε ÷ sine.
- I would not use main's lever reach as the interim. PR 8145 ruled the lever term deleted, so keeping it on one side partly un-applies a ruling. It also stops at ε ÷ sine, which covers the rounding miss only by measurement, where the band bracket covers it by a decided sign.
- If the orchestrator judges the placing clause a new decision, the sentence above goes on 9147 as its `[ev]` question, and main's reach is the fallback. That is B's fallback, and I do not object to it as a stopgap.

**4. Things to carry into the unit.**
- The walk closes the shallow bracket on the residual, never on the torus form.
- `Bracket` records which reading closed it, so `certify.rs` re-reads its ends the same way.
- A shallow bracket makes `decide_each` return `Stretch`; `decide_every` still answers.
- Before 9147 lands, measure whether `spline_composite_slope` can be misread at `f64` past R. If it can, it owes its own pose under every answer.
- For the PR 7140 report, measure what the box interim sends to the shallow side on the suite at ε 1e-9 and 1e-12, and what it newly refuses against main.
- Threading R is its own unit, cut from ONEROUND's WIP and independent of PR 9001. It turns the box into R and is a gain, not a fix. PR 9160's reach read off a band is the CONIC and ONEROUND orchestrators' to settle and does not change this answer.

**Not verified.** The pads lane's 1.24–2.8× figure and the fork `what-the-admission-floor-covers` are taken from C's report; I did not read the rows. I also did not read `spline_face.rs` for how it uses `Interval` at `f64`: B and C now describe it differently, and nothing above rests on it.
