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
