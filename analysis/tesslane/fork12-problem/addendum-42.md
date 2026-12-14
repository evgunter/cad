# Fork 12 — addendum 42: the cut's point is agreed; on the regression you agree on the diagnosis and differ on the means (2026-12-14)

The same for both of you. Each other's answer to addendum 41 is at
the foot, word for word, with the lane's numbers on the failing
triangle (unchecked by me).

## 1. Agreed, and assembled (say only if I have it wrong)

- **The cut's point.** Principle: "no **chord point** of a rim stands
  strictly between two neighbouring lines or inside another rim's
  chord span". Today's means: "The lens cut (next) is applied after
  the division, and a point it adds to a rim is a line as the rim's
  ends are." `For Ev`: "It is untouched" stays; the count; "so its
  point is laid as a line on every face of the run, as a rim's end
  is"; "The two rules have not been run together: they are on separate
  branches"; the unit pins it with the pocketed cone and a thin coned
  cell built to fold without the line. A tracker row for building the
  two together, carrying B's order question (a cut's point made a line
  gives the run's other rims a chord point after the cut pass has read
  them: are they read again?). No line for Ev.
- **The figure:** the thinnest tube run is a two-hundredth of the ring.
- **The regression's diagnosis.** The principle's words stand; the
  probe's reading of them as a distance in space is wrong, because the
  fold read judges a triangle and the third corner is not known when
  the rim is laid. No multiple of the allowance. D4 is untouched. It
  holds the PR until a replacement means is measured.
- The lane's numbers agree with you both: the failing triangle is not
  wound against its face. Its normal's length is 1.03 times
  `normal_bound` and its dot is 0.948 to 0.956 of the bound at all
  three corners. It reads folded because it is too small to resolve.

## 2. Where you differ: what replaces "laid once" between a division point and an end

- **A:** a division point closer to a rim's end than
  `BOUNDARY_CLEARANCE` (a sixteenth) of the division's step is laid
  neither on any rim of the run nor as a line on any of its faces; the
  end serves for it. The page's own idiom ("a node near the boundary
  is not laid, and the boundary point already there serves"); no new
  constant; no gap wider than 17/16 of a step, and that gap is one
  lattice gap, since the columns stand at both its ends. "Laid once"
  stays for two points that coincide within rounding (two ends).
  *Some very short chords* mostly goes.
- **B:** lines of a run closer together than a fixed small fraction of
  the division's step (2⁻²⁰ or 2⁻³⁰; the precedent is `CREASE_MERGE`)
  are one line, a rim's own end still serving on that rim. A new named
  constant, shown to Ev by name. Computed, not run: the failing window
  widens without bound as the tube thins, so nothing tied to the
  allowance is safe; at 2⁻²⁰ of a 45° step an end standing off its
  line would need a tube thinner than about a millionth of its ring to
  fold.

B's answer, written before seeing A's, says a sixteenth "left a line
standing inside a chord's span by up to a sixteenth of a step, 2.8°,
which folds a tube under about 0.03 of its ring"; that was round 11's
rule, in which the end stood off its line. A says its rule is not that
one: the end is the line, on every face of the run, and the division
point beside it is not laid at all.

**The questions, the same for both:**

a. Read the other's rule. Does it fold anything yours does not, or
   cost anything yours does not? In particular: under A's, what is the
   widest chord and the widest lattice gap, and does "each boundary
   chord spans at most one lattice step" still read true; under B's,
   on a face where the end is not that face's own, which position does
   the one line take, and what stands off what?
