## For Ev

1. **It was not considered.** PR 8145 weighed "the root's enclosure" against treating the whole in-band stretch as the crossing, which made every landing on a trim edge refuse. Today's "no" keeps the root as one determined number and changes only which question the trim reader asks. That combination was not on the table. The body also assumed an `f64` bracket of two adjacent floats holds the root; the 56-band miss was found nine days later.
2. **"No" is simpler in the long run (likely).** If the curve-against-edge reader is built under both answers, "yes" is "no" plus a steepness test in every door that places a root, plus a second kind of bracket past the test, plus the run's tolerance threaded down to feed it. Once the reader decides sides, I can find nothing that test protects which a reader then decides.
- Under "yes" the new reader also needs a rule for when it and the root's side disagree. PR 8145's own example (a root 500 bands inside an edge at slope 1e-3) reads "inside" by the root and "on the edge" by the reader. Under "no" the order is fixed: the edge is asked first, and the point decides only when no edge is within the band.
- On models people build, the two states answer the same. The only natural case that differs is a trim edge within the band of a crossing's approach, and there the reader decides under both.
- What "no" costs: DL5.2's sentence from PR 8145 changes to "which root, not how near"; that 500-band example changes to "on the edge"; and the guard PR 9147 merged stays until the reader is wired, then comes out.
- **The one question:** should a side of a trim edge be decided by where the root is, or by whether the curve comes within the band of the edge? *Root:* keep the test and tiers; the edge reader stays optional and needs a tie-break. *Edge:* no test; one reader wired in; DL5.2 reworded.

## For the orchestrator

**1. F1: confirmed, with one addition.**
- I re-read PR 8145's body. Its Designer B section states the reader as a separate, deferred question: "The other set exists but answers a different question … Closed-form and searched crossings pose that question alike", and under "SPLICE's to open": "Today `face_crossings` reads such a pierce by its point. Whether it should instead go through the stretch reading (boundary pass first) is a tolerance question that predates this PR." So the reader was named and put off, not weighed and rejected.
- Its three grounds against Answer 2, set against today's "no":
  - *Searched and closed-form read differently:* does not hold. Every crossing is read alike.
  - *The stretch reads no run on a cone or a spline face:* confirmed for `carrier_distance::reach` on main (plane, sphere, cylinder and ring torus; `Cone`, `Spindle`, `Nurbs` and `Approx` return `None`). But today's reader does not need the surface run. It asks the curve against the trim edge through `curve_pair::meet`, which your round-5 facts say covers every carrier pair. Mostly does not hold. Unchecked: what `meet` returns when the curve runs nearly parallel to the edge.
  - *The thin torus's stretch is a millimetre:* does not hold. The stretch is not the candidate set, so nothing refuses for lying in it; only an actual edge within the band of the curve changes the answer.

**2. Mechanisms in the long run.**

| | "Yes" | "No" |
|---|---|---|
| Per door that places a root (composite, foot, line × chart, conics, each closed form) | L read from above; a lower bound on the sine; the comparison with R; a second way to close a bracket and the door's matching re-read | bisect to adjacent floats; the residual-reads-zero check |
| Threading | `Tol` through `curve_face::cross` (12 production callers, about 70 test sites); the box stand-in until then | none for this purpose |
| Tiers | steep; past R (stretch or refusal); L itself past the box | none |
| Readers | the root's side with the reach; plus the edge reader if built, with a tie-break | the edge reader first, then the point |
| Ratified text | the least-turn sentence widened to roots; a DL5.2 condition | DL5.2: "which root, not how near"; one "Float rounding" principle sentence |
| Kept under both | the local-frame distance; the monotone check and its `slope_lever`; the end rule; the walk's past-the-band structure | the same |

- Direct answer: yes, with the reader built, "yes" is "no" plus the test and the tiers. What the root's side then still does under "yes" is keep the stored number within the headroom of the exact root, and two consumers of that remain:
  - the `Interval` lane reading an `f64` witness's parameter, which should be measured;
  - the dual's tangent, which is insensitive to it.
- I concede C's point that the monotone verdict keeps its own test (`slope_lever`) under both. It concerns the count of roots, not their place.

**3. Is the reader needed under "yes"?**
- A natural case: sine 1e-2 (0.6°), default ε, root 50 bands (5e-8 m) inside a trim edge. The curve passes 0.5ε from the edge. It needs near-aligned geometry, which imports and small offsets produce. That is far more natural than any past-R row (sine below 2e-8 on a 0.1 m part).
- Without the reader under "yes": the answer is "inside", with a vertex 50 bands from an edge the curve touches within the band. By PR 8145's standard that is the ratified answer, not a wrong one. What follows downstream (a sliver, or a later refusal) I did not trace.
- Would it be built? Your round-5 facts say it is unbuilt, no row builds it, and it is named only as an alternative in an open P1. So under "yes" it is an intention with no owner. Ev's second question should not be answered as though it were scheduled.

**4. Span ends and close roots under "no".** I count one new wiring and no new reader for these two. Both are likely, read from the head I had and your facts, not from merged main.
- **Span end.** The reading is the end's own point against the surface at the band, which exists (`near_end` reads the end first; the end rule's run in `span.rs`).
  - If the end is not on the surface, the exact root is at least Kε ÷ sine from it, and rounding moves the stored root by under ε ÷ sine, so the two are on the same side of the end.
  - Your fact 3 is right that the ε ÷ sine end window lives today in the shallow tier (`Closing::Joined`). When the tiers go, check that the end rule's run still joins a root to an end that reads on the surface, on the steep path. That is the one thing to verify.
- **Two close roots.** The walk emits a crossing only on a monotone piece whose two ends read past the band on opposite sides (`walk.rs`, `(Reading::Past, Reading::Past)`). So between any two emitted crossings there is a point definitely apart from the surface. "Two, and apart" is then a fact of the walk's structure, not a comparison of two stored places. A pair whose in-between run stays in the band is never emitted as two crossings; it is a cut, a window or a tangency. Nothing new.
  - Unchecked: the conic and line × chart doors have their own structure, and `Span::place_root`'s roots-apart chord may still compare places.
- **Trim edge.** New wiring: the boundary pass (`curve_pair::meet` against each boundary edge, which exists and is wired only into the stretch reading) is placed ahead of `contain::placed_within_reach` in `face_crossings`, and likewise in `reduce.rs`'s spline-interior arm.

**5. What a user sees differently.** Nothing, on models people build, once the reader exists under both. If "yes" never builds it, the near-aligned case in point 3 reads "inside" under "yes" and "on the edge" under "no". Past-R rows differ (stretch or refusal against an answer), and all three of us call those unnatural. So simplicity decides.

**6. Position.** Unchanged in direction and firmer. The split is the one question in For Ev.

**Risks of "no" I cannot close read-only.**
- The `Interval` lane against an `f64` witness whose stored number lies outside the `Interval` bracket (the 1 km cylinder at ε 1e-12). A loud refusal is acceptable; a silent different answer is not.
- The cost of `meet` per crossing per boundary edge, and its behaviour for a curve nearly parallel to an edge.
- PR 9001 and PR 9203 rest on the same standard. If Ev answers "edge", tell ONEROUND before 9001 is answered.
- Sequencing: PR 9147's merged guard must stay until the wiring lands and is measured against the exact oracle on the 56-band body.

**Not re-read.** `walk.rs` on merged main (`root_lever`, `slope_lever`, `Closing::Joined` are taken from your facts and C's report), `span.rs`, `face_reading.rs`.
