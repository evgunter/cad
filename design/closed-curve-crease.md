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

## Round 1

**Position: changed. I now back A's answer (likely)**: one tie reading, with its criterion stated
as "the parting lies outside cone(w_X, −w_Y)", plus the join presentation. I withdraw B as the
recommendation.

**What moved me.**
- **Final state, not cost.** A's final state is an exact second-order reading on any carriers,
  NURBS included. B's is exact only where some face has an analytic carrier and the *other* face
  presents as a corner. A's set strictly contains B's once the presentation is fixed.
- **The presentation fix is needed either way.** My own "cap edge bending into the bore" case is
  valid, and B refuses it until the wall is presented as a corner. So B does not avoid the
  presentation fix; it only puts it off. With the fix in, B's advantage disappears.
- **Which arm is "one arm"?** B would unify the vertex half with the edge half under the carrier
  reading. A unifies every tied vertex under the tie. Ev's ruling on 8059 was about the vertex half
  and the edge half being read by one arm. That ruling does not choose between the two. It is not
  decisive either way.

**What I still hold against A's text.**
- **A's objection to the carrier route is wrong** ("fails for a crease opening past the
  carrier"). The arc of separating normals always contains one face's tangent-plane normal whenever
  the parting lies outside the cone. So some face's carrier always separates at second order. This
  does not change the ranking, but the report to Ev should not say the carrier route is inexact. Its
  real limits are analytic carriers only, plus a presentation of the other face.
- **The same-side disjunct makes the bend's sign load-bearing.** A says so. The guard must read
  that sign from the sides' jets over the piece leaving the vertex (pitfall 2), split where it is
  unbounded (pitfall 3), and refuse when it disagrees with tier 3's `toward`. It needs a mutant and
  a red row: the lookalike with the wall's edge bent toward the cap must refuse.
- **The first-order gap changes form.** For opposite sides it is the sum of the sines; for the same
  side it is the lean difference. One helper should state both as the dihedral between h_A and h_B,
  levered at the tie's arm. The folded case (h_A ≈ h_B) must refuse, decided by the band: it is the
  kiss shape, not this arm.

**Is my argument answered?**
- **The reverted join presentation** is not evidence against A. It was reverted because the
  *existing* opposite-sides arm still refused, which is exactly the disjunct A adds. Whether the
  pair reads after the join plus the disjunct is the one open fact.
- **Non-analytic coverage** cuts toward A, as the orchestrator says. I concede it.

**What would settle it.** I built no probe: it needs the reverted join (84b7973b) plus the
disjunct, which is the implementing lane's first step. The measurement is:
1. On the two witness tests, both rows (seam and off-seam), the pair reads `Embedded`.
2. The lookalike refuses.
3. A census and tour list of which ties take the same-side disjunct. Any that are not valid by
   construction falsify the disjunct.

**Check on the cap's presentation.** It is presented as a `Pair` in some cells. `tied_side` reads
`Zero::Point` only, so each piece of the pair must be read as its own corner, one per tie (+ray and
−ray). Otherwise the pair still refuses after both changes.

## Round 2

**The deciding test: does the final state hold one second-order vertex reading or two?** Both
mechanisms are exact at second order, so neither gives a wrong certificate that the other avoids.
That makes the cost of a wrong certificate a tie. What separates them:
- **Carrier outcome.** It leaves pairs on two non-analytic carriers to `tied_parted`. Unless there
  are no such pairs, the code keeps two readings of one contact for good, the case the prompt names
  ("represented twice").
- **General tie reading.** It is the general form. Once the join presentation lands, which we agree
  it must under either answer, the carrier outcome adds no pair the tie reading misses. At most it
  adds pairs whose other face has some presentation gap that hasn't been found yet. Each such gap is
  a presentation defect to fix, not a reason for a second reading.
- **Which unification matters.** Unifying with the edge half is attractive, but the edge half has no
  presentation burden to share: its separating face is never presented. Unifying across tied
  vertices removes an actual duplicate. The tie reading wins here.
- **The guard surface.** This points the other way. `curving` and `curves_off` are already reviewed
  and pinned by mutants. The bend sign that becomes load-bearing in the same-side case is new
  surface. It counts, but it is bounded: one sign, read from the jets, checked against `toward`,
  with one mutant. It does not outweigh keeping one reading.