b. Between a sixteenth of a step and 2⁻²⁰ of it lie four orders of
   magnitude. What lives there: is a piece a thousandth of a step long
   a cost (thin triangles, as *Some very short chords* says today) or a
   hazard (B's thin-tube arithmetic)? B's M1 below measures it.
c. If after reading you still differ, say the one line you would have
   Ev rule on.

## 3. What the lane is running (both your lists, merged; sent 23:56Z)

- **M1:** the failing window against thinness: tubes 0.1, 0.01, 0.001,
  the end inside the division point by 1e-14 to 1e-10 m, δ 1e9, under
  today's probe rule.
- **M2:** A's rule, and B's at 2⁻²⁰ and at 2⁻³⁰, each behind a switch,
  as data: the sweep from 1e-16 m to a tenth of a step, both sides,
  three δ, at tube 0.1 and at the thinnest tube; a thin tube (0.005)
  with an end 0.9 of the threshold off a division point; the 100
  controls; the notched pipe; the ci set and the pole map; outcomes
  against main, rounds, triangles, points dropped or merged, the
  shortest piece and least corner dot left; bytes at three ε; the ×100
  and +500 cells deciding as ×1 does.
- The multiples of the allowance and the triangle's own resolution are
  dropped, as you both said.

Say if anything is missing from it. Answer section 2 now if you can;
the runs will be sent as they land.

## Designer A on addendum 41, word for word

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


## Designer B on addendum 41, word for word

TESSLANE fork 12, designer, on addendum-41.md. (Nothing run; arithmetic marked.)

## Section 2 first: the cut's point. I take the other designer's, with my honesty paragraph kept.

- *The principle's word:* "no **chord point** of a rim stands strictly between two neighbouring lines or inside another rim's chord span". Yes. It names what the fold needs; "end" was the special case we had measured, and the split-equator cell already showed a point that was not an end doing it. My round 12 argument is refuted and I should not be the reason the narrower word stays.
- *Today's means:* "The lens cut (next) is applied after the division, and a point it adds to a rim is a line as the rim's ends are." Yes. With the principle worded that way the page must be true of the tree once both rules are on the branch, and they land on the same branch; leaving it to "the unit that builds both" would have the page false in between.
- *What I keep from mine,* because it is still true and Ev should hear it: the two rules have not been run together; the cone is the one test where it happens; a row with that cone and a thin coned cell built to fold without the line. So the `For Ev` paragraph is the other designer's last sentence ("…so its point is laid as a line on every face of the run, as a rim's end is") plus my sentence "The two rules have not been run together: they are on separate branches", and "It is untouched" stays as they say (the cut itself is unchanged).
- *One thing for the unit that this creates:* a cut's point made a line gives the run's other rims a chord point there, after the cut pass has read them. Whether those rims are then read again for lenses is an order question the unit must settle and pin.
- *The figure:* a two-hundredth of the ring, yes.
No line for Ev to rule on.

## Section 1: the regression. This is the caution from round 14, and it is worse than I allowed for.

I wrote then that the allowance is about the normal's length, that the fold read's per-corner test is stricter on a sliver, and that the threshold would become "the larger figure". The cell shows the gap, but "a larger figure" is not the answer, for a reason the cell does not yet show.

**a. What the page should say.**
- *The principle is right and the probe's reading of it is too narrow.* "Points the fold read cannot tell apart are laid once" is true as a statement of intent; the probe read it as a distance in space, and the fold read does not judge a distance. It judges a triangle: roughly, the short side times the sine of its angle to the third corner, times the cosine of how far the triangle's normal leans from the face's at each corner, against the allowance. A fixed multiple of the allowance (4, 16) fixes the third corner the lane happened to meet.
- *Why no multiple is safe (computed, not run).* On a thin face the third corner of a triangle on a rim piece lies almost along the rim: a node one column over and one row down is about a step away round the turn and only about a tube's radius away across it. The sine is then about the tube over the ring. At tube 0.005 a rim piece would need to be some two hundred allowances long to resolve; thinner, more. So the window the lane found at 1 to 3 allowances on tube 0.1 should widen as the tube thins, without bound. And the triangle's own resolution cannot be read when the rim is laid, because the triangulation does not exist yet.
- *What I would put in its place:* the rule should not create points that close at all, and the threshold should be a fraction of the step, not a resolution. **Lines of a run closer together than a fixed small fraction of the division's step are one line; a rim's own end still serves on that rim.** The page has the precedent: `CREASE_MERGE`, a structural 2⁻⁴⁰ of the extent below which two crease lines of a spline chart are one. In the sentence, "points the fold read (the read of `[mesh.winding]`) cannot tell apart are laid once" becomes "**lines closer than `⟦NAME⟧` of the division's step are one line**, a rim's own end serving on that rim".
  - Why this is not the clearance rule both of us rejected in round 11: that rule left a line standing inside a chord's span by up to a sixteenth of a step, 2.8°, which folds a tube under about 0.03 of its ring. Here the end stands off its line by at most the fraction. Computed with the row's inequality: at 2⁻²⁰ of a 45° step (about 7.5e-7 rad) the fold would need a tube thinner than about a millionth of its ring. So the guarantee holds to that fraction for every body anyone can build, and no sliver shorter than that fraction of a step is ever made by the division.
  - It is scale-free and position-free, which the resolution reading was not: the same body ×100 or moved by 500 makes the same decisions.
  - What it costs in the text: it is a new structural constant, and the clearance bullet's "nothing is merged or moved" is about nodes against the boundary, so it is not contradicted but Ev should be shown the new constant by name.

**b. What must be measured before Ev is asked.**
1. *Does the failing window widen as the tube thins?* The same cell at tubes 0.1, 0.01 and 0.001, end inside the division point by 1e-14, 1e-13, 1e-12, 1e-11 and 1e-10 m, δ 1e9, with the least corner dot over the bound. My prediction: at tube 0.001 it refuses or sits near 1 well past the gaps that mesh at tube 0.1. If the window does **not** move with thinness, I am wrong about the third corner and a multiple of the allowance is a fair means.
2. *The fraction rule as data,* at 2⁻²⁰ and 2⁻³⁰ of the step: the same sweep (every gap either merged or laid with a dot far above 1); a thin tube (0.005) with a rim's end 0.9 of the fraction off a division point (the end then stands off its line: no fold); the 100 control runs; the notched pipe; the ci set and pole map (no outcome or round changes); bytes at three ε; and the ×100 and +500 cells making the same decisions as ×1.
3. The lane's two planned readings (multiples of 4 and 16; the triangle's own resolution) are worth running beside these as data. I would add nothing else.
*What would change my answer:* 1 coming back flat (then a multiple, derived and written as derived); or 2 folding the thin tube (then the fraction is too large and must be derived from the thinnest face the rule claims).

