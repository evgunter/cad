# Design: a tied vertex whose two faces meet at a crease on one side of the tie's plane

## For Ev

**Recommendation (likely).** Use one tie reading for every tied vertex, with its real criterion:
in each plane square to the ray, the two faces cross only if the parting points into the cone
between the first face's direction and the second face's direction reversed. The arm's present
"faces on opposite sides" premise is one case where that holds whatever the parting's sign. Here
the faces are on the same side, and the criterion still decides the pair. Two changes are needed,
and neither is enough alone:
1. **The reading.** `tied_parted` accepts the same-side case when the face whose tied side stands
   past the other's, along the parting, also leans further along it.
2. **The presentation.** A closed edge through the shared vertex becomes a corner at that vertex.
   The chart's lift picks the end; the key alone does not.

No ratified text changes. E7 says "second order where two faces … leave a shared edge or vertex
along one tangent ray". It names no sides. The opposite-sides premise is the code's choice only.

**Premise check.**
- The question is posed one level too low. The pair refuses because the arm's sufficient
  condition is being used as its definition. It is not a new body shape needing a new reading.
- The brief says no plane through P has the faces on opposite sides. That is not quite true here:
  the plane through the cap's straight edge, between the two faces, holds the cap on one side and
  touches the wall only at P (sure). That works only because the cap's side is straight. If both
  tied sides curve, no plane works. So a plane is the wrong tool, and the criterion below needs
  none.
- The presentation is half the problem. `through_of` says "a closed edge has no end to read
  through", but the ellipse 6v3→6v3 has two ends, both at P. The cell's lift tells them apart:
  the start is at chart corner (0,1) and the finish at (2π,1). `sharing` refuses an unshared curve
  beside a shared vertex because "a smaller cell may hold the vertex alone". That is false for a
  curve through the vertex, where no cell ever does. The seam drop is harmless: it splits the wall
  at P into two quarter pieces, one per tie (+ray and −ray), which is the split the reading wants.

**The criterion (sure, as geometry).** At a tied vertex, take:
- r, the ray;
- p, the tie's full parting (B's side's curvature vector less A's, square to r: tier 3's fact);
- h_A and h_B, the directions each face leaves its own tied side, square to r.

