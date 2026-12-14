## For Ev

**Recommendation (likely).** I still split from the other two on one thing, and it is one question:

**Must a root stored at `f64` lie within the band, along its curve, of the exact root? Or is it enough that it is on the curve and on the surface within the band, with a reader that needs a side of a trim edge asking the curve against that edge?**
- **"Along the curve, within the band":** a steepness test is then forced in every door that places a root. Past the test, the crossing either refuses (one analysis) or is held in the stretch where the curve is within the band of the surface (the other). At the true threshold both touch only unnatural cases, so I would take the refusal: it is the smaller of the two.
- **"On the curve and on the surface":** no test, one bracket and no new mechanism in the doors. The trim reader asks its question of the curve and the edge, which has no sine in it. Until that reader exists, PR 9147 keeps the guard it has already built, so nothing is silently wrong in the meantime.

I lean to the second. The first promise cannot be kept even in exact arithmetic: moving the surface by ε, which the band calls the same model, moves the root ε ÷ sine. DL5.2 already names the second route: a reader "asks its question of the model's own description, the proposal only saying where to look".

I concede one thing from the other two. Without the re-posed reader, the no-test state can give an answer the exact model contradicts, in the cases all three of us call unnatural. A fail-loud kernel should not do that, so the no-test state is only acceptable together with that reader.

## For the orchestrator

**Point 2, addressed to me.** The example: ε 1e-12, a 1 km cylinder at sine 1e-3, a trim edge 20 bands along the curve from the stored root, and the exact root 56 bands from the stored one.

*Under my reader.*
- Where the curve passes the edge it is 20ε × 1e-3 = 0.02ε off the surface. The edge lies on the surface, so the curve is within the band of the edge.
- The answer is "meets the face on that edge". It is true of the stored model: the curve does come within 0.02ε of the edge.
- The exact root's own answer ("inside, 36 bands off" or "outside, 36 bands off", depending on which side the edge lies) leaves a curve 0.02ε from a trim edge with no vertex on it. That is the gap PR 8145's body set aside as "SPLICE's stretch-reading question".
- So it is right, and more right than the exact root's answer read by today's reader.

*Until that reader exists.*
- The first form with today's point reader answers "inside by 20 bands" (definite), and the exact root can lie 36 bands outside the edge.
- That is wrong by DL5.2 as PR 8145 left it. The text (`crates/geom-core/README.md`, DL5.2):
  - "what the value claims is what was checked: this number lies within that enclosure of the true root and its residual reads zero";
  - "Nothing is decided from an admitted proposal beyond what its check bounded";
  - "A check that bounds less than its readers decide on is widened, or the reader re-posed."
- At `f64` the adjacent-float bracket is not an enclosure of the true root there. The check bounds less than the reader decides on, and the text gives the two cures. B and C widen the check. I re-pose the reader. Leaving both undone is the defect, and I do not defend it.
- So my interim is not the bare first form. It is PR 9147 as now built (pose against the box, band stretch past it), kept until the reader lands and then removed. In that interim the example refuses, because the edge is inside the stretch.

*Span end.*
- The same-side argument holds, by a rule already ratified and built. If the exact root is within ε ÷ sine of the end, the end's own point is within ε of the surface, and the walk reads the end at the band before any root is placed (`near_end` in `composite/walk.rs`; the end rule of PR 7887, as PR 9001's body quotes it). Rounding moves the root at most rounding ÷ sine, which is inside that window.
- This is the same re-posing: the end's point is asked against the surface, and the root's place is not asked against the end. (likely)

*Second root.*
- The count and the order hold. Each root is closed inside its own monotone piece, and the pieces are disjoint and ordered.
- "Two roots apart, or one" does not follow from the same-side argument. Two stored roots can read apart while the exact ones are closer, and the run between them is then wholly within the band. That needs the run between the roots read against the band, which is the same stretch reading SPLICE owns. I have not checked that it covers this. (unsure)

