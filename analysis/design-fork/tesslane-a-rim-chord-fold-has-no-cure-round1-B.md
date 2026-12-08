## Round 1 answers

**1. What moves me. I MOVED on two points and HOLD on three.**
- The other report's argument that "the triangulation answers which chord a node stands beside, for free" answers my weakest point. My up-front lens test needed a rule for which chords count ("foot inside the span"), and it could drop nodes on faces that mesh today with no fold. For example, the torus with the box at 0.5: every third corner is beyond R·cos(w/2), yet nothing folds. So I moved on question 2.
- Its cut at the offending point's azimuth is coarser than my "refine until it holds". Its termination is also plain: on a two-rim face the azimuths it can add are the finite union of both rims' azimuths. So I moved on question 3's shape.
- Two of its readings strengthen my premise, and I take both (read, not run). The chart arm refuses crossing boundary sides as `Triangulation` (`constrain_boundary`). On the torus, columns are counted over the face's wider window, which is why a column lands near a chord's middle (1.7° at c = 0.85, matching the trace).
- On `a-thin-torus-less-a-corner-brick…`, its point that those triangles face away at all three corners moves me from "likely this class" to unsure. A rim-chord fold is mixed: the rim corners face away, the third corner faces the right way.
- What I hold, each answered below: the floor applies to every face, not walked faces only (question 3); a point taken out is never offered again (question 2); and the floor is applied in rounds, so the result does not depend on the order edges are visited in (question 3).

**2. The lane's own point: removed after a fold. MOVED.**
- **Which chord.** The folded triangle has a boundary chord as one side and a lane-placed point as its third corner. That point is taken out, and the face is triangulated again. A node beside two chords, or beside none, needs no rule: only the chord the triangulation actually joined it to counts.
- **A fold with no boundary side** (beside a pole or apex) keeps the centre cure.
- **A fold whose third corner is a boundary point** is question 3's or question 4's matter.
- **Cost on faces that mesh today: none** (sure, by construction). The rule acts only on a fold of this shape. Each removal round removes at least one point, so the rounds are bounded by the points the lane placed.
- **Points added later (I hold this part).** A removed point is never offered again. Without that, a correction's midpoint removed here would be re-added by the next correction round, and the two would cycle. The triangle that asked for it then stays over δ, and the face refuses `CertificateExceeded` at the correction's budget: a true, existing refusal.
- **The join's split point is not a lane point here.** It splits a side inside the face, not a boundary chord, and its open row covers it.
- **Side effect:** the module's "indices only grow" ends.