In the plane square to r at arc s, each face is to second order a ray: A's from its side's point
in direction h_A, B's from a point p·s²/2 away in direction h_B. Two such rays are disjoint
exactly when p lies outside the closed cone spanned by h_A and −h_B. Only the relative parting
enters, which is why tier 3's relative fact suffices and no separating plane is needed. In the
arm's terms, with T the plane of r and the parting:
- **opposite sides of T** (today's arm): h_A and −h_B are on one side of p's line, so p is
  outside the cone for either sign of p;
- **same side of T** (this body): p is outside iff h_B·p̂ > h_A·p̂. That is, the face whose side
  stands past along p̂ also leans further along p̂. Each face's lean along p̂ is the cosine
  partnering the sine `tied_side` already reads.

**Worked example (the witness).** Take A as the cap, whose tied side is the line, and B as the
wall, whose tied side is the ellipse. p̂ points from the line to the ellipse: into the cut plane,
toward the hole. Measured from p̂, the cap leaves at 168.5° and the wall at 78.5°. The sines are
0.199 and 0.980, matching the trace. The leans are cos 168.5° = −0.98 for the cap and
cos 78.5° = +0.20 for the wall. The wall leans further along p̂, so the faces are disjoint and the
pair is certified.

**The lookalike.** Keep the same first-order germs but bend the wall's edge the other way, toward
the cap. Then the ordering flips and the rays cross at distance about κs² from the ray: a real
self-intersection. The arm refuses it, decided. Today's arm refuses both bodies alike.

**Options as final states.**
- **(1) The general tie reading plus the join corner (recommended).**
  - It certifies every tied pair whose second-order germs are disjoint, on either side of T.
  - It refuses true crossings, and the degenerate cases:
    - p on the cone's edge (a sine of 0, already refused by `departing`);
    - h_A = h_B, faces tangent along the ray, which is the lens or kiss shape and not this arm.
  - It is one arm, as Ev ruled on 8059. Its set strictly contains today's set.
  - Cost of soundness: in the same-side case the bend's sign becomes load-bearing.
    `tied_parted`'s doc says "either strict sign of the bend parts the sides". That stays true
    only for opposite sides. The sign must be read from the sides' own jets, with tier 3's
    `toward` as a cross-check, never the source (pitfall 5 holds).
  - Reversible: the new branch is one disjunct in step 1.
- **(2) The join corner plus a "plane through a straight tied side" reading.**
  - It certifies this body, because the cap's edge is a line.
  - It refuses the same crease when both sides curve (a cylinder touching a cylinder's rim), which
    is valid.
  - It is a special case with its own guards, beside an arm that already holds the general form.
    Not recommended.
- **(3) A vertex analogue of `second_order_edge`.** The cap's carrier plane is ψ, and the wall
  touches ψ only at P, its ellipse side curving off at second order.
  - It certifies only where one face's carrier separates the whole cell. It fails for a crease
    opening past the carrier.
  - It ignores the tie, a second home for the same contact. Not recommended.
- **(4) Leave it refusing, typed.**
  - A valid body from a public door (a split) is refused, and every same-side crease with it.
  - Acceptable only as sequencing.

**Confidences.**
- The criterion is the exact second-order condition: sure. A two-line computation gives
  μ = ε·sin α / sin(β−α), positive iff β > α.
- Same-side with the opposite ordering is a real crossing: sure, within the germ model. The rays
  are transverse, so the crossing is robust to higher-order terms.
- The margins: likely. The first-order gap becomes the dihedral between h_A and h_B, read as the
  lean difference levered at the tie's arm; it replaces today's sum of sines. The second-order gap
  stays the sagitta at the arm. The proof is the lane's, under dual review.
- Beyond this row the presentation change unblocks only closed edges through a shared vertex:
  likely.
- How many census bodies the same-side disjunct moves: unsure. It is not measured.

## For the orchestrator

- **No probe was built.** The criterion is derived on paper (two rays in the cross-section).
  Before dispatch, measure how many refused ties are same-side: put a TMP probe on `tied_parted`
  step 1 across the census and the tour.
- **Error in the brief.** "No plane through P with the faces opposite" is false for this body (see
  the premise check). It does not change the answer.
- **Implementation notes for the lane.**
  - `tied_side` gains the leaving direction's signed component along `tie.parting_dir`, read over
    the rectangle as an enclosure, the same way the sine is.
  - Step 1 becomes: opposite sides, OR same sides with
    (y.lean − x.lean) · sign(y.bend − x.bend) decided > 0. Both signs are read from the pieces.
    The bend sign must agree with `toward`, or the arm refuses.
  - Step 2's `parts` on the summed sines is the opposite-sides form of the first-order gap. The
    same-side form is the lean difference. One helper should state both as the dihedral between
    the faces' directions.
- **Pitfalls from `briefs/second-order-arm.md` that apply.**
  - Pitfall 3: the trace shows `bend` unbounded (−inf..inf) in some cells. The new disjunct must
    split there, not refuse.
  - Pitfalls 1 and 5 are unchanged: lever at the tie's arm, and take the direction from the fact.
- **The 2026-12-04 class "relaxing a refusal can reopen a hole".** Today the opposite-sides
  refusal stops:
  - same-side crossings, which stay refused, decided;
  - near-tangent faces along the ray (the lens or kiss), which stay refused because the lean
    difference is not decided past the band.

  I found nothing else it covers. A reviewer should ask that question again with the census
  probe's same-side list in hand.
- **Presentation.**
  - `through_of`/`corner_of` should take a closed edge's end at the vertex from the lift: which
    parameter end lies at the cell's corner. They should not refuse on `ends[0] == ends[1]`.
  - `sharing`'s refusal should not fire when the unshared curve passes through the shared vertex.
    That case is the corner.
  - The measure branch's reverted join reading (84b7973b) is the starting point.
  - The cap is sometimes presented as a `Pair` of points. `tied_side` reads only `Zero::Point`.
    Check that every cell near P presents the cap as a `Point`, or that `Pair` pieces are split.
- PR 8191's body was not read.
