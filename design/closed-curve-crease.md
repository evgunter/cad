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

## Round 1

**Position: changed. I now recommend B's mechanism, combined with two of my pieces.**

**1. B's argument moves me.**
- **Its lemma holds (sure).** I checked it in the slice. Suppose d is outside cone(h_A, −h_B), and
  neither face's tangent line in the slice separates. Then two things hold at once:
  - d and h_B lie on opposite sides of h_A's line;
  - h_A and d lie on the same side of h_B's line.

  Those two together put d inside the cone, a contradiction. So whenever the criterion holds, at
  least one face's own carrier separates.
- **Only the relative parting enters (sure).** The separating face lies exactly on its carrier, and
  its tied side lies in it. So the other face's tied side stands off the carrier by d·ν·s²/2, plus
  a fourth-order term. The face's own edge curvature cancels.
- **The carrier arm therefore decides the same second-order set my cross-section criterion does.**
  It also reuses `second_order_edge`'s carrier and `curving` machinery, so the vertex half and the
  edge half become one arm. That is the better final state.
- **It needs one presented face, not two.** On analytic pairs it certifies every pair mine does:
  - mine needs both corners presented;
  - B needs only the non-separating face presented, plus the other's carrier.

  So on analytic pairs my option is dominated. I withdraw it as the main mechanism.
- **"Reads this pair today."** That is plausible, not shown: B ran no probe and neither did I.
  - `implicit_of` does read a cylinder (it has a `Cylinder` arm).
  - `sign_on`'s point arm documents a tangent side as "answers nothing (the second-order arm's)",
    and no arm takes that case. That is the exact gap B fills.
  - What is unverified is the cap's `Pair` pieces. Every piece near P must be a `Point` corner whose
    sides include the line edge 11v5 or 13v5. If a `Pair` piece holds both line edges as one
    straight side through P, then the corner reading needs that side read as two half-sides.

**2. My argument, as it bears on B.**
- **Non-analytic pairs: B does not answer them.** Where both carriers are NURBS, B reads nothing,
  and `tied_parted` stays, with its opposite-sides premise.
  - If it stays, my same-side disjunct (h_B·p̂ > h_A·p̂, with the bend sign read from the jets) is
    the cheap way to make it exact there.
  - If the census shows no non-analytic tie that only `tied_parted` reads, retire it, as B
    proposes. Either is coherent; the census decides.
- **A separator whose corner cannot be presented.** Here the only separating carrier belongs to a
  face A, and the face read against it is B, so B must be presented. In this body that happens when
  the wall must be presented, and the wall is a closed curve through its own vertex.
  - B files this as a separate presentation gap. I agree it is separate, but it is the same defect
    I named. `through_of` and `corner_of` read a closed edge as having no end. `sharing`'s refusal
    rests on "a smaller cell may hold the vertex alone", which is false for a curve through that
    vertex.
  - That fix should be its own row. It improves the code under either arm.

**3. Combined final state.**
- (a) The carrier arm gains B's second-order outcome at a `Point` corner's tied side. This is the
  answer to this question.
- (b) The join presentation is a P1/P2 row, off this question.
- (c) The fate of `tied_parted` is settled by the census. If it is kept for non-analytic pairs, it
  takes the same-side disjunct. If not, it is retired.

**What would settle the rest (not run).** One TMP probe on either designer branch: under
`Psi::Carrier(cylinder)`, read the cap's corners in the seam and off-seam rows.
- Expect, on the x-side: about 1, decided, at first order.
- Expect, on the tied line: positive, about 2/m, at the tie's arm.
- Expect every cap piece to be a `Point`, or a `Pair` the arm splits.

I did not build it. The workspace build plus the row is a long run, and the lane can run the probe
before dispatch at no loss.

## Round 2

**1. The criterion: the general form, with presentation gaps counted as defects (likely).**

The two mechanisms decide the same second-order condition. So the choice turns on which final state
reads it in its general form.
- The tie reading is exact on any carriers. It needs both faces presented.
- The carrier outcome is exact only where a face is analytic. It needs only one face presented.
- A presentation gap is a defect owed a fix under either answer. Neither designer treats the join
  presentation as optional. So "needs one face presented, not two" is not a lasting advantage once
  the final state is weighed.

With that, the tie reading's set strictly contains the carrier outcome's. That points to the tie
reading, so I move back toward my first answer.

