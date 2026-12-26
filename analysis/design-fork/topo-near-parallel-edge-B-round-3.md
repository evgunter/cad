## Recommendation (likely)

**In the split the place is picked, and the kernel owes no better one. The edge still stores the line at which the body trims its two faces. What changes is the claim made for that line, and my round 3 means for telling a fixed place from a picked one, which was wrong.**

- **Ev is right on question 2 for the split.** The reply should say so plainly: yes, there it is a value the kernel picked.
- **The kernel may pick, and x = 1 is the right pick.** Putting the edge at x = 0 would need the sign of a height of 0.3ε. `[verdicts]` forbids that: "A length up to ε reads as zero."
- **Storing the picked line is what the design already does for a seam.** `ChartCurve`'s own comment in `geom-brep/src/description.rs` says of a wrap edge: "It sits wherever the construction cut the wall … a claim about THIS EDGE and its face, not about the surface."
- **So question 2 of the PR stands as storage, and loses its headline.** "An edge's description says where the edge is" must become "says where this body trims its faces". Whether that place is a fact of the part is question 1's.

## Check of the two cases

By hand; I did not run the split. The kernel's x = 1 for the split is the tracker row's own measurement.

- **A minus B.** Exactly, the top ends at x = 1 at height 3e-10 and the floor starts there at 0. Both edges of that step are at x = 1. Agreed.
- **The split.** The top is z = 3e-10·x on x in [-50, 1]. It is above z = 0 only for x in (0, 1], by at most 0.3ε. Exactly, the lower half's top ends at x = 0 and its section covers [0, 2]. Agreed.
- **What the kernel does:** the slab's corners at x = 1 read as on the plane, so the top is never cut. The lower half keeps the whole top and a sliver at most 0.3ε thick over [0, 1].
- **The edge it keeps is an old, written one:** the top's edge against the wall's side. Exactly, that edge lies wholly in the upper half and should have gone.

## Where the edge belongs

**Nowhere in particular: the written values do not fix it.**

- Raise the plane by 0.3ε, which is no change, and the exact crossing is at x = 1. Lower it by ε and it is at x = -3.3.
- So x = 0 is one of a strip of equally good answers, and x = 1 is another. Both give the same solid to within ε.
- "A metre from where the written numbers put it" is true only if the written numbers are read finer than ε. Neither place may carry an outward answer.

**Why the kernel's pick is the right one among them:**

1. **It mints no topology on a sub-ε sign.** The x = 0 answer adds two vertices and an edge whose existence turns on 0.3ε. `[verdicts]`' band exists to keep that from "making a topological difference".
2. **It follows from one rule every door already uses:** a Zero verdict acts on the cells as they stand (`[verdicts.closeness]`). No rule is added for this case.
3. **It moves nothing** (`[topology.conventions]`, no snapping). The corner stays where the slab wrote it.
4. **It does not depend on frame, order or rounding.** The x = 0 answer, computed at f64, is placed by rounding over 3e-10.

**Refusing the split** stays rejected for the same reason as before: the solid is not in doubt (PR 10745).

## How the ratified text reads

| Clause | How it reads here | Change? |
|---|---|---|
| `[verdicts]`, Zero | the corner is on the plane, so the top does not rise above it | none |
| `[topology.conventions]`, no snapping | nothing moved | none |
| `[intrinsic.absolute]`, `[intrinsic.epsilon]`: "within ε of what it describes"; "every point lies within distance ε of where it should" | true of the solid's points. Not true of the edge as a cell: it is a metre from the exact edge | **clarify** |
| `[edges]`: "an edge stores what its locus is" | holds, if a locus may be a kernel's pick, as a seam's is | say so |

**The clarification I would put to Ev, as its own decision:** correctness within ε is owed of the solid's points. A cell's place is owed only as finely as the written values fix it; where they do not, the kernel picks by its verdicts and says nothing outward of the pick. I cannot tell from the text which reading Ev meant, so I do not write it in as settled.

## A correction to my round 3

**The dual-rate means that I named is unsound, and the split shows it.**