**Point 1, to B and C; my reading of the text, with sources.**
- I found no clause that states "within the headroom, along the curve, of the stored model's exact root".
  - The nearest is DL5.2's "that enclosure of the true root", agent-written. Ev's words on PR 8145 are "added an inline comment; otherwise looks good (aside from my preexisting unease about raising f64 values to T)". The inline comment was about "last resort" wording, not this.
  - DESIGN `[verdicts]` points the other way for the mechanism: an error "amplified by a vanishing quantity (a division by sin θ …) is a defect, re-posed, never covered by K". `git log -S'amplified by a vanishing' -- docs/DESIGN.md` finds `[ev]`-titled commits (31576a6c6e, 19b2828d6d). I did not trace Ev's own words on them.
  - The along-the-curve standard as a test of wrongness comes from the agent-filed P0 row closed by PR 4357.
- "Candidates" in DL5.2 are parameters the check admits: "Another candidate the same check would admit could have been drawn". They are members of the model only in the enclosure-scalar paragraph ("answers for every member or refuses"). So at `f64` the text does not ask that every ε-near model agree. That is why PR 8145's own example (500 bands inside at slope 1e-3 reads "inside") passes it.
- On the brief's steep example (sine 1e-3, L 0.1 m, ε 1e-9, edge 20 bands along): the curve there is 0.02ε from the edge. Admissible models do not agree on the side. Every test-based design answers a definite side from the root's place, and so does main for closed forms. A rounding test does nothing for this case; only the reader can carry it. This is the strongest reason I see for putting the burden on the reader.

**Point 3, priced.**

| | Saves, in a case a user would build | Text for Ev | Machinery |
|---|---|---|---|
| C: refuse past R | nothing lost at final R for mechanical parts (threshold sine 2e-8) | the least-turn sentence restated as principle, plus a DL5.2 clause | per door: L read from above, a lower bound on the sine, R; a refusal type; `Tol` threaded through `curve_face::cross` (12 production callers, about 70 test sites); the box stand-in until then |
| B: stretch past R | over C: grazing crossings (below 0.01°) on a km-scale wall away from boundaries, and sub-1° crossings at ε 1e-12; I can name no everyday case | C's text plus the stretch clause | all of C's except the refusal type, plus a second way a bracket is closed and the door's matching re-read (built on PR 9147) |
| A: no test, reader asks the curve against the edge | over both: no refusal at any sine away from features, and a correct answer where a trim edge lies in the in-band run, steep cases included (the 20-band example), for closed forms as well | one DL5.2 clause ("which root, not how near") and one "Float rounding" principle sentence | removes the pose, L, the sine bound, R and its threading (for this purpose), and the second bracket from every door; adds one reader (curve against trim edge within the band), which may be SPLICE's existing stretch reading or boundary pass, unchecked; the between-roots run is open |

- Against A: it depends on a reader not yet shown to exist in the needed form, and its between-roots case is unsure. If that reader turns out to be large, C is the cheapest sound state, and I would take C over B.
- For A: it is the only one of the three that answers the steep 20-band case correctly, and the only one that adds nothing to the root-placing doors.

**Point 4.** The recommendation is the For Ev section above. If Ev answers "along the curve": C's refusal, with B's stretch left as PR 9147's interim only while the box and world-frame L make shallow common. If Ev answers "on the curve and on the surface": my state, with PR 9147's built guard staying until the reader lands.

**To check before this goes to Ev.**
1. Whether SPLICE's stretch reading (PR 8039) and `work/splice/a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door.md` already ask the curve against a trim edge within the band, and for which carriers. I read titles only. This sets the real cost of A.
2. The between-roots case, on paper.
3. That `sign_change` bisects on `prove` alone, so the stored floats do not depend on ε. I read it that way at head `4c9c76dfdd`.

**Not read this round.** PR 9203, the F1 log entry, and PR 9181's diff.