The other candidates:
- **Non-analytic coverage.** It is the same point as the general form, seen from the census. Its
  weight is what P2 measures.
- **Which unification.** I count it neutral. The ruling on 8059 does not choose between the two.
- **The guard surface.** It cuts the other way. The tie reading's bend sign becomes load-bearing
  and is new, while `curving` is already reviewed.
- **The cost of a wrong certificate.** It is equal in both: either is a false Embedded. It
  therefore amplifies the guard-surface point; it is not separate from it.

So the general form points one way, and the guard surface is the price of taking it.

**2. A final state both of us would accept.** By round 1 B already holds it.
- `tied_parted` becomes the one vertex reading:
  - its criterion stated as "the parting lies outside cone(h_A, −h_B)";
  - the same-side disjunct with its guards;
  - the dihedral helper for the first-order gap.
- The join presentation goes in on the same lane, not as a later row, since the disjunct reads
  nothing here without it.
- The carrier outcome is not built. It would be a second home for a contact the tie reading already
  decides, and a mechanism nothing needs is a flaw.
- The report should still say that the carrier route is exact where a face is analytic. That is
  B's correction, and I take it: my round-0 objection to it was wrong.

**3. How each measurement moves me.**
- **P1, the cap's corners read under the cylinder carrier.** Success shows the carrier route works
  today. It changes the ranking only together with a failed P3. A failure removes the carrier
  outcome's "no presentation change" advantage outright.
- **P2, census counts of ties.**
  - Suppose every tie that `tied_parted` reads, or that refuses, has an analytic face. Then the
    general form gains nothing measured, and the guard surface decides. I would back the carrier
    outcome primary and retire `tied_parted`.
  - Suppose some do not, or some same-side ties fall on non-analytic pairs. Then I hold the tie
    reading.
- **P3, the join and the disjunct on the witnesses.**
  - The good outcome: both witness rows read Embedded, and the lookalike refuses. That confirms
    the tie reading.
  - Suppose the witnesses still refuse after both changes, for example on the cap's `Pair` pieces
    or on an unbounded bend at every depth. Then the tie reading is not buildable as stated. I would
    take the carrier outcome first, and come back to the tie disjunct only for non-analytic ties
    that P2 finds.
  - Suppose any same-side certificate lands on a body that is not valid by construction. That
    falsifies the disjunct, and I would back the carrier outcome only.

## For Ev (final)

**Recommendation (likely).** Read a tied vertex at second order through the **carrier arm**:
- one face's own carrier (the exact surface it lies on: plane, cylinder, sphere and the rest) is
  the separator;
- the other face's corner at the vertex leaves that carrier at first order across its free side;
- along its tied side, the corner curves off the carrier past the band, levered at tier 3's arm.

This is the edge half's reading (`second_order_edge`) applied to one side of a corner, so the
vertex half and the edge half become one arm. The present vertex reading, `tied_parted`, is
retired. The bore-rim pair then certifies, with no presentation change.

**The question was posed one level too low (sure).**
- The pair refused because the vertex reading used one sufficient case, "the faces on opposite
  sides of the plane of the ray and the parting", as if it were the whole condition.
- The real condition is this. In each plane square to the ray, each face is a half-line, and the
  two start apart by the parting × s²/2. They are disjoint exactly when the parting lies outside the
  cone spanned by one face's direction and the other's reversed.
- Here both faces lie on the same side of that plane, and the condition still holds.
- The brief's premise "no plane through P has the faces opposite" is wrong. Many planes through
  the ray separate them, the cap's own plane among them. Only the plane the vertex reading builds
  fails.

**Why the carrier arm reads that condition exactly (sure).** Whenever the parting lies outside the
cone, at least one face's own carrier separates the pair. On that carrier the separating face's
tied side lies exactly, so only the relative parting enters. The carrier route is therefore exact
at second order wherever a face has an analytic carrier. Its one limit is two non-analytic faces.

**What was measured (lane, measure branch at `5c49f8e1`).**
- **The pair reads under the cylinder.** Every cap piece in the refusing cells is a point corner.
  Under the cylinder the free side is decided at first order, sine about 1. The tied side curves
  off past the band at the tie's arm on every corner: 820 corners in one row and 1,640 in the
  other.
- **No tie needs a non-analytic reading.** 330 ties across 90 tests:
  - 4 with a non-analytic face, none of which reaches the vertex reading;
  - 42 certified by `tied_parted` today, all with both faces analytic.
