TESSLANE fork 12, designer, round 14. (Read round14.md and DESIGN `[tolerance.chordal]` in my checkout; ran `git log -S` for provenance; nothing else run.)

**1. Your reading is right, and the ε end rule is mine to withdraw.** Under it, whether a division point is laid on a rim depends on ε with δ held fixed: that changes the rim's chord points and its piece count, which is ε read for sizing, and an ε flip moves emitted coordinates. It contradicts `[tolerance.chordal]` and both README sentences as they stand. I said in round 8 that I had not read DESIGN's rule for a new reader of ε and then carried the rule for six rounds without reading it; that was the gap.

*Provenance.* I could not trace it to Ev's words. In this checkout `git log --all -S'never reads ε for sizing' -- docs/DESIGN.md` ends at a merge of 2026-08-26 (PR 1041, where the history is grafted) and an agent editing pass of 2026-09-04; "an ε flip can never move emitted coordinates" the same. The README's "No ε is read" in the winding section arrives in a commit titled `[ev] mesh: every triangle has a winding…` (2026-11-14, fork row 269), and "no ε is read" in the count bullet in an agent commit of 2026-12-07. So: agent-written, at least one of them through an `[ev]` PR, none shown to be Ev's own sentence. I weigh it heavily all the same. What it protects is that a mesh is a function of (body, δ); that is a property users and the byte pins rely on, not a wording, and an end-of-rim corner case is not a reason to give it up.

**2. The end rule as a final state.**

- *The ε rule, with D4 and the two README sentences changed to admit it.* The mesh becomes a function of (body, δ, ε). D4 would have to say "never reads ε for sizing, but for a rim's end beside a division point", and the #896 guard's promise (an ε flip cannot move coordinates) would be false for any body with a vertex on a quarter turn. I do not recommend it and would not put a change to D4 before Ev for this.

- *The end serves within the mesher's own resolution; no ε.* This is the state I now hold. An end that the mesher's coordinate resolution cannot tell from a division point serves as that point, and the point is not laid. The page already has the idiom and its consequence: the winding read's allowance "scales with the coordinates, so the verdict on a triangle at the edge of resolution depends on where its body sits". Then:
  - *the guarantee clause holds to that resolution:* the nearest lattice line stands inside the end chord's span by less than the mesher can resolve, and a node there cannot be read as folded by a read with that same resolution;
  - *a sliver just outside the resolution* is, by the definition of the threshold, a chord whose triangles the winding read can resolve. It costs one very thin triangle pair per such end. Whether the certificate or the correction then does anything silly with it is the thing to measure;
  - *the texts above stand unchanged.* The mesh stays a function of (body, δ). No inventory line. The count bullet's remark that two builds differing by a rounding may differ by one piece covers the threshold exactly.
  What I have **not** read is which existing quantity this should be. The other designer cited the coordinate floor in `cdt.rs` and `trimmed.rs`; `trimmed.rs` also has `CREASE_MERGE` (2^-40) with `Creases::near` and `snap`, and `validate::normal_bound`. The rule should reuse the one the triangulation already applies to two chart points (if the CDT would treat the end and the division point as one location, the chord pass must not mint two ids there), not introduce a fourth. That is a read for the lane, before the arm's sliver cells.

- *Lay every division point inside the arc and let the existing reads refuse.* An end bitwise equal to a division point is fine (the point is not strictly inside the arc, nothing is laid). An end one ulp off, which is what the notched pipe's π/2 vertex is, gets a chord one ulp long: two ids at one position, and I expect `UnresolvedWinding`. That refuses a normal body, one already in the ci set. Not acceptable as the rule; useful as the control that shows the end rule is needed at all.

**3. What must be measured**, on the one-division arm, the resolution rule against lay-everything:
- an end bitwise on a division point: nothing laid, meshes as an aligned rim, under both;
- an end one ulp off (the pipe's vertices as they are): the resolution rule serves; lay-everything, I predict `UnresolvedWinding`;
- end pieces of 1e-9°, 1e-6°, 1e-3°: for each, which side of the threshold it falls, the outcome, fold and correction rounds against the same cell with no short piece, and the triangles added;
- the threshold's value on the unit-scale body, and the same cells scaled by 1e3 and translated by 1e6: the verdict may move with position, as the page says, but no cell may go from meshing to refusing;
- the guard `[tolerance.chordal]` asks for: each of those cells meshed at two values of ε with δ fixed, bytes identical. This is the direct test that the rule reads no ε.

**4. `For Ev`, the lines this changes.**

In Change 1's sentence, the end rule becomes:
> …together with its own ends, an end that the mesher's coordinate resolution cannot tell from a division point serving as that point, which is not laid; …

Under "What it costs", the second item is replaced whole:
> *A rim's end beside a division point.* Where an end stands closer to a division point than the mesher can resolve, the end serves and the point is not laid: ⟦how often, over the test set⟧. This reads the mesher's own coordinate resolution, the same that decides a triangle's winding, and no ε: a mesh stays a function of the body and δ, as `[tolerance.chordal]` rules, ⟦checked by meshing the affected cells at two ε, bytes identical⟧.

Struck: "This adds a line to the pinned ε inventory", and the eps inventory from the list of ratified text the PR touches. Nothing is asked of Ev about D4.

In "Brackets that mean another round", replace "the end rule needing a floor that is a fraction of a step" with: "the resolution rule leaving any sliver cell refusing or taking rounds, or bytes differing between two ε".

## For the orchestrator
- This sits on top of my reply to addendum 14, which still stands: I predict the one-division arm refuses the two-rim body at tube 0.05 because a rim's end with no lattice line folds against a lattice row. If rim ends become lines shared across a run, ends meet ends on other rims, and the no-ε resolution rule is then needed between two ends as well as between an end and a division point. It is the same rule; it just has more work.
- The lane should say which existing floor or bound it used for the threshold and where it lives, so the README can name it as the current means.
- Provenance of the three sentences should be traced on a full clone before the PR body says who wrote them; mine is a shallow read.
