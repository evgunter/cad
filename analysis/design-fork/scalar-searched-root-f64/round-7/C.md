**1. Sign or amend.** Each edit replaces the diff's "yes" sentence at the same anchor. Checked against main (`807d2b9d995`).

**Edit 1: amend.**
> At `f64` a search proves which root a number stands for, not how near it lies: the number's residual reads zero within the band, but rounding over the crossing's sine can carry the sign change the search closes on more than the band from the model's root along the curve. So at `f64` the enclosure a search proves is the piece of the curve that holds that one root (today, a monotone piece whose ends read past the band on opposite sides).

Why:
- "two adjacent floats" is a means, and "far" is unmeasured.
- The piece holds one root because it is monotone, not only because its ends read past the band. Main's `composite/walk.rs` header reads: "a crossing of a monotone piece whose ends read past the band on opposite sides".

**Edit 2: amend.**
> At `f64` a decision about where a root stands against a feature (an end, a trim edge, another root), searched or closed form alike, is asked of the model with no sine in it: whether the curve comes within the band of a trim edge, whether an end's point lies within the band of the surface, whether the curve between two roots stays within the band. Where it does, the root and the feature are one meeting, which is the answer and where the body is split. Where it does not, the stored number stands on the root's side of the feature, since the curve between them stays within the band, and the body is split there. The stored number's place alone never decides it.

Why:
- Closed forms must be named, or 8145's first ground (the same geometry read two ways) comes back.
- The draft states the question but not the answer.
- The draft's "the stored number is where the body is split" would split 8145's example 500 bands inside the face, not at the edge meeting.
- "never of the stored number's place" forbids the same-side reading the design rests on. Round 6 called that reading "likely"; it is to be checked while building.

**Edit 3: amend.**
> A searched root's place along its curve is a quotient of that kind, its residual over its crossing's sine, but a re-posing does remove it: the question that needs the place is asked with no sine in it (DL5.2), so the pole's reach does not apply. The residual a root is searched on is formed so that its rounding scales with the numbers the crossing depends on, not with where the part sits.

Why:
- "such a quotient" sits two sentences from its antecedent.
- Round 6's argument is that the pole clause's own condition ("no re-posing removes it") fails here, so the text should say so.
- The third sentence is ahead of the code. Main's walk writes the net in the surface's chart frame, but `walk::lever_length` (`walk.rs:975-1017`) still charges the world coordinate `Pᵢ` and the chart origin `Oᵢ`, because the chain rounds at their size. Land the sentence as the aim and file a row for forming the residual locally.

**2. Contradictions once these land.**
- **The reach channel** ("for a crossing parameter, the enclosure's length along the edge"):
  - At `f64` that length is now a whole piece. A reader carrying it as an allowance (`contain::placed_within_reach`) would refuse near every feature.
  - Append: "At `f64` that length bounds which root, not its place, so a reader deciding a place against a feature is re-posed (below) and does not carry it." That is DL5.2's own "or the reader re-posed" branch.
- **"two solved corners agreeing … read at the admitted value with its bound"**:
  - At `f64` the bound no longer bounds the place, so two copies of one root can read apart past R.
  - Round 6 did not settle how two corners are compared under "no"; I flagged it as unchecked.
  - Do not invent the comparison in the text. Keep the sentence, file the comparison as owed, and tell Ev. Meanwhile 9147's guard keeps it sound.
- **The pole clause's "no re-posing removes it"** is consistent once Edit 3 says a re-posing removes the root's place. The clause itself needs no change.
- **DL5.3** ("A solved value the model does determine") and DL5.2's "which number stands for the root, not where the root is" are consistent with "no" as written.

**3. #8145's example.**
- **Not as drafted:** Edit 2 asks the question but gives no answer, and it splits at the stored root.
- **Yes with the amendment.** The curve passes 500 × 1e-3 × ε = 0.5ε from the edge, which is within the band, so the root and the edge are one meeting, split on the edge.

**4. What Ev should also be told.**
- **"No test" means no test of the root's place.** The monotone verdict's own pose (`slope_lever`) stays, because it is what proves "which root". The 17:21Z comment reads as if every test goes.
- **The text lands ahead of the code**, as 8145's did. Until three pieces land (the trim wiring, the steep path's end run and the roots-apart re-pose), readers still decide by place under 9147's guard. That is sound, and one row tracks each piece.
- **Where the curve comes within the band of a trim edge**, the body is split at that meeting, not at the stored root.
- **How two solved corners are compared under "no" is open** (point 2).
