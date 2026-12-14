TESSLANE fork 12, designer, round 14 continued. (Read round14-other-for-B.md; read `cdt.rs`'s "The coordinate floor" module note and `validate::normal_rounding` / `normal_bound`; nothing run.)

**1. One rule, and I take the other designer's.** I asked for "whatever the triangulation already applies to two chart points" without having read it. Having read it: the coordinate floor in `cdt.rs` is not a nearness test. It moves a coordinate too small for the triangulator to accept onto 0.0 and "moves nothing else"; two chart points a rounding apart stay two points above it. So the CDT has no notion of "one location" that would catch an end one ulp from a division point, and my worry (two ids where the CDT sees one place) does not arise from it. The read that cannot tell the two apart is the winding read, exactly as the other designer says: `normal_bound` is `cert::rounding_allowance` at the triangle's coordinate scale times its longest side, so a chord shorter than that allowance gives a normal the read cannot resolve. Their fallback (the largest resolution among the reads that touch the triangle, if a laid sliver above the allowance still refuses) is the right form of what I was reaching for, found by measurement rather than assumed.

The phrase for the sentence's end rule, signed as the other designer wrote it:
> a division point that the fold read cannot tell from a rim's end is not laid, and the end serves.

For "today's means" (in the unit's docs and the PR body; I would keep the symbol out of the README sentence, which already names the read):
> today: a division point whose distance from the end, in space, is within the fold read's rounding allowance at those coordinates (`cert::rounding_allowance`, the factor `validate::normal_bound` applies).

One caution that the measurement covers: "resolves exactly when the chord exceeds the allowance" is about the normal's length. The fold read also needs each corner's dot to clear the same bound, and on a sliver whose far corner is nearly in line that is a stricter test. If a laid sliver just above the allowance comes back folded or unresolved, that is the case, and the threshold becomes the larger figure, as they say.

**2. The measurements:** the union, no objection. One item to make sure survives the merge: for each laid sliver, the three corner dots against the bound, not only the outcome, so a near-miss is visible even when the cell meshes.

**3. Provenance:** agreed as you put it. Nothing is asked of Ev about that text, so the PR body says what each shallow read found and that it was not traced to Ev's own words.

**`For Ev`, the end-rule lines, now identical to the other designer's.** In Change 1's sentence: "…together with its own ends; a division point that the fold read cannot tell from a rim's end is not laid, and the end serves; …". Under costs: "The rule reads no tolerance: the mesh stays a function of the body and δ alone, as the design requires. Where a rim's end falls within rounding of a division point (⟦k⟧ ends on the test set), the end serves." My wording of those two passages from an hour ago is withdrawn for theirs.

## For the orchestrator
- With this the two designers hold one text again, end rule included. What is open is not between us: my prediction on addendum 14 (the two-rim body at tube 0.05 under one division), which the lane is to report first.
- If that prediction holds and rim ends become lines shared across a run, this same end rule is what decides two ends a rounding apart on a third rim (the pipe's vertices an ulp apart on one ruling). It needs no change for that; the measurement should then include that pair.