**A final state I would accept.** Exactly one vertex reading, chosen by P2:
- **P2 finds pairs on two non-analytic carriers that only `tied_parted` reads.** Keep the general
  tie reading (with the same-side case and the folded-faces refusal) plus the join presentation. Do
  not build the carrier outcome.
- **P2 finds none.** Build the carrier outcome, retire `tied_parted`, and keep the join presentation
  as its own row. That is one vertex reading, shared with the edge half.
- **Not accepted:** both readings kept permanently. Building the carrier outcome first, as
  sequencing, is fine only if `tied_parted` is retired, or corrected and kept as the only reading,
  in the same program.

**How each measurement moves me.**
- **P1, the cap's corners under the cylinder carrier.**
  - Reads as expected (x-side about 1, the tied line about +2/m, every piece a `Point`): the carrier
    outcome is feasible with no presentation work. That favours it only if P2 also finds no
    non-analytic pairs.
  - Some cap piece is a `Pair` that is not split, or a straight side runs through P: the carrier
    outcome needs presentation work as well, its one advantage is gone, and I go firmly to the tie
    reading.
- **P2, the census counts.**
  - Count of ties with no analytic face that only `tied_parted` certifies is above zero: the tie
    reading.
  - That count is zero: the carrier outcome, with `tied_parted` retired.
  - The opposite-sides versus same-side counts don't change the choice. They set how large a red
    row the same-side case needs.
- **P3, the join plus the same-side case on the witnesses.**
  - Both rows read `Embedded` and the lookalike refuses: the tie reading is proven on this body.
  - It still refuses: the cause is the next gap to find. If P1 succeeded, take the carrier outcome
    for analytic pairs, and file what P3 exposed against the presentation, not the reading.

## For Ev (final)

**Recommendation (likely).** Read a tied vertex the way the edge half already reads a wedge-0 edge:
**one face's own carrier is the separator, and the other face's corner leaves it.** It leaves at
first order across its free side, and at second order along its tied side (its edge leaving the
vertex along the shared ray). That curvature is levered at the tie's arm, which tier 3 keeps.
- Retire `tied_parted` (today's tied-vertex plane) once the carrier reading certifies everything it
  certifies.
- That leaves one second-order reading for edges and vertices alike, as you ruled on 8059.
- The join presentation, which presents a closed edge through the shared vertex as a corner, is a
  separate row. It is worth doing, but this question does not depend on it.

**The brief's premise was wrong (sure).** It said no plane through the vertex has the two faces on
opposite sides. Many do: the cap's own plane, the plane normal to tier 3's parting, and any plane
through the ray whose normal lies between the two faces. Only the plane `tied_parted` builds has
both faces on one side: the cut plane, spanned by the ray and the parting. The arm chose a plane
too narrowly; no new shape of body is involved.

**The criterion (sure).** Look in the slice square to the ray. At second order:
- each face is a half-line leaving its tied side, in direction w_X or w_Y;
- the two tied sides stand apart by tier 3's parting d, times s²/2.

The faces meet only at the vertex exactly when d lies outside the cone spanned by w_X and −w_Y.
`tied_parted` certifies only the part of that set where the faces straddle the plane that holds d.

**The carrier route is exact wherever a face is analytic (sure; both designers checked the lemma).**
- Whenever d lies outside that cone, one face's own tangent plane separates them. So that face's
  carrier is a separator.
- The face lies exactly on its carrier, so its own edge curvature cancels, and only the relative
  parting enters.
- This is today's carrier arm plus one new outcome. `sign_on`'s point arm reads a corner side
  tangent to the separator as "answers nothing", and its doc already defers that case to the
  second-order arm. The new outcome reads it with `curving` and `curves_off`, which are already
  reviewed and pinned.

**The measurements.** Measure branch `embedcorner/closed-curve-vertex-alone-measure`, at `5c49f8e1`.
- **This body reads (P1).** Every cap piece near P is a corner. Under the wall's cylinder:
  - the free side's sine is decided at about 1;
  - the tied line's curvature is positive on every corner (up to 2/m, the cylinder's);
  - `curves_off` at the tie's arm (0.866) holds on every corner, with the same sign as the free
    side.

  The wall needs no presentation change.
- **Nothing needs `tied_parted` beyond analytic faces (P2).** Across 90 tests there are 330 ties:
  - every tie `tied_parted` reaches has two carrier-bearing faces;
  - no tie with no analytic face is certified by it alone.

  So retiring it loses nothing measured.
