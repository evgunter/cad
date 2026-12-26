# Round 4: the split's edge, and Ev's question 2

## Recommendation (likely)

- **The edge belongs where the kernel's decisions put it: through the corner that it decided is on the plane.** That is x = 1. The kernel does not owe x = 0, and should not try for it.
- **It owes the user the decision.** Today the split reports nothing: I ran it, and its list of coincidences is empty. That silence is the breach.
- **The storage recommendation stands** (likely). The stored line writes down a decision that the corners already hold.
- **My principle text needs one more clause.** "What was written and what follows from it" does not cover x = 1 in the split, since by exact arithmetic x = 0 follows. Ev's question is right, and my round 3 text had no answer to it.

## Your facts, checked

Both are right. I worked A minus B by hand (its edge at x = 1 is already pinned by the tracker row's test) and ran the split at `f64`. In rows 1 to 3 the slab runs from x = -50 to 1.

| Split by z = 0 | Exact edge | Kernel, ε = 1e-9 | Kernel, ε = 1e-11 |
|---|---|---|---|
| 1. Slab and wall, corner 0.3e-9 above the plane | x = 0 | x = 1 | x = 0 |
| 2. The same, corner 0.3e-9 *below* | x = 1, a step | x = 1 | x = 1, with the step |
| 3. The slab alone, corner 0.3e-9 above | x = 0 | **not cut at all**, upper side empty | cut, edge at x = 0 |
| 4. A top leaning two ways, corner (50, -50) 0.3e-9 above | meets side y = -50 at x = 49 | runs to the corner | meets it at x = 49 |
| 5. The same, corner 0.3e-9 below | meets side x = 50 at y = -49.5 | runs to the corner | meets it at y = -49.5 |

At ε = 1e-9 every split built, and listed no coincidence. In row 1 the lower half's volume differs from the exact one by 1.5e-10 m³.

## Why the kernel does not owe the crossing

1. **Finding it means reading a sign that the band forbids.** Rows 1 and 2 differ only in whether the corner is 0.3ε above or below the plane, and their exact edges are a metre apart. Rows 4 and 5 differ the same way, and there the exact edge leaves through a *different side* of the part. The verdict on that height is Zero, so nothing may turn on its sign.
2. **Sometimes the edge itself is undecided.** In row 3 the exact part is cut and the kernel's is not. "Where should the edge be" has no answer apart from the verdict.
3. **Given the verdict, x = 1 follows.** The slab's top does not rise above the plane, so only the wall is cut off, and the floor begins at the wall's side. In rows 4 and 5 the cut passes through the corner.
4. **The result is exact for a part within 0.3ε of the one written:** the slab with its corner exactly on the plane.

**So is it picked?** It is *decided*, which differs from both kinds in the PR. No rounding or listing order chose it, and the same input gives it every time. But the written numbers alone do not give it either: the tolerance took part. At ε = 1e-11 the edge moves by a metre.

## How the ratified text reads

- **`[verdicts]`, `[coincidence]`:** Zero glues. That allows x = 1, and point 1 above bars x = 0.
- **`[topology.conventions]`, no snapping:** "Nothing beyond a Zero verdict moves geometry". It is kept: the corner is not moved at all. But the clause does not say that a Zero verdict within ε can move an *edge* by a metre. It should.
- **`[intrinsic.epsilon]`:** the boundary, as a set of points, is within ε of where it should be. The edge is not, if "where it should be" means the exact crossing. The clause below settles which is meant.
- **`[coincidence.door]`:** "every coincidence the kernel infers from values" is recorded, but its example is a split's verdict "that makes pieces of one result touch". `crates/topo/README.md` is narrower: a zero verdict "that only places topology is derived", so nothing is recorded. **This should change.** Placing an edge a metre off is not nothing.
- **`[assertions.quiet]`** already lists "a vertex on a split's plane" as a finding that an assertion can quiet. The design expects the report that the split does not make.

The gap is an open row: `work/borders/a-split-records-an-on-vertex-only-where-it-leaves-two-runs.md` (P3, design). It asks this very question without knowing that the edge can move. I would raise it to P1 or P2.

## Text I would put to Ev

> No answer turns on something the kernel picked. A place is fixed by what was written, read through the coincidences that the kernel decided from it. Each such decision is reported unless the construction establishes it. Where neither fixes a place, the kernel's choice is a convention, and nothing told about the part reads it.

- **`[coincidence.door]`:** add a split's verdict that a corner lies on its plane, whether or not pieces touch there.
- **`[topology.conventions]`, no snapping:** add "A Zero verdict holds a corner to within ε. An edge through it can stand much farther from where the surfaces cross, by the corner's distance over the sine of their angle."
- **`crates/topo/README.md`:** retire "a verdict of zero that only places topology is derived" for a corner put on a cutting plane. I did not look up who ratified that line. Check first.

## What each side owes

- **The split** records every corner that it puts on the plane from values, with its margin. The `unproven-coincidence` lint then reports it unless it is structural.
- **The report** says how far the edge stands from the exact crossing: the margin over the sine, 1 m here. That number is what a user needs.
- **The author** can move the plane, build the corner and the plane from one construction, assert that the corner is on the plane, or ask for a smaller tolerance.
- **A dimension to the edge** answers x = 1. It is right for the part as decided, with the finding beside it. It is not right for the numbers as written, and the finding says so.
- **The edge** stores the line through its corners, in each plane, exactly as in A minus B. The kernel need not tell the two apart.

**Booleans:** `work/borders/a-boolean-zero-decided-and-consumed-in-place-reaches-no-row.md` says that some of their zero verdicts reach no record either. I did not test one with a shallow edge.

## The alternatives

- **Put the edge at the crossing wherever the corner is above the plane.** The closest rival. For row 1 it can be done with no decision, as the lesser of the crossing and the corner, which changes smoothly. It lost because rows 4 and 5 need different sides of the part, and row 3 needs an edge that no verdict supports.
- **Refuse when the crossing is far from the corner.** It is honest, and it is where I would go if Ev will not accept a reported x = 1. It lost because it is not rare: a top leaning by 1e-3, with a corner 0.3ε off, is already 300ε from its crossing. The solid is right, and PR 10745 allows the edge.
- **Mark the edge as picked, so that no answer reads it.** It lost because x = 1 is also the exact answer in row 2, and the kernel cannot tell row 2 from row 1.

## The reply to Ev's question 2

> In the block that was cut away, no: both edges of the exact step are at x = 1. In the split, the kernel did decide it. The slab's corner is 0.3ε above the cutting plane, which the kernel reads as on it, so the cut runs through that corner. By the exact numbers it would run a metre away. I don't think the kernel can do better: with the corner 0.3ε *below* the plane instead, the exact edge is back at x = 1, and that difference is one that ε says not to read. What is wrong is that nothing tells you. The design says such a decision is reported, and the split doesn't. Storing the line neither causes this nor cures it. It records where the corners already are.

## Corrections and confidence

- **Your reply of 17:55Z goes too far** in saying "That's picked", and that a dimension there would be illegitimate. It is decided, and unreported.
- **Sure:** the runs; that the crossing needs a forbidden sign; that the split records nothing.
- **Likely:** that the edge belongs at the corner; the principle's wording; that the storage stands.
- **Unsure:** how many findings this adds on ordinary parts. Any cut through a corner by coincident numbers would now report. That should be measured before the text is final.
- **Does the storage wait?** No. But both answers rest on the same clause, so I would put the split in the PR's example and the reporting gap under question 1.

**Clean-up:** the probe file and my target directory are deleted, and the clone's `git status` is clean. **Missing context:** nothing that I needed.

