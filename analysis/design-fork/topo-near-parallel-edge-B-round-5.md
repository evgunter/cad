## Recommendation (likely)

**A dimension to the split's edge answers "1 m, give or take 1 m". I move back to the width, by the other designer's means: the distance the edge actually stands off its two surfaces, over the sine of their angle.** The recorded decision is not needed for this question and should be left out of this PR.

## What moved me

Three points, each independent of Ev's question:

- **My round 5 argument was circular.** I said x = 1 is fixed because every buildable neighbour within ε gives it. Any deterministic rule for choosing gives a flat answer, including one that chose the strip's other end. Flatness shows the rule is stable, not that the place is a fact.
- **The width is `[tolerance.measure]` unchanged, not a new rule.** The kernel's one guarantee is that its body is within ε of the written part, point for point. An answer is honest when it encloses what the written part exactly has. For a volume that costs ε times the area. For an edge's place it costs the edge's distance off its surfaces, over the sine. One principle then covers volume and length. My round 3 test (move the written values by ε) is not needed: the written numbers are exact, and it is the kernel that is off.
- **The page already has the figure and says it "is stated".** `crates/geom-brep/README.md` C2: the exact curve "lies within about 2ε over the sine … so it is stated and nothing refuses on it." Nothing outward reads it today.

I take the other designer's reading of the edge's name ("where the cut meets the top", `names/emit_topo.rs` `split_chords`) as likely; I did not read that function. If it holds, a bare 1 is false by a metre for what the name says.

## Does one rule give a true enclosure everywhere?

Worked by hand, nothing run. "Off" is the edge's certified distance from its surfaces.

| Case | Off | Width | True? | Says too much? |
|---|---|---|---|---|
| Split, corner 0.3ε above | 3e-10 m | 1 m | yes: holds the exact x = 0 | no |
| Split, corner 0.3ε below | 3e-10 m | 1 m | yes: exact is x = 1 | yes, and cannot be narrowed without reading 0.3ε |
| Slab alone (not cut) | no edge | none | the name resolves to nothing | no |
| Top leaning two ways | 3e-10 m at the corner | about 1 m along the side | yes, if the vertex combines its three surfaces | no |
| A minus B | 3e-10 m | 1 m | yes | yes: x = 1 is written there |
| Draft 1° to 5°, corner on the plane by equal numbers | rounding | about 1e-14 m | yes | no |
| The same, corner 0.3ε off | 3e-10 m | 3ε to 17ε | yes | no: the edge really is that far off |
| Bare shallow crossing | rounding | about 2e-5 m | yes | no |
| Tangent joint, r = 1 m | rounding | about 15 nm, by a curvature form | yes | **yes** |

**Where it says too much, and whether that harms an ordinary user:**
- **A minus B and the corner-below split:** only at slopes near 1e-9. Not ordinary. The author measures to the tool's side or the slab's corner.
- **The tangent joint is the one that could harm:** 15 nm is past the band at ε = 1 nm, so an equality claim on a tangent edge would go undetermined. The cure I would propose (unsure): an edge that is a row of both charts by structure stands off them by nothing, so its width is none. That is `SharedRow`'s case, where the sweep states the joint. A line merely certified on two planes keeps its measured distance.

## Can the two be one design?

**Yes in form, and only one half is needed.**
- **The width is the answer.** It needs no record, no document and no finding. It is read from the body.
- **The recorded decision would be its reason**, and could say why a width is large. It narrows nothing: A minus B rests on a Zero as well, so a record cannot tell it from the split.
- **So leave the record out of this PR.** `work/borders/a-split-records-an-on-vertex-only-where-it-leaves-two-runs.md` stays its own row at its own priority. That also answers the worry about findings: with widths there are none on ordinary parts.

I withdraw from round 5 the changes to `[coincidence.door]` and to the `topo` README line on zero verdicts, as far as this question goes.

## The answer I would defend to Ev

**"1 m, give or take 1 m."** The kernel had to put the edge somewhere, and kept the corner that was there. It knows how far that can be from where the cut exactly meets the top, and says so. Nothing is decided on the place unless the whole interval agrees. So no answer turns on the pick; the pick only centres the interval.

## The principle

> What the kernel tells about a part encloses what the part as written exactly has. Its body is within ε of that part point for point, and where it had to choose a place that ε leaves open, an answer that reads the place is as wide as the choice can be off. A decision is taken only where the whole enclosure agrees. A place that is only a convention is not told.

## Clauses that change

- **`[tolerance.measure]`:** opens with the principle. A length or angle read off an edge or vertex is an enclosure. Today's means between planes is the edge's distance off its surfaces over the sine.
- **`[intrinsic.epsilon]`:** one sentence. The solid's points are owed to ε; a cell's place is owed with its width. This follows from the principle and is not a separate question, but Ev should be shown it.
- **`[edges]`:** the PR's bullet says the statement is where this body trims its faces, and that the place may be the kernel's choice.
- **`geom-brep` C2:** "it is stated" gains who reads it.
- **Not changed here:** no-snapping, `[coincidence.door]`, `[operations.operators]` (member order is its own question).

## What remains between us

**Nothing on the answer or the principle.** Three points of means are open for both of us:

- **Tangency and curved faces.** The width needs a curvature form there, and whether a structural row counts as standing off by nothing. Unsure.
- **A vertex.** How it combines the widths of its edges. I would take the three surfaces' distances over their normals' least singular value. Unsure.
- **A pose or a mate.** It cannot carry an interval. I would refuse past the band and name the written thing to read instead. Unsure.

| Claim | Confidence |
|---|---|
| An interval, by distance off over sine, for edges between planes | likely |
| One principle for volume and length | likely |
| The record is not needed for this question | likely |
| The tangent joint's treatment | unsure |

**Missing context:** whether the certificate keeps the distance per surface or one maximum, and `split_chords` unread by me. I built nothing and changed nothing.
