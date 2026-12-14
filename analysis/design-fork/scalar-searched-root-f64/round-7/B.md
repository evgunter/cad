I amend all three edits rather than sign them. The main reason: edit 2's "At `f64`" makes the `Interval` and `f64` runs read #8145's own example differently. Checked read-only against `origin/main` and PR 9181's diff.

**1. Sign or amend**

**Edit 1: amend.** Its parenthetical "(today, the run between two places read past the band …)" is false on main for a steep crossing. Main stores two adjacent floats there and states them as its bracket. The band run is #9147's interim, which round 6 removes. Replacement:
> At `f64` a search proves which root a number stands for, not how near it lies: its residual reads zero within the band, but rounding over the crossing's sine can carry the sign change two adjacent floats show more than the band from the model's root along the curve. So at `f64` the enclosure a search proves is the stretch of the curve shown to hold that one root and no other (its current means: the monotone piece the walk cut, between signs read on opposite sides).

**Edit 2: amend.** Four faults:
- "At `f64`" splits the lanes. On #8145's own example the `Interval` leaf reads `In` and the `f64` witness reads a meeting on the edge. That breaks #8145's "where the leaf answers, the witness answers the same".
- "Never of the stored number's place" is false. Once the model shows the curve apart from the edge, the side *is* read at the stored number; that is the same-side argument.
- "Whether the curve comes within the band of" an end or another root is trivially true, because both lie on the curve. Each needs its own question.
- Where a meeting is found, the body is split at the meeting, not at the root.

Replacement:
> A decision about where a root stands against a feature is asked of the model in a form with no sine in it: for a trim edge, whether the curve comes within the band of it; for an end, whether the end's point is within the band of the surface; for another root, whether the curve between the two leaves the band. Only where the model shows the curve apart from the feature is the side read at the stored number, which then stands on the root's side. The body is split at the stored number, or at the meeting the model found.

**Edit 3: amend.**
- Drop "searched": a closed form's root is the same quotient (`pose.rs` `plane_line`, `mid − at_mid/lead`), and "no" treats every crossing alike.
- Drop the residual-forming sentence, for three reasons:
  - Under "no" it carries no weight: the same-side argument needs only u·L ≪ ε, which the run's admission already gives.
  - The existing "A formula that loses digits where its result is decided … is re-posed" covers it.
  - It is false of main today: `walk.rs:835` forms `implicit_residual(surface, net.eval(t))` in world coordinates. If you keep it, file a work item for that.

Replacement:
> A root's place along its curve is such a quotient, its residual over its crossing's sine; what is decided from that place is re-posed instead (DL5.2), so no pole band reaches it.

**2. Contradictions left once the edits land**
- **Reach channel.** "For a crossing parameter, the enclosure's length along the edge as well as the distance across the face" contradicts amended edit 2, since no reader decides on the root's place along the curve any more. It should read: "for a crossing parameter, the distance across the face; along its curve, readers ask the model instead (below)". "A check that bounds less than its readers decide on is widened, or the reader re-posed" stands; "no" is its second branch.
- **"Two solved corners agreeing … read at the admitted value with its bound."** Whether two corners agree depends on each one's place along its curve, which can now miss by u·L ÷ sine. Append: "; where it turns on a root's place along its curve, it is asked of the model as DL5.2's readers are."
- **Pole clause, "no re-posing removes it".** No contradiction once edit 3 says the decision is re-posed: the clause then excludes roots by its own terms. #9147's interim still applies it to roots (its pose against the box), so the PR body should say the interim is owed removal, with its work item.
- **The diff's current "yes" sentences** all go: the DL5.2 headroom sentence, and the "Float rounding" root and stretch sentences.
- **No conflict with DL5.3's "a solved value the model does determine".** At a dual, a vertex split at a meeting takes that meeting's equation's tangent, which DL5.2's dual side already says ("the tangent of the equation the root solves").

**3. #8145's example.** Yes at `f64`: the curve passes the edge 500 × 1e-3 = 0.5ε off the surface, within the band, so it reads as a meeting on the edge. Under the draft's "At `f64`" the `Interval` lane still reads `In`, so what Ev was told is true without qualification only with amended edit 2, which applies at every scalar.

**4. What Ev must be told that the 17:21Z comment left out**
- **Lanes.** The re-posed reading has to hold at every scalar, so #8145's example changes at `Interval` too. Otherwise the leaf and the witness disagree on near-aligned geometry people build, not only past R.
- **The vertex moves.** Where a meeting is found, the body is split at the curve-against-edge meeting, up to ε ÷ sine from the root: 0.5 µm at the default ε in #8145's example. That meeting is itself a searched root, claiming "which meeting" under the same rule.
- **The local-distance re-pose** agreed in round 4 is no longer needed for "no". It is conditioning hygiene that main's walk owes (`walk.rs:835`), not part of this decision.
- **One more reader is affected.** "Two solved corners agreeing" gets the same re-posing, which adds to the work owed.
