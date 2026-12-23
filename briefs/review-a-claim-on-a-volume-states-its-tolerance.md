# Review brief: PR 10159, a claim on a volume states its own tolerance

- **The PR:** 10159, branch `scalar/a-claim-on-a-volume-states-its-tolerance`, FROZEN HEAD `2bc0b9ed40f4f74ffa6564143b31824bf0c0061a`. Diff: `git diff a609516744de2b2aeea7181bb5c5b07b39aa3d29...2bc0b9ed40f4f74ffa6564143b31824bf0c0061a`; compare with main at `a609516744de2b2aeea7181bb5c5b07b39aa3d29`. The PR body is the author's account, and what it says ran is a claim.
- **Unit row:** `work/scalar/a-volume-relation-is-held-against-epsilon-as-a-mean-thickness.md`; its *Done when* is the list.
- **Implementer brief**, on `scalar/briefs`: `a-claim-on-a-volume-states-its-tolerance.md`. The candidate for δ that it names is **false** (the author disproved it). In its place a true bound was approved, below.
- **Tier:** SINGLE, letter M, FULL. "Holds" is a promise about every body within ε, so a δ that is too small is a silent wrong claim.
- **Ratified text:** `docs/DESIGN.md` `[tolerance.measure]`, `[tolerance.recourse]`, `[verdicts]`, `[verdicts.bound]`; `crates/geom-core/README.md` DL5.2 (a bound decides at `f64` or rides a margin as its allowance). Ev's reasons are in PR 10110's comments.
- **Your rows** go on `scalar/review-volume-tolerance`, pushed. Commits there carry no trailer of any kind, the attribution lines of your session's reminder included. Your report names no model.

## What it does

Take every body that could be had by moving this one's boundary points by less than ε. A claim on its volume *holds* if none of them is past the bound by more than the claim's stated tolerance, *fails* if all of them are, and is otherwise undecided. The means: widen the certified enclosure by δ, a bound on what such a move can change, and read the widened enclosure alone.

**δ** (`geom_brep::boundary_move`, whose module docs argue it): what lies within ε of the boundary on one side, counted by nearest points. A nearest point inside a face stands under the face's normal, and those points are bounded by the face's own curvatures; one on an edge is in a tube about it. A spline face's curvature is not read: its chart is cut into parts whose normals stand near one axis, and what leans past a part's border is an upright cylinder carried along it; a part with no such axis is held in a ball. The orchestrator has read the argument once and found no gap, which is one reading and not a proof.

## Claims to falsify

Each is my belief about the head, not a finding. The first two matter most.

1. **δ bounds what the move can change, for every body the gate accepts.** Start from the statement that is needed, the volume of the points within ε of the boundary, on either side. Try: a hair whose sides stand K·ε apart; a wire and a ball of radius 10ε; a wide flat tetrahedron; a corner of many edges, sharp or reflex; an edge where the faces fold back; a cone's apex and a pole; a torus near its spindle, where one curvature changes sign; a spline patch with a cusp, a fold or a normal that turns past a right angle; an edge of a spline whose length is itself an estimate. A body for which the computed δ is smaller than the true change is a MAJOR.
   In the argument itself, try hardest: that the change is no more than one side's neighbourhood; that `q` stands *above* the part at the point under it, also where a part is charged at an angle over 45° (it can be, when the parts run out); the border's cylinder, and which borders a trimmed face has; that every vertex ends an edge; a spline face that covers a small piece of a large chart; and an `Approx` surface.
2. **Every number in δ is an upper bound, rounded up**: areas, lengths, curvatures and `cosθ` at the end that makes δ larger, at `f64` and at `Interval`. An `f64` quadrature is not an upper bound.
3. **δ never becomes a `T`.** At a dual a claim is now its base's (`AtRestPolicy::claim_at_base`): is that right, and does it move an answer that anyone reads?
4. **Holds, fails and undecided are read as the clause says**, for `≤` and `≥`, at a tolerance of zero, and at an exact tie. A negative or NaN tolerance refuses, typed, in Rust and in Python.
5. **An undecided claim's least tolerance is right**: stated again with that tolerance, the claim holds; a little under it, it does not. The same for the ε that it offers, where it offers one.
6. **The two undecided ends are told apart**: *the model does not fix the volume finely enough* only where no narrower enclosure could decide, and *the refinement stopped first* only where one could. The walk stops at the first moment that it can, and not before.
7. **The log**: the claim is a named decision, recorded at each round that it is asked, alike at `f64` and at a point `Interval`. Over a box, a leaf certifies where every member answers alike.
8. **Callers that widened by hand** state a tolerance now. For each, was the number moved, and is the claim still the one that its author meant? A caller that was given a tolerance to make it pass is a finding.
9. **The empty body, and a containment with its ends reversed**, answer by comparing numbers. No quotient by an area is left.
10. **The words a user reads** offer what `[tolerance.recourse]` allows: name the least tolerance, and do not tell the user to change the kernel's ε where that would not help. The recourse roster lists each.
11. **The cost**: what δ adds to a claim on a body of many spline faces, against main.
12. **The rows can go red**: δ as `ε·A` alone, the edges' part dropped, the balls dropped, `cosθ` taken as 1, the tolerance ignored, and Holds and Fails swapped at the tie.

## Out of scope

How a length and a clearance meet their bound (another unit). `Settle::Sign` and `Settle::Resolution`, unless this changed them.

## Running things

- The author's own long test runs go on beside your review, and the body's Verification section is empty until they end. You need not run the whole suites again: run what bears on a claim.
- The base is main of this evening. Where a red looks like nothing of this PR's, run it on the base before you call it the PR's.
- Do not wait for hosted jobs. The common brief says which suites to leave out.
- Aim to report within about an hour and a half. If a claim is not settled by then, say so and what would settle it.
