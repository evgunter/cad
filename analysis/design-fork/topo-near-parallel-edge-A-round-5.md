# Round 6: the width answers, and the record explains

## The answer I would defend to Ev (likely)

**A dimension to the split's edge answers 1 m, ± 1 m, and says why: "the corner was read as on the cutting plane".** The width is what keeps the answer true. The recorded decision is its reason. A lint finding is not needed.

I built and ran nothing. The rows are those of my split table.

**I correct my own rule.** Read off the body alone, it harms ordinary tangent joints. It also gives too little at a corner. Both are fixed below.

## Is the width a true enclosure?

| Case | Width | True? | Says too much? |
|---|---|---|---|
| 1. Corner 0.3ε above | ± 1 m about x = 1 | yes, exact x = 0 | no |
| 2. Corner 0.3ε below | ± 1 m | yes, exact x = 1 | by 1 m; telling 2 from 1 means reading 0.3ε |
| 3. Slab alone | none | there is no cut edge to ask about | no |
| 4, 5. Two-way lean | 0.45 m square to the edge | yes for the line, **no for its end**, which moves 1 m along one side or 0.5 m along the other | no |
| A minus B | ± 1 m | yes, exact x = 1 | **yes**: its place is written |
| Tangent joint drawn at r = 1 m | about 15 nm, from rounding | yes | **yes, and it harms**: "= 50 mm" would be undetermined on every rounded slot |
| Wall at 1° to 5°, cut through a corner by equal numbers | about 1e-14 m to 1e-12 m | yes | no, far below ε |
| The same, corner truly 0.3ε off, as in an import | 17ε at 1°, 3.4ε at 5° | yes | no |

**Two repairs:**
- **An end vertex gets its own width**: the corner's height over the sine between the plane and the side that it slides along, taking the worse side.
- **Only an edge that an operation placed owes a width.** One that a construction or a file states is written, and has none. The name already tells them apart: a swept joint is named by its sketch, and a cut's edge is a `SectionEdge`, `Seam` or `Crossing`. For a caller with only the kernel, the operation's lineage says the same (`SplitNaming::section_chords`, `edge_copies`). That exempts the tangent joint.

**A minus B stays too wide.** It is true, rare, and harmless enough: the tool's side and the slab's own corner both answer exactly.

## Is a bare number with a report true?

**No, for three reasons:**
- **The name asks where the cut meets the top.** By the written numbers that is x = 0. "1" is right for a part within 0.3ε of this one, and not for this one.
- **A claim would pass on it.** "= 1 m" would hold, with the finding on another list. A passing requirement that is a metre wrong is the accident presented as a fact.
- **Volume is already treated the other way.** `[tolerance.measure]` leaves a claim undetermined where the model does not settle it, however the verdicts fell.

**The other designer's three facts:**
- **"The tolerance is a written value."** True, but it is written as a limit on what may be read. A height that reads as zero is known only to ε, and every place in the strip is consistent with that. So the verdict does not leave x = 1 as "the only answer".
- **"Every document within ε gives x = 1."** That shows the kernel is consistent. Any fixed rule for picking would pass that test.
- **"Build, answer and report" is the stated treatment.** It is, for whether cells are one. It says nothing of a length that follows.

**Would the report drown the user?** As a finding for each corner, possibly: rotated parts are the risk, and neither of us has measured it. As a reason given only where a width passes ε, no. A rotated corner is off by rounding, and passes 1e-9 m only below about 1e-5 rad.

## One design, and what each half is for

- **The width is needed.** Without it a claim can pass falsely.
- **The recorded decision is useful, and not needed for truth.** It names the corner and the way out: move the plane, or build both from one construction. The margin is already computed for each corner on the plane (`ReducedRows`, `on_margins`).
- **The lint finding is left out**, and so are the changes to `[coincidence.door]` and to the README line on zero verdicts. Their row stays open for its own reasons.

## The principle

> No answer turns on a place that the kernel picked. A place is fixed by what was written, and the kernel answers with it only as finely as it can show. Where an operation has to place an edge more finely than it can show, any answer that reads the place says how far off it may be, and why. A place that is wholly a convention, like the vertex of a closed rim, is not answered at all.

**Clauses that change:**
- **`[intrinsic]`:** this text, with one sentence that ε is owed of the solid's points, and a cell's place is owed to ε or with its width.
- **`[tolerance.measure]`:** a length read off an edge or a vertex that an operation placed is an enclosure, and a claim is decided on it.
- **`[edges]`:** the stated line is where the body trims its faces.
- **`[operations.operators]`:** member order, as its own question.

## What remains between us

1. **The split's edge:** a bare 1 with a report, or 1 ± 1 m with its reason. If Ev prefers the first, the least I would ask is that a claim resting on such a decision is not reported as holding.
2. **The size of the width at a bare crossing.** Theirs is how far a change of the written values under ε moves the place. That is ε over the sine, so 11.5ε on a 5° draft, and no "=" claim to such an edge could hold. Mine is what the kernel cannot show, which there is rounding. How sensitive the place is stays with E4.

The rest is common: x = 1, nothing refused, the line stored as the trim, no mark on the edge, and the same rule for the solid's points.

**The reply to Ev's question 2:** yes, in the split the kernel picks it, because the exact place turns on 0.3ε. It keeps the corner that was there. Storing the line records where the faces are trimmed, and a dimension to it says how far off it may be.

| Claim | Confidence |
|---|---|
| A bare 1 is not true of that name | likely, close to sure |
| The width encloses, with the corner repair, between planes | likely |
| Names are enough to say which edges owe one | likely; read in part, not run |
| Curved faces and tangencies that a boolean computes | unsure |

**Missing context:** the edge's actual name in rows 1 and 4, which one cheap run through editor-core would show, and whether a later operation keeps the certificate's distance. The clone is unchanged.