- **Same-side ties exist elsewhere (P2).** Four, all in `a_nested_aligned_touch_answers_every_op`.
  Those bodies are answered by other arms today.
- **The alternative was also measured (P3).** A general tie reading plus the join presentation (both
  faces presented, any carrier, a same-side case added to `tied_parted`) also turns both witness rows
  to `Embedded`. It is defensible. It loses only on the rule both designers set beforehand: one
  reading of a tied vertex, not two. Census-wide, the carrier route already covers it, with a
  presentation burden on one face rather than two.

**Confidence.**
- This pair certifies under the carrier route: likely. Measured per corner, not yet as a row.
- The criterion and the lemma: sure.
- Retiring `tied_parted` loses no certified pair: likely. It must be shown, as below.
- A crossing lookalike refuses: likely. The argument holds, but no near miss has been run.

**What stays open.**
1. Before retirement, the carrier outcome must certify all 42 pairs `tied_parted` certifies today.
   The lemma says it will. The census must show it.
2. The 33 ties that reach the arm with a side unread. The carrier route needs only the other face
   presented, so some may move. Count them, and do not count on them.
3. The 4 same-side ties in `wedge_end_doors`. Read them under the carrier outcome, and check the
   verdict against the body's known answer.
4. No near miss or `Crosses` check has run yet:
   - the wall's edge bent toward the cap;
   - the cap's edge bent into the bore against a rising wall;
   - curvatures one band apart, both ways.

   Each must refuse, or certify, by its true sign.
5. The join presentation stays its own row. It would let the cap's plane serve as separator where
   the cylinder does not, for example a cap edge bending into the bore more tightly than the rim.

## For the orchestrator (final)

- **Building the carrier outcome.** It is a third outcome of `sign_on`'s `Zero::Point` arm, used in
  the carrier arm only:
  - one side departs strictly (`departs`);
  - the other side is a tie's edge whose partner is on the separating face (find the tie as
    `tied_apart` does);
  - that side's `curving`, over the piece leaving the vertex, passes `curves_off` at `tie.arm`,
    with the same sign as the first side;
  - otherwise the arm returns `None`.

  It may need its own `Zero` handling, because `curving` today reads only `Side` and `Curve`.
  Factor that reading out; do not copy it.
- **Pitfalls.** The arm is the tie's (1). The enclosure is over the piece leaving the vertex (2). An
  unbounded enclosure splits (3); the trace shows (−∞, ∞) at wide cells. The in-band refusal comes
  from tier 3 (4). The direction is the carrier's normal, and none is chosen from the edges (5).
- **Mutants and red rows:**
  - the sign agreement between the two sides;
  - the strict comparison against K·ε;
  - the arm taken from the tie, not the cell;
  - the piece leaving the vertex, not the hull;
  - split, not refuse, on an unbounded enclosure;
  - each near miss in open item 4.
- **Retirement order.** Land the outcome. Run the census, showing every one of the 42 still
  certified. Then delete `tied_parted`, `tied_side` and `tied_apart`, and narrow `Tie` to what the
  outcome reads. That is likely `edges` and `arm`. Keep `ray` and `parting_dir` only if a check
  reads them.
- **The 4 same-side ties.** Before landing, confirm that the bodies' verdicts in `wedge_end_doors`
  do not change, or that they change to the right answer.
- **The join presentation.** File it as its own row: `through_of`, `corner_of` and `sharing`, for a
  closed edge through the shared vertex, starting from 84b7973b. Its P3 result is evidence for it.

## Round 3

**The lane is right, and the lemma fails (sure).** I checked against the body, not the data:
`census-notied.txt` is on neither branch, at the measure branch's `ed163be38`. Take
`a_plane_tangent_to_a_hole_keeps_its_tied_vertices` at (1, 0, 1):
- the cutter's wall X is the plane x = 1 above z = 1;
- the hole's wall Y is the cylinder r = 1 below z = 1;
- the ray is ±y.

In the slice square to the ray, w_X = +z and w_Y = −z. The two faces' tangent half-planes are one
plane, opened flat to a half turn. Neither carrier separates:
- Y leaves x = 1 at sine 0 along its free side. The ruling lies in that plane, so the curvature is
  0 too.
- The plane holds the cylinder's whole ruling.

Only the tie's plane z = 1 (the ray and the parting) parts them, which is `tied_parted`'s reading.

