TESSLANE fork 12, designer, on addendum 41. (Read addendum-41.md. Nothing run; one argument below is mine and unmeasured.)

## Section 1: the regression

**a. The principle is right and the means is wrong: today's means changes, and no word of the principle.** "Points the fold read cannot tell apart are laid once" names the right judge. But the fold read judges *a triangle*, not a pair of points: a sliver with side s and far corner at height h resolves only when s·h exceeds the allowance times the longest side, so whether it resolves depends on the third corner. That corner is not known when the rim is laid. No distance fixed at laying time can be the fold read's resolution, which is why 1.5× folds, 4× passes at 1.39, and the lattice node pairs fail with no rim piece at all.

So I would not tune a multiple of the allowance; it would be a tolerance under another name, chosen from this cell. I'd take the idiom the page already uses for exactly this problem, the clearance bullet ("a node near the boundary is not laid, and the boundary point already there serves"):
> **a division point closer to a rim's end than `BOUNDARY_CLEARANCE` of the division's step is laid neither on any rim of the run nor as a line on any of its faces: the end serves for it.**

Under run-wide end lines the end is already a line on every face and a chord point on every rim. So dropping the near division point everywhere leaves no gap wider than 1 + 1/16 of a step, and the end-piece and column-gap slivers between a division point and an end cannot arise at all. This is not the line-dropped rule I withdrew in round 12: that one kept the end off the other faces and left a gap of two steps. "Laid once" stays for what it is still needed for: two points that coincide within resolution (two ends, the pipe's π/2 pair). Two ends are vertices of the body, and their separation is the body's own geometry, which validation answers. It reads no ε, and the mesh stays a function of (body, δ).

On the step bound: a chord from the end to the next division point spans at most 17/16 of a step, but it spans exactly one lattice gap, since the columns stand at both its ends. So "each boundary chord spans at most one lattice step" holds of the gap, and the certificate decides as it always does. I would not inflate n to cover the sixteenth. (Unmeasured; the run below decides it.)

**b. What to run, instead of the two readings asked:**
- that rule on the near-threshold sweep: the end at g from 1e-16 m to a tenth of a step, both sides of the division point, δ 1e9, 1 and 0.1; then the 100 controls, the ci set and the pole map;
- report outcomes, rounds, triangles against main, the count of division points the rule drops, and the shortest piece and the least corner dot that remain (now only end against end).

**What changes my answer:**
- any cell in the sweep refusing where main meshes;
- correction rounds rising past the bounds where the wider gaps sit;
- triangles past the bounds.

If the run shows that, I'd want the triangle-resolution reading run next, not a multiple.

**c.** It does not touch D4: no ε is read, and the threshold is a fraction of the step, as the clearance bullet's already is. The "No tolerance is read" bullet stands, with its laid-once line rewritten: "a division point within a sixteenth of a step of a rim's end is not laid; the end serves (⟦k⟧ on the test set); points that coincide within the fold read's rounding are laid once (⟦k⟧)". **"Some very short chords" mostly goes:** no piece between a division point and an end is under a sixteenth of a step, and what remains is pieces between two of the body's own vertices. On your point that the division is the first thing that can put two boundary points nearer than a valid body's vertices: under this rule it no longer can, between a division point and an end.

**d.** No change to the two decisions or to the recommendation. Confidence stays "sure on the 100 runs" for the cure. "Its cost elsewhere" waits on the re-run. **This regression is a send-back by our own bar** (a face that meshes today refuses), so the PR waits for the re-run under the new means.

## Section 2: the cut's point

**I hold A on the page, and take B's honesty on the `For Ev`.** B's argument that the two rules have never been run together is a fact, and it belongs in front of Ev. It is not a reason for the page to permit a shape that cell A measured folding.

With section 1's rule the extra-line worry is closed too: a cut's point made a line is treated as an end is, so a division point within the clearance of it is not laid, and no new sliver arises.

So:
- **Principle:** "no **chord point** of a rim…".
- **Today's means:** "…a point the lens cut adds to a rim is a line, as the rim's ends are".
- **`For Ev`:** B's paragraph, with its last sentence changed:
  > …is laid as a line on every face of the run, as a rim's end is; the two rules have not been run together, and the unit that first builds them both pins it with that cone and a thin coned cell built to fold without it.
- **Tracker row:** B's line.

**If we still differ, the one line for Ev:**
> Is a point the lens cut adds to a divided rim a lattice line, as a rim's end is (both designers agree the shape it otherwise leaves folded the face across a shared rim in one measured cell), or left for the unit to decide when it first builds the two rules together?
