# Closed-curve crease at a tied vertex: what certifies it

## For Ev

**Recommendation (likely).** Don't add a "same side" variant of the tied-vertex plane. Read this pair
with the **carrier arm at second order**:
- One face's own carrier (the surface it lies on) is the separator.
- The other face's corner at the vertex leaves that carrier at first order across its free side, and
  curves off it past the band along its tied side. The curvature is levered at the tie's arm, which
  is tier 3's.

This is the edge half's reading (`second_order_edge`: carrier plus `curving`), applied to one side of
a corner instead of a whole wedge-0 edge. So the vertex half and the edge half become one arm. Here
the bore wall's cylinder is the separator, and the cap's corner is read against it:
- across the cap's free side, sine 1, at first order;
- along its edge line, which is tangent to the cylinder at P, at second order: relative curvature
  2/m, outward.

The wall needs no presentation, which is the part that fails today.

**Premise correction (sure).** The brief says no plane through P has the faces opposite. That is
wrong. Many planes through the ray separate them:
- the cap's own plane y=1;
- the plane normal to tier 3's parting (sines 0.199 and 0.980, to opposite sides, in the parting's
  order);
- any plane whose normal lies in the quarter turn between the two faces.

Only one plane has both faces on the same side: the cut plane, the plane that `tied_parted` builds
from the ray and the parting. So the failure is the arm's choice of plane, not the absence of one.

**What the issue is evidence of (likely).** `tied_parted` encodes one case of a condition it does not
state. Model the slice square to the ray at second order:
- each face is a half-line leaving its tied side in direction w (w_X, w_Y);
- the tied sides stand apart by tier 3's parting d, times s²/2.

The pair meets only at P, at second order, exactly when d lies outside the cone spanned by w_X
and −w_Y. `tied_parted` certifies only the part of that set where both faces straddle the plane that
holds d.

A plane-geometry fact settles the rest. Whenever d is outside that cone, some separating direction
is the normal of one face's own tangent plane. Then that face's carrier separates, and the other
face leaves it at first order, plus at second order by m·d > 0 along the tied side. The face's
carrier is exact, not only its tangent plane, so the face's own edge curvature cancels: only the
relative parting enters. So the carrier arm at second order is exact at second order whenever the
separating face has an analytic carrier and the other face is presented as a corner.

**Where it fails today (likely).** It fails in `sign_on`'s point arm (a corner zero, `Zero::Point`),
which asks both corner sides to depart at first order. Its own docs say that a side tangent to the
separator at the corner "answers nothing (the second-order arm's)", but no arm takes that case. The
cap is presented `Point(6v3)`, so under the wall's carrier the cap's x-side reads and its tied side
does not.

### The answers, as final states

**B, recommended: a corner's tied side read at second order in the carrier arm.**
- **The point-zero reading.** It gains one outcome:
  - one side departs at first order, strictly, over the rectangle;
  - the other side is a tie's edge whose partner lies on the separating face;
  - that side curves off ψ to the same side, using `curving`'s enclosure over the piece that
    leaves the vertex, and `curves_off` levered at the tie's arm.
- **The argument.** By Taylor, ψ∘Φ ≥ t·(first-order rate) + ½s²·(second-order rate), up to the
  conceded first-order term.
- **The spike's pitfalls are kept.** The lever is the tie's arm (1). The enclosure is over the piece
  leaving the vertex (2). An unbounded enclosure splits (3). The in-band case is tier 3's refusal
  (4). The direction is the carrier's normal, and no parting is chosen from the edges (5).
- **A crossing lookalike is refused.** Take a wall that rises above the cap's plane, with the cap's
  edge bending into the bore. Under either carrier, the two sides of the corner read opposite signs.
- **What it leaves out.** Both faces non-analytic (no carrier to read). Or the only usable separator
  is the face whose corner cannot be presented. Example: a cap edge bending into the bore more
  tightly than the rim. That body is valid, because the cap's plane separates, but it needs the wall
  presented. The wall is `Local` today, because `sharing` refuses an unshared curve beside a shared
  vertex. That is a separate presentation gap, not this question.
- **What happens to `tied_parted`.** Every pair it certifies with an analytic face is also certified
  by B. I lean to retiring it once the census shows no pair on two non-analytic carriers that it
  alone reads. Otherwise it stays as the non-analytic fallback.
- **Reversibility.** Easily reversed: it adds an outcome to one arm.

**C: the exact slice reading in place of `tied_parted` (defensible).**
- It decides "d outside cone(w_X, −w_Y)" directly from both faces' corner presentations, with
  tier 3's d, under a fibrewise (sheared) separator.
- Pros: it is exact on any carriers, NURBS included, and it is one reading.
- Cons:
  - It needs both faces presented as corners, so it does not read this pair until the wall's
    presentation is fixed. The lane tried that fix and reverted it.
  - It needs a separator form that `Psi` does not have.
  - It duplicates the carrier mathematics the edge half already uses.
- I would choose C over B only if non-analytic ties turn out to matter.

**A: a second fixed plane in `tied_parted`, normal to the parting (not recommended).**
- It certifies this geometry on paper, but still needs the wall presented, so it does not read
  this pair today.
- It adds a second hard-coded plane choice. The cut through the cone stays incomplete: some
  separable configurations are read by neither plane.
- It reads absolute curvatures, so both edges curving the same way defeats it.

**D: refuse (not recommended).** The body is valid by construction, and the refusal comes from an
arm choosing one plane.

**Ratified text.** None needs changing. E7's third certificate, "second order where two faces … leave
a shared edge or vertex along one tangent ray", already describes B. `tied_parted`'s doc sentence
claims that the plane of the ray and the parting is the plane to read. It is code doc, not ratified,
and should say which case it covers, or go.

**Confidence.**
- B certifies this pair: likely. It is not probed. It rests on `implicit_of` reading the cylinder and
  on the cap's Point corner having the edge line as one side.
- The second-order exactness argument: sure.
- B covers all of `tied_parted`'s analytic pairs: likely.

## For the orchestrator

- **The brief contradicts itself.** Its heading "No plane through P with the faces opposite" is
  contradicted by its own body: the cap's side lies on such planes, and the wall meets them at P
  alone. Only the tie's plane, the cut plane, fails.
- **Probe for B.** Under `Psi::Carrier(cylinder)`, read the cap's `Point` corner in the seam row and
  the off-seam row. The x-side reads sine about 1, positive. Along the tied line edge, the second
  derivative should read about +2/m, at the tie's arm.
- **Unchecked.** I ran no build. I assumed:
  - `implicit_of` reads the wall in those cells;
  - the cap's `Pair` pieces are both point corners whose sides are the line edges 11v5 and 13v5.
- **Pitfall 3 is live.** In `trace-seam-tied.log`, `bend` is (−∞, ∞) at wide cells. B must split
  there, not refuse.
- **Off the question, worth a row.** `sharing`'s refusal of an unshared curve beside a shared vertex
  leaves a face whose corner has a curved side unpresentable. In the cap-edge example under B above,
  that refusal is what refuses a valid body.
- **For the census.** Measure B against `tied_parted`'s witnesses (VS and VC). Then list any tie
  certified only by `tied_parted`, to settle whether it is retired.