**Where the lemma fails, and only there (sure).** My first-round lemma gave a separating
tangent-plane normal m_X with m_X·d > 0 but only m_X·w_Y ≥ 0. The carrier outcome needs that
second product strictly positive. It is zero exactly when w_Y is parallel to w_X:
- **w_Y = w_X**, folded onto each other. That is the kiss, refused anyway.
- **w_Y = −w_X**, opened flat to a half turn: a smooth sheet across the ray.

I set the flat case aside in round 0 as "refuse". That was the error: it is the common valid
shape, a plane tangent to a hole, and it is exactly `tied_parted`'s census. Where w_Y is not
parallel to w_X, the strict lemma stands, as both designers checked. No carrier reading can cover
the flat case: where the carriers share a line through the vertex, they are tangent along it to
every order. The earlier census sorted ties by analytic faces, which was the wrong test, and I
accepted it as a stand-in for the actual question.

**Under my own rule (one vertex reading), the census now picks (ii) (sure).** The rule was that the
carrier outcome wins only if nothing needs `tied_parted`. Five tests need it, so (i) cannot be the
one reading. Keeping (i) as a third outcome beside `tied_parted` is the two-readings state I said I
would not accept. **Drop (i).**
- Land (ii): `tied_parted` gains the same-side case, plus the join presentation, as at `84b7973b`.
- (ii) is exact over the whole criterion, both flat and creased, on any carrier.

**Which answer gives Ev one vertex reading: (ii).** Ev's words were "nice to be able to unify and
remove tied_parted as another implementation of a similar thing". The aim is one implementation.
(i) cannot remove `tied_parted`, and (ii) removes the carrier outcome instead. What is lost is the
hoped-for unification with the edge half, which rested on the false lemma. Ev adopted (i) on that
lemma, so the reversal should go back to Ev on 8191 as a changed recommendation, with this
counterexample. It should not be applied silently.

**What (ii) owes before it lands, beyond (i):**
- **The bend-sign guard.** In the same-side case the bend's sign is load-bearing:
  - read it from the sides' jets over the piece leaving the vertex;
  - split where it is unbounded;
  - refuse where it disagrees with tier 3's `toward`;
  - pin it with a mutant and a red row.

  `tied_parted`'s doc line "either strict sign of the bend parts the sides" must be narrowed to the
  opposite-sides case.
- **The first-order gap as one helper.** It is the dihedral between h_A and h_B:
  - the sum of the sines for opposite sides;
  - the lean difference for the same side.

  Lever it at the tie's arm, strict at K·ε, with each one-ulp side pinned. The folded case
  (h_A ≈ h_B) refuses, decided by the band.
- **Near misses, none of them run yet:**
  - the lookalike with the wall's edge bent toward the cap, a real crossing, which must refuse;
  - the same side with the ordering flipped;
  - curvatures one band apart, both ways;
  - no census row moving off `Crosses`.

  The 4 same-side ties in `wedge_end_doors` keep their bodies' verdicts, or move to the right one.
- **The join presentation's own guards:**
  - a closed edge's end is taken from the lift; a mutant takes the wrong end;
  - `sharing`'s refusal is narrowed only for a curve through the vertex; a mutant widens it;
  - each piece of the cap's `Pair` is read as its own corner.
- **The spike's pitfalls 1–5 and the dual review tier**, as for the second-order arm itself.
- **Removing (i)'s code from the branch**, so nothing remains that the census does not use.

## Round 4

### For Ev

**Recommendation (likely): one vertex reading, the general tie reading (ii), extended to read an
open arc through the tied vertex.** Don't land the carrier outcome (i) beside it, unless one
measurement, set out below, leaves asks that only (i) reads. If it does, keep (i) for exactly
those asks, as a named, temporary second outcome with an issue to remove it. Do not treat it as a
division of territory.

**What was measured.** PR 8195's four tests, 120 asks per arm, on the measure branch at
`b16ffe795f`:

| Arm | Embedded | Refused at depth 40 | Refused at a vertex | Refused at an edge |
|---|---|---|---|---|
| 8195 alone | 77 | 22 | 16 | 8 |
| plus (i) | 112 | 0 | 0 | 8 |
| plus (ii) | 89 | 22 | 4 | 8 |
| plus both | 112 | 0 | 0 | 8 |

(i) certifies 26 asks that (ii) as built does not. (ii) certifies none that (i) does not.
Separately, (i) cannot replace `tied_parted` (today's plane of the tie's ray and parting). At a
plane tangent to a hole, no carrier separates the faces. So neither reading, as built, covers the
other.