- I said that a rate through the stated line tells a written place from a bare crossing.
- A dual pass follows the kernel's own branch. In the split that branch is "the corner is on the plane, keep it", so the pass reports the slab corner's rate, about 1. It would call a picked place fixed to ε.
- The kernel's output is flat inside the Zero region and jumps outside it: lower the plane by 11ε and the edge goes to x = -36.7. A rate cannot see that.

**What is sound:**

- **The body bound from round 2:** ε over the sine of the faces' angle along the edge. It flags the split's edge (±3.3 m). It also flags A minus B and the tangent joint, which is too much.
- **A finer test the design already has the parts for (unsure):** a place is fixed finer than the body bound only where its rate is small *and* it rests on no Zero that holds only at the current values. `[coincidence.structural]` already says that "a decision that read Zero holds only where the values make it so", and `[coincidence.door]` records each such Zero for the `unproven-coincidence` lint.
  - The tangent joint rests on none, so it is fixed.
  - The split's corner-on-plane is one, so it is picked.
  - A minus B's floor against the corner is one too, so it is called picked. That is conservative and harmless: the said place there is the tool's face, and a reader measures to that.
- **I did not check** that a split records a vertex read as on its plane at that door. `[coincidence.door]` names "a split's ON verdict that makes pieces of one result touch", which may be narrower.

**The principle itself does not move:** a place is fixed by what was written. The two bodies here are cell for cell the same, and differ only in their documents. So no test on the body alone can separate them, and no mark on the edge could.

## What the edge stores, and what each side owes

- **Stores:** `Intersection { pair, Structural(the line in each chart) }`, as recommended since round 1.
- **Why it still matters after the split fact:** the corners and both faces' outlines are at x = 1 whatever the description says. A description naming the pair's line (x = 0) contradicts the body's own trim. A reader that follows it gets a body that is neither the kernel's pick nor consistent.
- **The split door** (`describe_section_boundary`): states the line it kept. It owes no search for the exact crossing.
- **Outward readers:** bound by question 1, with the body bound as the sound means today.
- **Kernel readers:** the stated line, never the pair.

## The reply to Ev's question 2

Suggested substance:

1. Yes. In the split it is picked. The kernel keeps an edge the slab already had, because the top never rises more than 0.3ε over the plane and so reads as not crossing it.
2. No better place is owed. The exact crossing moves by a metre when the plane moves by 0.3ε, so the written numbers do not fix it. Putting an edge there would decide a sign inside ε.
3. Storing the line records where this body trims its faces, as a cylinder's seam is stored. It makes every step of the kernel agree on one place. It does not make that place a fact about the part.
4. What keeps the pick from mattering is question 1, not the storage. Today a distance to that edge would report x = 1 as a fact, and the search under way has to cover that.

## Alternatives

- **Owe the exact crossing (edge at x = 0).** Lost: it decides a sub-ε sign, mints cells on it, and at f64 rounding places it.
- **Refuse a split whose plane lies within ε of part of a face it does not cut.** Coherent, and the only state in which no place is picked. Lost: the solid is right, and it would refuse any cut that grazes a shallow face.
- **Keep the pick and store the pair with a point (today).** Lost: it writes down a third place, x = 0, that the body's trim contradicts.
- **Store a mark "picked".** Lost: the two bodies are identical. The difference is in the document, where the recorded Zero already is.

## Confidence

| Claim | Confidence |
|---|---|
| The split's place is picked; no place is owed | likely |
| x = 1 is the right pick | likely |
| Storage stands, with its claim narrowed | likely |
| The round 3 rate means is unsound | sure |
| The recorded-Zero test is the finer means | unsure |
| `[intrinsic.absolute]` needs the clarification | likely that it is ambiguous; unsure which way Ev reads it |

## For the orchestrator

- **PR text:**
  - Retitle question 2 to storing the trim.
  - Drop "nothing was picked" for A minus B as an argument for storage. The storage argument is consistency, in both bodies.
  - The `[edges]` bullet's "says where the two faces hand over" is right. Add that the hand-over may be the kernel's pick.
- **One new question for Ev, if you take the clarification:** is correctness within ε owed of the solid's points only, with a cell's place owed as finely as the writing fixes it?
- **Not run:** the split. I built nothing, so there is no target directory to delete.
- **Missing context:** what the split's door records for a vertex read as on the plane, and whether the lint's records reach `eval/measure.rs`.