**3. The chord pass's rule: a cut at the offending point's foot, on every face, applied in rounds. MOVED on the shape, HOLD on the scope.**
- **The rule.** A boundary point of a face may be past a boundary chord of the same face, by the one fold test: the chord, the point, and the point's foot on the edge falling inside the chord. Where one is, the chord takes a point at that foot. On a rim the foot is at the same azimuth.
- **Which faces: every face.** The test reads only a face's own boundary points, never its lane. That covers the walk, the planar lane's ring (the flat shoulder being measured), and a chart-arm face whose chord is left joined to a boundary point after question 2's removals.
- **Order.** In each round, every offender is found against the current chords and all are cut together, so the result does not depend on the order edges are visited in. Rounds repeat until no point is past a chord.
- **Termination.** On a face between two rims of one axis it ends in one or two rounds (computed). The inner rim's chords sag away from the face and have no lens on it, so only the outer rim is cut, and a cut point at a chord's end cannot be past it. For general edges (a box's section curve), termination is likely but unproved. At a tangent (zero-angle) corner it is unknown, so that case gets a budget and the refusal of question 4.
- **An everyday chamfer afterwards.** On the P1 frustum at δ 0.0728 the large rim gains points at 135°, 180° and 225° (the other report's count; I did not recompute it), so it carries 12 points with uneven chords. The small rim is unchanged, and so is every rim where no point is past a chord.
- **Rejected: one count for both rims.** It is the coarsest only on a rim pair with no splits. A cone's small end inherits its large end's count, which is the complaint in `a-small-rim-inherits-its-cones-column-count`. It says nothing about the planar ring or a box's section curves. It would also remove the quarter-turn width PR 8752 rests on, which nothing else asks to move.

**4. What is left over. MEET.**
- A fold over a boundary chord whose third corner is a boundary point, left after the floor. That happens only when the floor's budget ends (a tangent corner) or the read is a tie (a tube thinner than its rim's sag, where after the removals the two rims face each other in a vertical quad).
- It refuses under its own name: the face's chords cross at this δ, with δ as the lever. It is no longer called `FoldedTriangle`.
- The centre cure is never offered to a fold with a boundary chord side. Its point is past the same chord at a third of the depth, so it cannot converge (computed, sure).

**5. PR 8752's input: no change. HOLD.** The quarter turn is a fold far round from a short chord, with its foot outside the chord, so the floor does not read it and it still binds. The expected 5 still rests on rule 1 curing the N = 5 torus face. That is unmeasured, and the other report's column discrepancy (14.1° against the trace's 25.2°) sits under it.

**6. The wording (MEET).**
- The rim-chord rule gains: "A face's boundary points stand inside every chord of its boundary. Where a boundary point of a face stands past one of that face's chords, by the one fold test, the chord pass cuts that chord at the point's foot on its edge, and does so until no point stands past one. This does not depend on the order edges are visited in."
- "The lattice keeps clear of the boundary" gains: "A point the lane places stands inside the face its chords bound. Where the triangulation joins such a point to a boundary chord it stands past, the point is taken out, never offered again, and the face is triangulated again. No point is added for such a fold."

**7. Measurements. MEET.**
- **Before Ev:** the flat shoulder ring, which decides whether the floor's scope "every face" is evidenced or only predicted; the N = 5 torus face's window and column count, because 8752's "5 expected" rests on it; and whether three large chords fold on the P1 frustum at 0.0728, the worked example's ground.
- **Only before building:**
  - rule 1 on the traced torus cells (N = 8: tube 0.1 with the box at 0.55, 0.8 and 0.85, tube 0.05 at 0.85; N = 5: tube 0.25 at 0.5);
  - rule 1 on the 12 faces that take fold rounds, and on the 72-cell pole map;
  - how many cuts the floor makes over the suites (zero expected on bodies that mesh today);
  - how many corrections a never-offered-again point leaves refused;
  - the floor at a tangent corner.

## For Ev

**Recommendation.** A triangle folded over a rim's chord comes from one of two causes, and each is mended where it starts. Confidence: likely.

1. **The point past the chord is one the mesher placed** (the thin torus). That point is taken out and the face is triangulated again. No point is ever added for such a fold. This adds a second half to the rule you approved on PR 6966, "the lattice keeps clear of the boundary".
2. **The point past the chord is another boundary point of the same face** (the shallow frustum). The chord pass, which picks every edge's points before any face is meshed, cuts that chord at the point's azimuth. The point then sits at a chord's end, where it cannot fold. This adds a clause to the rim-chord rule.
3. **What neither reaches refuses under its own name**, "this face's chords cross at this δ", with δ as the lever, not as `FoldedTriangle`.

**Terms.**
- *Chord*: the straight segment the mesh draws between neighbouring boundary points.
- *Past a chord*: the triangle made of the chord and the point faces into the surface, by the mesher's one fold test. On a flat ring this means the point lies between the chord and its arc.
- *The walk*: the lane that meshes a cylinder or cone face from its two rims only.
- *The chart arm*: the lane that lays its own grid of points and triangulates them with the boundary.

**Premise check.**
- **No lane could mesh the frustum's boundary.** Its rims (9 and 8 chords) cross: the small rim's point at 225° lies past the large rim's chord from 200° to 240° (computed). A boundary that crosses itself has no triangulation wound one way. The chart arm would refuse it too, as a crossing boundary (read, not run). The cause is the chord counts: each rim is chorded from its own circle, and nothing relates two rims of one face.
- **The torus's current cure can never succeed.** It adds a point at the folded triangle's centre, and that centre is past the same chord, a third as deep (computed, sure). The traces show these points walking onto the rim for 18 and 31 rounds.

**What changes.**
- Taking a point out happens only after a fold, so a face that meshes today is untouched (sure). The rounds are bounded by the number of points the mesher placed.
- A point taken out is never offered again. A point the error correction wanted there then leaves its face refused as over δ, which is a true, existing refusal.
- The cut happens only where a boundary point is past a chord, so meshes elsewhere are unchanged. Example: at δ 0.0728 the frustum's large rim gains three points (12 in all, uneven), and its small rim is unchanged.
- The cut applies to every face whose boundary crosses itself this way, including a flat shoulder ring. It is applied in rounds, so the result does not depend on the order edges are visited in. On two rims of one axis it ends after one or two rounds (computed). Where two edges meet tangentially it may not end, and the face refuses under item 3.
- I rejected giving a walked face's two rims one count. It densifies a taper's small end, does nothing for split edges or a flat ring, and would remove the quarter-turn width PR 8752 rests on.
- PR 8752's question is unchanged: the walked cylinder's quarter turn still binds. Its "5 is expected" still waits on item 1 being measured to mend the N = 5 torus.
- Reversible: yes. Each change is one clause added, and neither retires anything.

**Text this changes (yours to approve).** Two sentences, one under each of the two `[mesh.sizing]` bullets:
- Rim chords: "A face's boundary points stand inside every chord of its boundary: where one stands past a chord of its face, the chord pass cuts that chord at the point's foot, until none does."
- The lattice keeps clear: "A point the lane places that the triangulation joins to a boundary chord it stands past is taken out, never offered again, and the face is triangulated again; no point is added for such a fold."

**Confidence.**
- Two causes, two homes: likely.
- The frustum has no triangulation: sure for a flat ring, likely on the cone.
- The torus's current cure cannot converge: sure.
- Item 1 meshes the traced torus bodies: likely, unmeasured.
- The cut over one shared count: likely.

## For the orchestrator

- **Agreed with the other report now:** two causes, two homes; removal after a fold; a cut at the point's foot; a named refusal for what is left; the centre cure kept only for folds with no boundary side; 8752's input unchanged.
- **Where I still differ:**
  - The floor's scope is every face, the test being on the face's own boundary points. The other report scoped it to walked faces, pending the shoulder ring.
  - A removed point is never offered again. Otherwise the correction and the removal cycle.
  - The floor runs in rounds, all offenders cut together, which keeps it independent of the order edges are visited in.
- **Withdrawn from my first report:**
  - The test applied before the first triangulation ("the lens").
  - Repeated halving as the floor's shape.
  - "The corner-brick row is likely this class", now unsure: its triangles face away at all three corners.
- **Measure before Ev:** the shoulder ring (the floor's scope); the N = 5 torus window (the other report's discrepancy, 14.1° against 25.2°; 8752's claim rests on it); the three folding chords on the P1 frustum.
- **Measure only before building:** rule 1 on the traced torus cells, on the 12 fold-round faces and on the pole map; how many cuts the floor makes over the suites; corrections refused because a point was never offered again; the floor at a tangent corner.
- **Not checked:**
  - Whether the box section curves' points on the torus bodies stand past a rim chord. If they do, the floor applies there too.
  - Whether removal rounds share `MAX_FOLD_ROUNDS`. I would count them on the number of placed points alone.
- **Docs to change with the code:**
  - `FoldedTriangle`'s doc and the "gets a point inside it" wording in `trimmed.rs`.
  - "indices only grow" in `trimmed.rs`.
  - `chords.rs`'s "a pure function of … each adjacent face's lattice", which now also reads the face's other boundary points.