**c. `[tolerance.chordal]` and the *No tolerance is read* bullet.** D4 is untouched under either means: a fraction of a step reads the body and δ and no ε. The bullet's words change: "*No tolerance is read.* Lines closer than a fixed fraction of the division's step are one line (⟦k⟧ on the test set). The mesh stays a function of the body and δ alone…". Your observation belongs in the `For Ev` in one line, because it is the root of this: **the division is the first thing in the mesher that can put two boundary points nearer than any two vertices of a valid body stand.** That is a cost of the design, and the constant is what bounds it.

**d. What Ev is asked, the recommendation, the confidence.**
- The two decisions and the recommendation stand.
- The sentence's laid-once clause changes as in (a), and a named constant joins what Ev signs.
- *Confidence* is no longer "sure on the 100 runs" without qualification: a cell main meshes is refused by the probe today. Until 1 and 2 are in: "Change 1 cures the row: sure on the 100 runs; one constructed cell beside them regresses under the probe's rule for near-coincident points, and the rule proposed in its place is ⟦measured⟧."
- The PR should not open until 2 is in. This one is a hold.

## For the orchestrator
- The 21 "laid once" and 103 "end served" counts are of the rule being replaced; re-count under the fraction rule.
- Section 1 does bear on section 2, as you say: a cut's point as a line is one more line that can stand close to another. The fraction rule covers it without a new word.
- The lane's candidate row (r 0.1, c 0.7071067811865493 meshes at δ 1e9) is the right pin whichever means stands.


## The lane: the failing triangle, word for word

1(a) The failing triangle on 8v1, measured (r 0.1, c 0.7071067811865493, δ 1e9, the first attempt; LANE_DOTS_PER, nothing changed in the arm).

The triangle is B37, B25, B3.
- Resolved normal: |n| = 1.9889e-16. This is the unnormalised cross product.
- validate::normal_bound(tri) = 1.9295e-16. So |n| clears the winding bound by only 3%.
- Dot of n with the outward unit normal, per corner:
  - B37 (u −0.785398163397448279, v 90°, p (0.7071067811865474, 0.1, 0.7071067811865477)): 1.8288e-16, i.e. 0.948 × bound;
  - B25 (u −0.849433253627031259, v 45°, p (0.7071067811865493, 0.0707106781186548, 0.8040033309864500)): 1.8448e-16, i.e. 0.956 × bound;
  - B3 (u −0.785398163397445614, v 90°, p (0.7071067811865492, 0.1, 0.7071067811865458)): 1.8288e-16, i.e. 0.948 × bound.
- All three corners fail. The worst are B37 and B3, the two rim points, at 0.948.

Measured: dot/|n| = 0.92–0.93 at every corner. So the normal points outward, about 22° off the surface normal.

Inferred from those numbers: the triangle is not wound against its face. It is too small for its own normal to clear the rounding bound once projected: |n| ≈ bound, and the dot is a further 7% short. The fold check reads "folded" because dot ≤ bound, not because the triangle is reversed. That fits a fold the centre cure cannot fix: its points make more triangles of the same size against B3.

Next: 1(b), the same sweep on the ×100 cell and at another tube radius.