- **The alternative also works but buys nothing measured.** A general tie reading covers any
  carriers. It was built for the measurement (a same-side case plus a presentation of the closed
  curve through its vertex), and it moves both witness rows to Embedded. Since no measured tie
  needs non-analytic coverage, the reviewed carrier reading is preferred. The tie reading would add
  a new, load-bearing bend-sign guard.

**Open before `tied_parted` goes.**
- The carrier arm must certify all 42 pairs `tied_parted` certifies today. The lemma says it can,
  but that is not yet run.
- 4 same-side ties in `a_nested_aligned_touch_answers_every_op` are not certified by any arm today.
  Those bodies end 4 Embedded and 1 Crosses through other arms. Any tie the new arm certifies there
  must be on an Embedded body, and the Crosses body must stay Crosses.
- The lookalike must refuse, decided: the same germs with the wall's edge bent toward the cap.
  No near miss was run on either mechanism.

**Filed apart:** a closed edge through a vertex reads as endless and `sharing` refuses it, so some
valid bodies stay unpresentable; a separate presentation row (likely).

**Confidence.**
- The criterion, and that the carrier route is exact: sure. No ratified text changes; E7 already
  describes it.
- The carrier arm certifies the witness: likely, on the measured readings. The end-to-end verdict
  was measured only for the tie variant.
- Retiring `tied_parted` loses nothing: likely, pending the 42-pair check.

## For the orchestrator (final)

**I confirm the reading.** P2 selects the carrier outcome under the round-2 rule. The 4 non-analytic
keys never reach `tied_apart`, so the general form gains nothing measured.

**Held open:**
- **The 42.** Before retiring `tied_parted`, run the carrier outcome on its 42 pairs and require
  all 42 still certified. If some fail, either because the face read against the carrier is
  unpresented or because the curving is undecided, keep `tied_parted` for exactly those and file
  why.
- **The 4 same-side ties.** List which body each sits on (E or C). A new certificate on the
  C body is a soundness red.
- **The lookalike.** Build it with a mutant (bend sign flipped) as a red row. P3's lack of a near
  miss matters less now, because the disjunct is not being built.

**Implementation notes.**
- Add the second-order outcome to `sign_on`'s `Zero::Point` arm. Its docs already assign the
  tangent side to "the second-order arm".
- The outcome needs:
  - one side departing strictly at first order over the rectangle;
  - the other side an edge of a tie whose partner edge lies on the separating face;
  - `curving` over the piece leaving the vertex;
  - `curves_off` at `tie.arm` (pitfalls 1, 2);
  - a split where the enclosure is unbounded (pitfall 3);
  - the in-band refusal taken from tier 3 (pitfall 4);
  - the direction from the carrier, never chosen from the edges (pitfall 5).
- Its proof is Taylor's theorem on ψ∘Φ, with the first-order rate across the free side and half
  the second-order rate along the tied side.
- One helper should hold `curving` and `curves_off` for both halves. Do not fork them.
- Review tier: dual, because this is a new certificate.
- The join presentation (reverted at 84b7973b) and the same-side disjunct stay on the measure
  branch. File the join as a P2 row with the cap-edge-bending-into-the-bore body as its witness.
  Do not file the disjunct unless a non-analytic tie ever appears.

## Round 3

**1. The lane is right, and my lemma was wrong at its boundary (sure).**
- **Where the proof broke.** My round-1 proof read the strict inequalities without their boundary
  case. A carrier separates only when the other face's direction lies strictly off it: carrier A
  separates only if h_B is off the line of h_A. Exactly one configuration fails both carriers while
  the parting is outside the cone: **h_A = −h_B**.
  - In that configuration the faces' tangent planes coincide at the vertex, and they continue each
    other across the ray.
  - Each face then meets the other's carrier tangentially, along its own leaving direction.
  - A carrier can still sign it at second order, but only if that face curves off the carrier
    along h. A sphere against a plane does. A cylinder's ruling against a plane has κ = 0, so it
    does not.
- **How wide the failure is.**
  - Exactly that flat case, wherever the relative curvature along h is zero.
  - Within the band of it, the carrier's first-order sine is too small to decide.

  It is not wider: off h_A = ±h_B, the round-1 argument holds. It is also not rare. Constructions
  make tangency exact, and "a plane tangent to a hole" is this shape. tied_parted reads it because
  the faces straddle the plane of the ray and the parting at first order, sine about 1 each.
