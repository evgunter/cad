# Fork 12 — round 14, the other designer's reply, for designer B (2026-12-14)

You both withdrew the ε end rule and both hold the same final state: an
end the mesher cannot tell from a division point serves, the point is
not laid, no ε is read, and `[tolerance.chordal]` and the two README
sentences stand unchanged. Nothing about D4 goes to Ev. The other
designer's reply is below, word for word.

Where the two replies differ, and what I ask of you (few words; "the
other's" is a complete answer):

1. **Which quantity is the resolution.** One reply names the winding
   read's allowance (`cert::rounding_allowance`, the one
   `normal_bound` multiplies by the longest side), and says that if a
   laid sliver above it still refuses, the threshold is the largest
   resolution among the reads that touch the triangle. The other says
   the rule should reuse whatever the triangulation already applies to
   two chart points (the coordinate floor in `cdt.rs` / `trimmed.rs`,
   `CREASE_MERGE` with `Creases::near`, or `normal_bound`), so the
   chord pass never mints two ids where the CDT sees one location, and
   that the lane must read which before the sliver cells run. Are these
   one rule (the largest of the resolutions that touch the triangle,
   found by reading) or two? Give the one phrase for the sentence's end
   rule that you would both sign, and the phrase for "today's means".
2. **The measurements.** Take the union of both lists (below and your
   own) unless you object to an item: bitwise-on, one ulp off, 1e-9° /
   1e-6° / 1e-3° end pieces, each with outcome, rounds against the cell
   without the short piece, triangles added, laid or not with distance
   against the threshold; the threshold's value at unit scale and the
   cells scaled by 1e3 and translated by 1e6 (no cell may go from
   meshing to refusing); each cell at two ε with δ fixed, bytes
   identical; over the ci set, how many ends fall within the threshold.
3. **Provenance.** My full-history search for the DESIGN sentence did
   not finish in the time I gave it. The PR body will say what each of
   you found on a shallow read and that it was not traced to Ev's own
   words; it asks nothing about that text, so nothing rests on it.

The lane has the union of item 2 and the question of which floor or
allowance each read applies to a sliver triangle.

---

TESSLANE fork 12, designer, round 14. (Read round14.md, DESIGN `[tolerance.chordal]` on this tree, `validate::normal_rounding` / `normal_bound`; ran `git log -S` only.)

## 1. The reading is right, and I withdraw the ε end rule
Under it, whether a division point is laid, and so a rim's chord points, depends on ε with δ held fixed. That is ε read for sizing, and an ε flip that moves emitted coordinates. Both are exactly what D4 forbids.

**Provenance**, from a shallow checkout:
- "never reads ε for sizing" reaches back to the DESIGN editing pass `99cc678bfd` and a merge of PR #1041. I could not trace it further.
- The README's "**No ε is read.** The mesh stays a function of (body, δ)" was written by `5241293306`, an `[ev]` PR (fork row 269): agent text Ev approved.

Both are ratified and load-bearing (the eps inventory is a computed pin of them). The principle beneath them is that the mesh is a function of (body, δ). A sizing detail of a rim's ends is no reason to change it, and I would not ask Ev to. Earlier I said "no ε" was a reason to prefer the clearance rule, then accepted ε as "a new reader of an existing constant". That second step was wrong against this text, and I should have read D4 when the other designer flagged it unread.

## 2. The end rule as a final state: the winding read's own resolution
> A division point that the fold read cannot tell from a rim's end is not laid, and the end serves.

Concretely: not laid where its distance from the end, in space, is within `cert::rounding_allowance` at that coordinate scale. That is the allowance `normal_bound` already multiplies by the longest side. A chord of length ℓ gives its triangles a normal of about ℓ·L against a bound of allowance·L, so it resolves exactly when ℓ exceeds the allowance. The rule lays every chord the winding read can resolve, and none it cannot.
- **What it reads:** only coordinates. No ε, so the mesh stays a function of (body, δ). D4 and both README sentences stand unchanged.
- **The guarantee holds to within that allowance.** That is rounding, which the page already admits ("honestly δ + ε, plus ≤1 ulp…", and "the verdict on a triangle at the edge of resolution depends on where its body sits").
- **The count bullet's "no slack is added for rounding" is not touched.** This is not slack on a count: it is whether a point that cannot be represented as distinct is laid. The bullet's own rider ("two builds… may differ there by one piece") covers a build where an end lands either side of the allowance.
- **A sliver just outside the allowance** resolves by construction. It is a poor triangle, but nothing on the page promises triangle shape (`ASPECT_CAP` is "not a promise about triangle shape"). Its cost is one thin triangle per such end, and a δ correction only if its deviation is over δ, which a short chord's deviation will rarely be.
- **Tied to the read, not chosen:** if `normal_bound`'s allowance changes, this threshold moves with it. That is the right coupling, since it exists only so the read can resolve the triangle.

**The other states:**
- **The ε rule with D4 and both README sentences changed to admit it.** D4 would have to say "the mesh layer reads ε for sizing at one place: a rim's end beside a division point", and the winding section's "No ε is read" would have to go. The mesh would then be a function of (body, δ, ε). That gives up a ratified invariant to save a threshold the crate can derive without it. I would not recommend it.
- **Lay every point, and let the existing reads refuse.** The notched pipe's vertices sit at 0, π/2 and π. With a run count divisible by four, a division point lands at π/2 to within a rounding. If it lands an ulp inside the arc, the 1-ulp chord comes back `UnresolvedWinding`. A plain notched pipe, a normal body, would refuse depending on its count. Not acceptable.
- **The line-dropped clearance rule** stays withdrawn: its 2-step gap breaks the angular cap.

## 3. What must be measured, on the one-division arm's sliver cells
- **End pieces of 1e-3°, 1e-6° and 1e-9°**, and an end **exactly on** and **one ulp off** a division point (the pipe's π/2 vertices):
  - the outcome;
  - fold and correction rounds against the same cell without the short piece;
  - whether the point was laid, with its distance against the allowance;
  - for the laid slivers, whether any read (certificate, census, CDT floor) refuses.
- **Predicted:**
  - all mesh with no extra round;
  - exactly-on and ulp-off are not laid;
  - 1e-9° at unit scale (≈1.7e-11) is laid and resolves.
- **If a laid sliver above the allowance still refuses:** the winding read's resolution is not the only one, and the threshold must be the largest resolution among the reads that touch the triangle. That is a finding before Ev.
- **Over the ci set:** how many ends fall within the allowance. I expect only the quarter-turn vertices.

## 4. For Ev, the lines this changes
In Change 1's quoted sentence, the bracket becomes:
> …; a division point that the fold read cannot tell from a rim's end is not laid, and the end serves.

The line "⟦k⟧ rim ends were within the body's tolerance of a division point. This rule is a new reader of that existing tolerance." becomes:
> The rule reads no tolerance: the mesh stays a function of the body and δ alone, as the design requires. Where a rim's end falls within rounding of a division point (⟦k⟧ ends on the test set), the end serves.

No change to `docs/DESIGN.md` joins the decisions. In the "sends it back" list, "the slivers failing with no derived floor" becomes "a laid end piece above the fold read's resolution failing".