**Why one reading still covers both (sure in principle; likely in practice).**
- At a tied vertex, look in the slice square to the ray. Each face leaves its tied side at
  direction w, and the tied sides stand apart by tier 3's parting d. The pair meets only at the
  vertex exactly when d lies outside the cone of w_X and −w_Y.
- (ii) decides that criterion directly, on any carriers, in both the flat and the creased case.
- (i) decides a strict subset of it. It needs the two faces' directions not parallel, so it misses
  every flat pair, including the plane tangent to a hole.
- So every ask (i) certifies satisfies the criterion (ii) reads. Where (ii) refuses one of them,
  (ii) failed to *read* a face; the geometry did not defeat it.

**The 26 are a reading gap in (ii) (likely, checked in the code for the example).**
- In the lane's example, the cap is a corner and is read.
- The bore wall's tied side is an *open* arc, read on along its own conic past the vertex: 8195's
  "alone" reading.
- (ii)'s curve side reads only a closed edge through its own join. Its guard is
  `e.ends != [v, v]` in `tied_curve`, so the wall's side reads nothing, and the pair walks to depth
  40.

(i) reaches the pair only because it never presents the wall: the wall's cylinder is the
separator. That is a difference in what each reading has to present, not in what each one
answers.

**The extension, to build.**
- (ii)'s curve side accepts a zero curve read past the tied vertex v on a conic carrier, when its
  edge has v as either end. An open arc's carrier is analytic through v, so its closed form *is*
  the edge's jets there.
- The closed edge's extra test (its join smooth to the band) stays for closed edges only.
- The curve's past part is read only where 8195's own guard admits it: against a partner whose zero
  lies on the shared cell.
- The curve's edge must be one of the tie's two edges. Today that is not checked, and it should be.
- Jets, sine, slope and bend are read as now. They are enclosed over the curve's parameters in the
  cell, hulled with v's.

**The measurement that settles it.** Add a fifth arm: (ii) with the extension, and no (i).
- **On 8195's four tests,** diff each ask against the "plus (i)" arm. All 26 must flip: the 22
  refused at depth 40 and the 4 refused at a vertex. The lane's example explains only the first
  group, so the 4 need their own cause named.
- **On the census,** the 82 asks `tied_parted` certifies today stay certified, and nothing leaves
  `Crosses`.
- **Near misses,** none run yet: the crossing lookalike (the wall's edge bent toward the cap), the
  ordering flipped on the same side, and curvatures one band apart, both ways.

**If asks remain after that.** For each one, name what (ii) fails to read. Each residual is a
presentation gap, and the right fix is a presentation. Keeping (i) for them is acceptable only as
an interim step that is named and filed. Its territory ("one face cannot be presented") is an
accident of what the presentation reads today. It is not a different question, so it should not
become permanent.

**Confidence.**
- (ii)'s criterion contains (i)'s certified set: sure.
- The 22 refused at depth 40 are the open-arc gap: likely. The example was traced in the code, and
  the rest were not.
- The extension closes all 26: unsure until the fifth arm runs.
- One reading as the final state: likely.

### For the orchestrator

- **I verified the tallies myself.** I counted the four arm files by verdict: 77, 112, 89 and 112
  `Embedded`. Arm (c) has 12 asks refused at a vertex against (b)'s 8, so there are 4 extra beyond
  the 22 at depth 40, both on the off-seam row. Their cause is not in your summary, and I did not
  trace them.
- **The code.** The gap is `tied_curve` at `84b7973b`, the guard `e.ends != [v, v]`. `join_of` holds
  the same closed-only test, but it is a presentation of the closed edge and stays as it is. 8195's
  filed fix, "accept a curve read through the tied vertex in `tied_side`", is this extension.
- **Guards the extension adds:**
  - a mutant that accepts a non-conic carrier;
  - a mutant that skips the past-read gate;
  - a mutant that drops the check that the curve's edge is one of the tie's edges;
  - a mutant that reads only the edge's own parameters rather than the hull through v.
- **Everything round 3 listed still applies:**
  - the bend-sign guard;
  - the first-order gap as one helper, with the folded case refusing;
  - the join presentation's guards;
  - pitfalls 1–5 under dual review;
  - (i)'s code removed if the fifth arm closes all 26.
- **Correction to my round 3.** I wrote that (i) adds nothing (ii) misses. That held for (ii) in
  principle, not for (ii) as built. Ev should see the table above, not my round-3 sentence.