- **What I checked.**
  - The ties in `a_plane_tangent_to_a_hole_keeps_its_tied_vertices` are horn cusps with κ_rel 1.
  - tied_parted certifies them, so the faces are on opposite sides of the tie plane.
  - Together with the lane's sine-0 and κ-0 readings along the ruling, that is the flat case.
- **What I could not check.** `census-notied.txt` is on neither `embedcorner/closed-curve-vertex-
  alone-measure` nor `…/closed-curve-vertex-alone`, nor at 1d32611911. I checked the reading
  against the geometry and the row, not against the data.
- **My error.** My round-1 "sure" on the lemma was wrong. The round-0 criterion itself stands: at
  h_A = −h_B the cone is the ray h_A, which the parting, lying in the tie plane, is off.

**2. Under my rule this census picks (ii), and (i) is dropped (likely).**
- **The rule.** If any tie needs `tied_parted`, the general tie reading.
  - 82 asks across five tests need it: 72 + 4 + 4 + 1 + 1.
- **(ii) also reads the witness.** P3 measured the join plus the same-side case taking both rows to
  Embedded.
- **(i) certifies nothing (ii) does not.** The after-census moved only those same two rows.
- **Keeping (i) as a third outcome would be a mechanism nothing needs.** It would also be a second
  home for the same second-order contact. Drop it, and keep its measurement as the record.

**3. Only (ii) gives Ev one vertex reading (sure).**
- Under (i), `tied_parted` stays for the flat pairs, so there are two vertex readings.
- Under (ii), `tied_parted` becomes the reading: its criterion is stated as "the parting lies
  outside cone(h_A, −h_B)", and it covers both cases.
- What (ii) gives up is (i)'s other unification, with the edge half's `second_order_edge`. That
  was a bonus; Ev's comment asked for one vertex reading.
- The `[ev]` PR should say plainly that the earlier adoption rested on a lemma the census
  falsified.

**4. What (ii) owes before landing that (i) did not.**
- **The bend-sign guard.**
  - Read from the sides' jets over the piece leaving the vertex (pitfall 2).
  - Split where unbounded (pitfall 3). The witness trace shows (−∞, ∞) at wide cells.
  - Refuse when it disagrees with tier 3's `toward`.
  - Each with a mutant and a red row.
  - tied_parted's doc ("either strict sign of the bend parts the sides") is restated as holding
    for opposite sides only.
- **The lean guard.** The same-side disjunct needs (y.lean − x.lean) · sign(bend) decided > 0,
  strict, with each one-ulp side pinned.
- **The first-order gap.** One dihedral helper covers both cases: summed sines for opposite sides,
  the lean difference for the same side, levered at the tie's arm. The folded case (h_A ≈ h_B)
  refuses in band.
- **Near misses.**
  - The lookalike: the same germs with the wall's edge bent toward the cap. It must refuse,
    decided.
  - The lean one band each way, and the bend one band each way.
  - None has been run.
- **The join presentation, with the "relaxing a refusal" question asked.**
  - Take the end from the lift.
  - Relax `sharing` only for a curve through the shared vertex. Pin a row showing that a curve
    beside, not through, still refuses.
  - List every pair the two relaxations move. Nothing may move from Crosses.
- **The 4 same-side ties in `a_nested_aligned_touch_answers_every_op`.** List which body each
  sits on. A new certificate on the Crosses body is a soundness red.
- **Review tier: dual.**

## Round 4

### For Ev

**Recommendation (likely).** One vertex reading: the tie reading, (ii). It reads a tied side
wherever the face's presentation has one at the vertex:
- a corner (`Zero::Point`);
- a closed edge's join;
- an open curve or side running through the vertex (`Zero::Curve` past it, or `Zero::Through`).

The carrier outcome, (i), is not kept. Before this goes to Ev as settled, one measurement must show
the extended (ii) certifying everything (i) and (ii) certify together.

**Correction first.** My last answer said (i) certifies nothing (ii) does not. That is false for
(ii) as built: on PR 8195's four tests, (i) certifies 26 asks that (ii) does not. My claim rested
on a census that moved only the two witness rows.

**Why the 26 are (ii)'s gap and not a carrier's territory (likely).**
- **Which pairs refuse.** In the 26, the cap's corner is read. The wall's face is presented as one
  open arc through the tied vertex (`Curve`, past the vertex): its corner there is a straight
  angle, and the arc carries the tied side.
- **Why (ii) reads nothing there.** (ii)'s `tied_side` reads only a corner, plus a closed edge's
  join since the measurement branch. The wall's side reads nothing, and the pair splits to depth
  40.
- **Why a tie reading can certify them.** (i) certifies them, so one face's carrier separates them
  at second order. That makes the two second-order germs disjoint, which is exactly "the parting
  lies outside cone(h_A, −h_B)", the criterion the tie reading decides. Nothing in those pairs is
  out of a tie reading's reach. Only the form of the presentation is.
- **The converse does not hold.** At a plane tangent to a hole (the 82 asks), the faces' tangent
  planes coincide. No carrier separates there, and the tie reading does.

So (ii)'s certified set contains (i)'s in principle, once every presentation of a tied side is
read. The reverse is false.

**The one reading, as a final state.**
- The tie reading decides the cone criterion in both cases:
  - faces on opposite sides of the plane of the ray and the parting;
  - faces on the same side, where the face whose tied side stands past also leans further along
    the parting.
- It reads each face's tied side from whatever its presentation has at the vertex. Each source
  gives three things:
  - the side's path: the corner's side, the join's branch, or the curve's branch on the ray's side;
  - its slope and bend over the ray, as jets;
  - the direction the face leaves it, read over the presented region.
- `tied_parted` is that reading, not a second one beside it.
- This is easily reversed: each new presentation source is one arm of `tied_side`.

**If both are kept instead.** The territory between them would be divided by which faces happen to
present as corners. That is an accident of presentation coverage, not a semantic split: both answer
the same question, whether two germs at a tied vertex are disjoint. Two readings of one question,
each with its own guards, is what Ev asked to remove. I would keep (i) only if the measurement below
shows a pair that (ii) cannot read for a reason other than presentation.

**What would confirm it.** An arm (e): (ii) with the open-curve and through-side tied sides, (i)
off.
- On 8195's four tests it must match arm (d): 112 Embedded, and only the 8 edge `Departure`
  refusals.
- On the five tests where `tied_parted` certifies today, the 82 asks must stay Embedded.
- No ask may move from Crosses in the census, and the near misses must refuse.

**Confidence.**
- The 26 are a presentation gap in (ii): likely. This rests on the lane's trace and on "a carrier
  separates ⇒ the criterion holds".
- That implication: sure, at second order.
- That (e) covers all 26 and the 82: unsure until measured.

### For the orchestrator

- **The tallies are checked**, with 123 asks per arm, not 120:
  - (a) 77 / 22 / 24;
  - (b) 112 / 0 / 8;
  - (c) 89 / 22 / 12;
  - (d) 112 / 0 / 8.

  (c)'s residue beyond (d) is:
  - 22 Budget on 4v1×7v1, 1v9×4v1, 1v9×9v3 and 2v7×8v1;
  - 4 `Vertex` Departure at 6v3 and 12v1.
- **How to build (e).** `tied_side` takes three zero shapes:
  - `Zero::Point`, as today;
  - `Zero::Curve(_, c)` with `c.past == Some(v)`;
  - `Zero::Through(side, _, v)`.

  For a curve or a through-side, the tied side is the branch leaving v along `tie.ray`: choose it
  by the sign of the branch's tangent against the ray, decided, or refuse. The 84b7973b join is
  this same case for a closed edge. Fold it in rather than keep it separate.
- **What each reading takes from the presentation.**
  - The slope and bend come from the branch's 3-D jets, with the same y″ formula.
  - The leaving direction (sine and lean) comes from the chart's transverse derivative toward the
    face's side, enclosed over the region `R` that `present_curved` argues.
- **8195's filed P1 "accept a curve read through the tied vertex in tied_side" is this change.**
  Run it as arm (e) on the measurement branch before anything lands.
- **What (e) owes.** Everything round 3 listed, plus:
  - a mutant that picks the wrong branch, with its red row;
  - a row showing that a curve through a vertex the pair does not share still refuses.
- **If (e) leaves any of the 26 refusing**, trace why before choosing. Only a refusal that is not a
  presentation gap is evidence for keeping (i).
- **No retraction is needed on 8195's base.** Nothing here touches its own alone reading.
