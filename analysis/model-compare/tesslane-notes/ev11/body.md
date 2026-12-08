**One thing to decide, in the diff: two additions to `[mesh.sizing]` in `crates/mesh/README.md`, one under each of two bullets you approved ("Rim chords use the face's grid step", your S29 review; "The lattice keeps clear of the boundary", your PR 6966). Two designers weighed it over eleven rounds and sign the same text, word for word. Nothing here merges until you answer.**

**This replaces the text this PR opened with.** Measurements that arrived after it opened showed three of its sentences wrong ("What the measurements changed", below). If you read the earlier version, this is the one to answer.

This is the cure PR 8752 said would come separately: the fold that has to be mended before N can come down.

**The defect.** The mesh draws a boundary circle (a rim) as straight chords. The sliver of a face between a chord and its arc is that chord's *lens*: the face's chart counts it inside the face, and the mesh's outline leaves it outside. A point in a lens, joined to its chord, makes a triangle wound into the face, which `[mesh.winding]` refuses. Nothing in the mesher knows the lens today. It shows when a chord's sag reaches across the face: a small chamfer or step on a turned part, or a thin tube, at a coarse δ. At its worst it is silent: a disc with a small hole inside an outer chord's lens comes back with the hole filled and nothing refuses (measured; `work/tesslane/a-hole-inside-an-outer-chords-lens-is-filled-and-nothing-refuses.md`, P1).

**Is this the right cure?** Recommended: yes, both additions.

1. **A lattice node (a point of the mesher's own grid) that a fold joins to two boundary points is taken out for good,** and the face is triangulated again; no point is added. Today's cure adds the folded triangle's centre, which lies in the same lens nearer the rim, so it cannot succeed at any budget (measured: 18 and 31 rounds walking onto the rim). A face that meshes today is untouched, because the rule acts only on a fold.
2. **On a plane, cylinder or cone face, a boundary point in the lens of one of that face's chords gives that chord one more point,** at the point of its arc nearest the offender. The step that picks every edge's points, before any face is meshed, makes the cut, so both faces on the edge share it. It is stated for those three surfaces because they unroll flat: there a boundary point in a lens means the chorded outline crosses itself or a hole has landed outside its loop, and no mesh of that outline is the face.
3. **Every other fold keeps today's cure and today's refusal.**

**What the measurements changed** since this PR opened:
- *Rule 1 was "a point joined to a chord it stands past".* On the thin torus that leaves four folds whose node shares no chord with them, and no mesh (measured). The rule that meshes it is the one above: any fold with two boundary corners.
- *Rule 1 said "a point the mesher placed".* Taking out points the fold cure or the δ correction added brings them straight back, and the two cycle: 21 of 48 sphere-pole cells that mesh today then refuse (measured). Confined to lattice nodes, no outcome changes on those cells or on the `mesh` ci set, 495 of 495 (measured).
- *"A fold of boundary points alone refuses at once" is withdrawn.* On the faces that take cure rounds today, 70 of 102 folds are of that kind and today's cure mends them (measured). They keep it.
- *Rule 2's test was "past a chord, with its foot inside the chord".* Read on the straight chord it fires across a plain cylinder at an odd chord count; read on the chord's whole curve it fires on a dovetail slot's corner, a face with nothing wrong (computed by a designer; the second since measured). The lens test above fires on the frustum, the flat ring and the filled hole, and not on plain cylinders, plates with holes or a dovetail slot (measured, next paragraph).

**Counted** (trace 7i: a throwaway hook after the chord pass, no cut built). Read in space, the lens test fires on no plane, cylinder or cone face that meshes right today, at eight pieces a turn and at five. Over the `mesh` ci set (2,018 meshings, 20.85 million pairs of a chord and a boundary point at eight) it fires on 4 pairs, all in one body its own test holds to a refusal (a thin D prism). It fires on the frustum (3 pairs), the flat ring (3) and the filled hole (16), and on none where the same disc meshes right. The nearest-point test it replaced fires 157 times in that set, on bodies that mesh right among them (a notched pipe), and on a dovetail slot's sides, plain and with a curved bottom, so that counter-example is measured. With their chords cut by hand where the test names, the flat ring and the filled hole mesh clean, the hole present. On torus faces the same test fires on right meshes, which is why the rule does not name the torus. Not read: the slow set and `sweep`.

**One sentence is with the designers again; the rule is not.** On the frustum at one height (0.0231, radii 0.95 and 1) main refuses with a strict fold and the test fires, but the unrolled chords do not cross (they cross only below 0.0228, computed). The test is right there and the cut is needed; the first addition's reason ("such a face unrolls flat, so … the chorded boundary crosses itself, or its loops no longer nest") says a little more than is true of that face. I have asked both designers for the sentence they sign in its place and will put it here and in the diff. If you answer before then, your answer is taken for the rule, and the reason sentence follows.

**What you would see.** Rims change only where a point stands in a lens. On the measured frustum at δ 0.0728 the large rim goes from 9 chords to 12, uneven (15° to 40°), and the small rim keeps its 8. PR 8752's clause is unchanged (the walked cylinder's quarter turn still binds), and so are the clearance box and its planned move to 1/2, which would not reach a lens.

**Measured** (the traces are in `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`, 7a to 7h):
- The frustum folds at three chords, as computed. With its large rim split by hand at the three points rule 2 names, it meshes closed at both δ that refuse today.
- A flat shoulder ring of the same radii refuses on the planar lane at the same δ, under a crossing-boundary error whose comment calls a valid body corrupt. So the defect is not the cone's alone, and it is narrow: 3 δ of 42 on that ring.
- With rule 1 (hacked in, not committed), the thin torus meshes closed and outward at 8 pieces a turn (14 nodes out, 2 rounds), and the torus face that refuses at 5 pieces a turn meshes (2 nodes, 1 round).
- On a torus, a far rim's point reads past a chord at any tube thickness (0.25, 0.1, 0.01 alike), so the torus and the sphere are left out of rule 2.

**Not built, not run:** rule 2's cut (its test is counted, above); the slow set and a release build under rule 1.

**Sooner, and not waiting on you.** The filled hole is being stopped by a typed refusal where the mesher decides what is filled (`crates/mesh/src/region.rs`). Both designers: it can only refuse a mesh that would be wrong, so it is not this decision. Rule 2 then mends those faces and the refusal stays as a backstop.

**Not chosen**, each by both designers:
- *Keep such points from being laid in the first place*, the way the clearance works. The test it needs also flags points across a thick tube, and it moves meshes that are fine today.
- *Take out every point the mesher placed.* Measured to cycle.
- *Cut on every surface.* On a torus a far rim's point reads past a chord with nothing wrong.
- *One chord count for both rims of a face.* It chords a taper's small end as its large end, and removes the width PR 8752 rests on.
- *A finer even count.* 71 chords for a face a thousandth of its radius wide, where a cut adds one to three points.
- *Refuse only.* True, but an everyday chamfer still refuses at some δ.

**Not covered.** Sphere faces beside a pole at the tightest tolerance still refuse; that has its own row. A fold on a point the cure or the correction added still refuses when the rounds run out; none has been seen.

**After your answer.** The unit that builds it stacks on this branch and the two merge together, so the README does not say what the code does not yet do. Left to the code: where "nearest" and "the face's side of the arc" are measured on a cone or cylinder (the designers read it as in the unrolling), the cut's round budget and its typed refusal, and rule 1's rounds. The rows are `work/tesslane/a-shallow-frustum-walks-into-a-fold.md` (P1) and `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md` (P2).

**One citation I could not confirm.** Designer A's section gives "no lane reads its neighbour" as your ruling in PR 7485. PR 7485 is your decision that a side two faces both make is split at one shared point; I did not find that sentence in it or in the README. Rule 2 does not rest on it: the cut is in the chord pass because both faces on the edge must share the new point.

**The designers' own words** follow: each one's final section whole, then its first report from before either had seen the other's. The replies of the rounds between are superseded by the final sections; I can post any of them here if you want one.

<details><summary>Designer A, for Ev: final (round 11)</summary>

` below.

**2. The second bullet's text: mine, unchanged. STANDS.**
- The other text says "so the node is the one corner this lane can change" before it has said why a cure's point is not one. In mine the "so" follows from what precedes it.
- Its last sentence names two kinds of fold that keep the centre cure. A fold with one boundary corner and two lattice nodes is neither, and keeps it too (read: the pole test in `trimmed.rs`). "Every other fold" covers all of them.

**3. The count: as you ask, with five additions. AMEND.**
- **Add the bodies that tell the two tests apart:** the dovetail, the crowned dovetail, a plain cylinder at an odd chord count, a plate with a hole well inside. The suites may hold none of them (assumed), and then both tests read zero and the count decides nothing.
- **Count at five pieces a turn as well as eight.** The opposite-point case appears at odd counts, and the rule has to hold after PR 8752.
- **For each face a test fires on, report what main does with that body today.** A fire on a face that meshes right is the finding.
- **Have the lane say which read it used:** `validate::folded` itself, ties included, on the chord in its own direction on that face; and whether "nearest" was taken in space or in the unrolling.
- **Hand-split the other two bodies,** as 7f did for the frustum: the filled hole's outer chord at the hole's azimuths, and the flat ring at 135°, 180° and 225°. That turns "computed" into "measured" for all three before Ev reads it.

**4. `## For Ev` moves in its evidence and confidence only; whole below.**

## For Ev

**Decision asked: approve two additions to `[mesh.sizing]` in `crates/mesh/README.md`.** One goes under each of two bullets you approved: "Rim chords use the face's grid step" (your review, S29) and "The lattice keeps clear of the boundary" (your PR 6966). The frustum and the thin torus then mesh, and PR 8752 (five pieces a turn) is unblocked. Confidence: `likely`.

**Terms.**
- **Chord:** the straight side the mesh draws for a piece of a boundary curve. Its ends are **boundary points**, shared with the neighbouring face.
- **Lens:** the sliver of face between a chord and its arc. It is part of the face, but outside the mesh's outline.
- **Fold:** a triangle facing inward, which `[mesh.winding]` refuses.
- **Lattice node:** a point the mesher's own grid lays inside a face.

**The defect.** A triangle from a chord to a point in that chord's lens is a fold. It happens two ways.
- **The point is a lattice node** (thin torus less a box). Today's cure adds the fold's centre, which lies in the same lens (computed).
- **The point is another boundary point of the same face** (shallow frustum: a small-rim point in the lens of a large-rim chord). No triangulation mends this; the chords are wrong.
- **At its worst it is silent.** A disc with a small hole in an outer chord's lens comes back with the hole filled, and nothing refuses (measured).

**What changes.**
1. **A lattice node that a fold joins to two boundary points is taken out for good,** and the face is triangulated again. No point is added. It lives in the chart lane's fold cure.
2. **On a plane, cylinder or cone face, a boundary point in the lens of one of that face's chords gives that chord an extra point,** at the nearest point of its arc, before any face is meshed. It lives in the chord pass, because both faces must share the new point and no lane reads its neighbour (your ruling, PR 7485).
3. **Every other fold keeps today's centre cure and today's refusal.**

**Why these.**
- **Rule 1:** the boundary points are fixed for both faces, and a point the cure or the correction added comes back if removed (measured: the two cycle). The lattice node is the one corner the mesher can give up.
- **Rule 2:** these surfaces unroll flat. There a boundary point in a lens means the chords cross, or a hole lands on the wrong side of another loop. No mesh of that boundary is the face.
- **Why the lens, and not just "past the chord":** the corner of a dovetail slot stands past the slot's bottom side on a face with nothing wrong (computed). Only a point between a chord and its arc marks the defect.

**Sooner, and not waiting on you.** A check where the mesher decides which side of the boundary is filled now refuses the filled hole. It can only stop a mesh that would be wrong. Rule 2 then mends those faces, and the check stays as a backstop.

**Evidence.**
- **Measured:** rule 1 meshes the thin torus at 8 pieces a turn (2 rounds) and at 5 (1 round).
- **Measured:** rule 1 changes no other outcome: 48 pole cells as on main, the `mesh` ci set 495 of 495.
- **Measured:** the frustum meshes with its large rim split by hand at the three points rule 2 names.
- **Measured:** 70 of 102 folds on faces that mesh today are of boundary points alone, and the centre cure mends them. That is why rule 3 keeps it.
- **Computed, not run:** rule 2's test fires on the frustum, the flat ring and the filled hole. It leaves plain cylinders, plates with holes and dovetail slots alone.
- **Being counted now:** how many boundary points the test fires on across the suites. Zero is expected on every face that meshes today.
- **Not built:** rule 2's cut itself. Not run: the slow set and a release build.

**Not chosen.**
- Taking out every point the mesher placed: measured to cycle with the cures, and to change 21 cells that mesh today.
- Refusing at once every fold of boundary points alone: it would refuse faces the cure mends.
- Rule 2 on a torus or sphere: a far rim's point reads past a chord there with nothing crossing (measured).
- One shared chord count for both rims: it densifies faces that do not need it and would change PR 8752.

**Not covered.**
- Sphere faces beside a pole at the tightest tolerance still refuse; that has its own row.
- A fold on a point the cure or the correction added still refuses when its rounds run out. None seen.
- PR 8752's own clause is unchanged: a walked cylinder still needs under a quarter turn a piece.

**The text, rim chords bullet, added:**

"On a plane, cylinder or cone face no boundary point stands in the lens of a chord of the same face, between the chord and its arc. Where one does (the triangle of the chord and the point is wound against the face, by the one fold read; and the point of the chord's arc nearest it, its foot, is strictly inside the arc, with the point on the face's side of the arc there), the chord takes a point at such a foot, until none stands in a lens. Such a face unrolls flat, so a point in a chord's lens lies outside what the face's chords bound, though the face holds it: the chorded boundary crosses itself, or its loops no longer nest as the face's do, and no triangulation of that boundary is the face's. Every face is read against the same chords and the cuts of a round are applied together, so no order of edges is read."

**The text, lattice bullet, added:**

"A lattice node that a triangle wound against its face joins to two boundary points is taken out for good, and the face is triangulated again; no point is added for such a fold. The two boundary points are fixed by the chords both faces share, and a point the fold's cure or the δ correction added comes back when it is taken out, so the lattice node is the one corner the lane can give up. The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's, so a triangle from the chord to a node there is the plainest such fold. Every other fold, one of boundary points alone included, keeps the cure at its centre."

**Confidence.** Rule 1: `sure` it mends the measured faces and costs nothing measured. Rule 2: `likely`; its test is computed on six shapes by hand and built on none, and one body is hand-split. The lens wording: `likely`; I looked for a counter-example this round and found none, but it was amended twice before by ones found by hand.

</details>

<details><summary>Designer B, for Ev: final (round 11)</summary>

**Recommendation: approve two additions to `crates/mesh/README.md` `[mesh.sizing]`.** One goes under "Rim chords use the face's grid step" (your review, S29) and one under "The lattice keeps clear of the boundary" (your PR 6966). The shallow frustum and the thin torus then mesh, and the refusal that held PR 8752's five pieces a turn goes away. Both designers recommend this text. Confidence: likely.

**Terms.**
- **Chord:** the straight side the mesh draws for a piece of a curved boundary. Its ends are **boundary points**, shared with the neighbouring face.
- **Lens:** the sliver of face between a chord and its arc. It is part of the face but outside the mesh's outline.
- **Fold:** a triangle facing into the surface, which the mesher refuses to return.
- **Lattice node:** a point the mesher's own grid places inside a face.

**The defect.** A triangle from a chord to a point in that chord's lens is a fold. It happens in two ways.
- **The point is a lattice node** (a thin torus less a box). Today's cure adds a point at the fold's centre, which is in the same lens. It can never succeed (computed; measured as 18 and 31 rounds walking onto the rim).
- **The point is another boundary point of the same face** (the shallow frustum: a small-rim point lies in a large-rim chord's lens). No triangulation can mend this, because the chords themselves are wrong.
- **At its worst it is silent.** A plate with a small hole in an outer chord's lens comes back with the hole filled, and nothing refuses (measured).

**What changes.**
1. **A lattice node that a fold joins to two boundary points is removed for good,** and the face is triangulated again. No point is added.
2. **On a plane, cylinder or cone face, a boundary point in the lens of one of that face's chords gives that chord an extra point,** at the point of its arc nearest it. This happens in the chord pass, before any face is meshed, so both faces sharing the edge get the new point.
3. **Every other fold keeps today's cure and today's refusal.**

**Why these.**
- **Rule 1:** the boundary points are fixed for both faces. A point the cure or the correction added comes back if it is removed (measured: removing those cycles and refuses 21 cells that mesh today). So the lattice node is the one corner the mesher can give up.
- **Rule 2:** these surfaces unroll flat. There, a boundary point in a lens means the chords cross, or a hole lands outside its loop, and no mesh of that boundary is the face.
- **The test is the lens, not merely "past a chord".** A dovetail slot's corner stands past the straight slot bottom, but a straight side has no lens, and nothing is wrong with that face (computed).

**Withdrawn.** We had proposed refusing at once any fold made of boundary points alone. On the faces that fold today, 70 of 102 folds are of that kind, and today's cure mends them (measured). They keep it.

**Sooner, and not waiting on you.** The filled hole is being stopped by a check where the mesher decides what is filled. It can only refuse a mesh that would be wrong. Rule 2 then mends those faces, and the check stays as a backstop.

**Evidence.**
- Measured:
  - rule 1 meshes the thin torus at 8 pieces a turn (14 nodes out, 2 rounds) and at 5 (2 nodes, 1 round);
  - it changes no other outcome: the 48 sphere-pole cells end as on main, and the `mesh` ci set passes 495 of 495;
  - the frustum meshes with its large rim cut by hand at the three points rule 2 names;
  - a flat ring of the same radii fails the same way on another lane;
  - on a torus a far rim's point reads past a chord at any tube thickness, so the torus and the sphere are left out of rule 2.
- Computed, not run: rule 2 fires on the frustum, the flat ring and the filled hole, and leaves alone plain cylinders, plates with holes and dovetail slots.
- Being counted before this is final: the boundary points rule 2's test fires on, over the test suites (expected zero on every face that meshes right today).

**Not chosen.**
- Removing lens points before triangulating. It needs a rule for which chords a point stands beside, and it changes meshes that are fine today.
- Removing every point the mesher placed: measured to cycle.
- Applying rule 2 on every surface: on a torus it fires with nothing wrong (measured).
- One shared chord count for both rims, or finer even counts. These densify faces that do not need it, and the shared count would change PR 8752's input.

**Not covered.**
- Sphere faces beside a pole at the tightest tolerance still refuse; that has its own row.
- PR 8752's own clause is unchanged: a walked cylinder still needs every piece under a quarter turn.

**The text, first bullet, added:** "On a plane, cylinder or cone face no boundary point stands in the lens of a chord of the same face, between the chord and its arc. Where one does (the triangle of the chord and the point is wound against the face, by the one fold read; and the point of the chord's arc nearest it, its foot, is strictly inside the arc, with the point on the face's side of the arc there), the chord takes a point at such a foot, until none stands in a lens. Such a face unrolls flat, so a point in a chord's lens lies outside what the face's chords bound, though the face holds it: the chorded boundary crosses itself, or its loops no longer nest as the face's do, and no triangulation of that boundary is the face's. Every face is read against the same chords and the cuts of a round are applied together, so no order of edges is read."

**The text, second bullet, added:** "A lattice node that a triangle wound against its face joins to two boundary points is taken out for good, and the face is triangulated again; no point is added for such a fold. The two boundary points are fixed by the chords both faces share, and a point the fold's cure or the δ correction added comes back when it is taken out, so the lattice node is the one corner the lane can give up. The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's, so a triangle from the chord to a node there is the plainest such fold. Every other fold, one of boundary points alone included, keeps the cure at its centre."

**Confidence.**
- Rule 1: sure that it mends the measured faces and costs nothing measured.
- Rule 2: likely. Its geometry is computed and its one body was cut by hand, but its test is not built. Its wording was amended twice, each time by a counter-example found by hand; the count is the check.

</details>

<details><summary>Designer A, for Ev: first report, before seeing B's (superseded where the final differs)</summary>

**Recommendation.** "A triangle past a rim's chord" is two defects that share one picture. Fix each where its cause is. `likely`

1. **The point past the chord is the mesher's own** (the torus). The lane takes that point out and triangulates again. It never adds a point for this. Home: the chart arm's fold handling (`TrimmedFace::attempt`), as a second half of the rule you approved on PR 6966, "the lattice keeps clear of the boundary".
2. **The point past the chord is another boundary point of the same face** (the frustum). No lane can mesh that face, because its two rims' chords cross. The chord pass owes the face a boundary that can be triangulated. Home: `chords.rs`, beside its two existing floors.
3. **What neither reaches refuses under its own name.** A fold whose three corners are all boundary points says "this face's chords cross at this δ", names δ as the lever, and is no longer called `FoldedTriangle`.

The one real choice is the shape of 2: a cut where needed, one count for both rims, or refusal only (below). I lean to the cut, `unsure` against one count.

**Terms.**
- *Chord*: the straight segment the mesh puts between two neighbouring points of a boundary circle (a *rim*).
- *Past a chord*: point P is past chord AB when triangle A, B, P is wound against the face by the mesher's one fold test (`validate::folded`). On a flat ring that is "P lies between the chord and its arc".
- *Lattice node*: a point the mesher itself lays inside a face.
- *The walk*: the lane that meshes a cylinder or cone face between two rims from boundary points only.
- *The chart arm*: the lane that lays a lattice and triangulates it with the boundary.
- *Chord pass*: the step that chooses every edge's chord points once, before any face is meshed.

**Premise check.** The statement says neither lane "takes it apart". Three corrections.

- **The frustum cannot be taken apart by any lane.** The P1 body's large rim is a 9-gon and its small rim an 8-gon, and they cross: the small rim's point at 225° is outside the large rim's chord 200°→240°, between that chord's ends (computed in the cone's flat unrolling, which does not stretch it). A boundary that crosses itself has no triangulation wound one way, with or without added points. So the walk is not missing a cure. The chart arm would refuse the face too, as `Triangulation`, because it refuses crossing boundary sides (`constrain_boundary`; read, not run). The cause is upstream: each rim's count comes from its own circle (9 at radius 1, 8 at 0.95, at δ 0.0728; computed, agrees with the row), and nothing relates the two rims of one face.
- **The torus's cure cannot converge at any budget.** The cure adds the folded triangle's centre. On the torus's inner half a point nearer the rim and nearer the chord's middle is further past the chord, so the new point is past whenever the old one was (computed; the traces show it as 18 and 31 rounds walking onto the rim). `FoldedTriangle`'s own doc names this case and promises this cure for it. The cure has only ever worked on a different fold, the edge-on triangle beside a pole or apex: all 12 faces that take a fold round in the fast set are sphere and cone faces (read, trace 4).
- **The torus node is not an accident of that box.** The lattice counts its columns over the face's whole width in azimuth, which on a torus cut by a plane is wider than its rims' (the cut reaches further round at the tube's inner equator). So columns fall anywhere against the rim's chord points. Computed for the traced body (tube 0.1, plane at 0.85): 7 columns of 45.9° against 6 chords of 49.4°, the nearest column 1.7° from a chord's middle, which is the trace's number.

**What the code is missing.** One idea: the face the mesher fills is the one its chords bound, not the one its chart draws. The chart draws a rim as its arc. The mesh has the chord, and the sliver of surface between the two is not something the triangles can cover. The cone's chart arm already has this, since its plane draws the chord straight (read). The torus, sphere and cylinder arms and the walk do not.

**Rule 1, the lane's own point.** A folded triangle with a boundary chord as a side and a lane-placed point as its third corner: the point is removed and the face rebuilt.
- Makes true: a lattice node is kept only inside the face its chords bound. The rounds are bounded by the number of nodes, so this cure needs no budget.
- Leaves possible: after removals a chord may be joined straight to a boundary point past it, which is case 2 or 3.
- Consequence: the traced torus (tube 0.1, plane 0.85) loses the 12 nodes of two rows and meshes from the middle row, whose nodes are inside every chord (0.900 against 0.909; computed, not run). A face that meshes today with no fold round is untouched, because the rule acts only on a fold (sure, by construction).
- Reversible: yes, it is inside one lane.
- Not taken: deciding it before the first triangulation, which needs a rule for which chords a node "stands beside" that the triangulation answers for free. Raising the clearance to 1/2 does not reach it: the sliver is as deep as the rim's sag, here a whole row (computed).
- Not taken: loosening the fold test. The torus triangle faces away from the surface only at its two rim corners (−0.14) and towards it at the third (+0.79), and the mesh it makes is closed. But a vertex where a triangle faces away is what `[mesh.winding]` promises against, and the same test is right about the frustum.

**Rule 2, the boundary: three shapes.**
- **(a) Cut where needed (lean).** In the chord pass: where the walk's own triangle on a chord would fold with a boundary point as its third corner, the chord takes a point at that point's azimuth, repeated until none does. Every walked face gets a boundary the walk can mesh, and the mesh is as coarse as today everywhere else. Leaves: chords of uneven width on that rim, and the walked cylinder's quarter-turn limit stands.
- **(b) One count.** A walked face's two rims always carry the same azimuths (the larger count; a vertex on one rim puts a point on the other). Every walked quad is then flat, no walked triangle folds under half a turn (computed), and the walk becomes a plain zip. The walked cylinder's quarter-turn width disappears; that is the width PR 8752 names as holding N at 5, so (b) changes that question's input. Cost: a rim takes the finest count of any rim joined to it through walked faces, so a taper's small end is chorded as its large end. The cone's sizing already does that at fine δ, and `a-small-rim-inherits-its-cones-column-count` is the open complaint about it.
- **(c) Refusal only.** Item 3 alone. True and stated, but an everyday chamfer still refuses at some δ.
- Not on the list: a fixed width limit on rim chords. The chord that is safe at any alignment narrows without bound as the face thins (5° for a face 0.1% of its radius wide; computed), against "as coarse as possible".

**Worked example: the P1 frustum at δ 0.0728.** Rims at radius 1 (9 chords of 40°) and 0.95 (8 of 45°). The large chord 200°→240° passes 0.9397 from the axis at its middle. The small rim's point at 225° is at 0.95·cos 5° = 0.946, past it. That is the flat-ring figure; the cone's own test adds a small term for its height and agrees. Three large chords fold this way, with small-rim points at 135°, 180° and 225° (computed). Under (a) the large rim gains those three points, and each small-rim point then sits at a chord's end, where it cannot be past. Under (b) both rims take 9.

**Ratified text I would change.**
- `crates/mesh/README.md` `[mesh.sizing]`, "The lattice keeps clear of the boundary" (PR 6966). You approved the rule after three rounds of questions; your own words there are on the constant ("1/4 or something now with a plan for 1/2 later"). Add: a lane's point that the triangulation joins to a boundary chord it stands past is taken out. This extends the rule and changes nothing you decided.
- The same clause's rim-chord rule: add the floor of (a) or (b).
- The `MAX_FOLD_ROUNDS` line stays, for the pole fold only.
- Not ratified, changed with the code: `FoldedTriangle`'s doc and `trimmed.rs`'s "gets a point inside it", which promise a cure that cannot work for the case they name.

**Confidence.**
- Two defects, two homes: `likely`.
- The frustum has no triangulation: `sure` for a flat ring, `likely` on the cone.
- The torus cure cannot converge: `sure`.
- Rule 1 meshes the traced torus cells: `likely`, unmeasured.
- (a) over (b): `unsure`.
- A flat shoulder ring of the same radii refuses today for the same reason: `likely`, unmeasured.

</details>

<details><summary>Designer B, for Ev: first report, before seeing A's (superseded where the final differs)</summary>

**Recommendation: one missing idea fixes both lanes. Call it the *lens* of a boundary chord: the thin sliver of a face that lies between the arc and the straight chord the mesh draws in its place.** The face's chart counts that sliver as inside the face, but the mesh's boundary puts it outside. Any mesh point in it, joined to that chord, makes a folded triangle. Nothing in the mesher represents this sliver today. The fix is to say once, beside the fold read, what "past a boundary chord" means, and to apply that test up front in two places:

1. **The chord pass** (an extension of the rim-chord rule): an edge is chorded until no boundary point of either face it bounds lies in the lens of one of its chords. This cures the walk's frustum (`a-shallow-frustum-walks-into-a-fold`).
2. **The lattice** (an extension of "the lattice keeps clear of the boundary"): a node is not laid where it lies in a lens. Nothing is merged or moved, as now. This cures the torus less a box (`a-thin-torus-less-a-box-folds-past-its-rim-chord`).

The walk is unchanged. The fold cure stays for the folds it can cure (beside a sphere's pole). A fold over a boundary chord refuses at once rather than spending 32 rounds, because no number of rounds cures it (premise 2). Confidence in the recommendation: **likely**.

**Premise check: the question as asked would get a patch.**
- **The frustum is not a defect of the walk, and the chart arm would refuse it too.** Computed for the traced body (rims 0.95 and 1, the large rim in 9 chords of 40°, the small rim in 8 of 45°). Seen down the axis, the small rim's corner at 225° (radius 0.95) pokes past the large rim's chord, which passes 0.943 from the axis there. Around a point in that overlap, the boundary alone has a winding of −1. So every triangulation of those boundary points, with or without added points on the face, holds a triangle wound backwards in that view. The cone is a near-flat graph with a slope of about 11°. A triangle through three of its points tilts no more than that, so a triangle wound backwards in that view is folded. I computed that; the tilt bound is a standard property I assume, not prove. No walk order and no other lane can mesh this boundary outward. The rims' chord counts are what is wrong for this face.
- **The torus cure cannot converge, by construction.** Computed: when a triangle has one side on a chord and its third corner past it, its centroid is also past the chord, a third as deep and nearer the rim. So each round's point folds again, one step closer to the rim. That is exactly what the trace measured (points within 1e-8 of the rim).
- **The two refusals are one case: a rim chord's sag reaches across most of the face.** Computed from the traced numbers:
  - The frustum's 40° chord sags 0.060, which is more than the 0.05 gap between its rims.
  - The torus at N = 8 (tube 0.1, box at x ≥ 0.85): the 49.4° chord sags 0.091, against a tube of 0.1.
  - The torus at N = 5 (tube 0.25): the 80° chord sags 0.234, against a tube of 0.25.
  - At N = 8 with a tube of 0.25 the sag is at most 0.094, and that body meshes.
- **Neither existing rule reads the sag.** The rim-chord rule limits how far a chord runs along the edge, one lattice step on each chart axis. It says nothing about how deep the chord cuts into the face. The clearance keeps nodes a box of their own step away from the chart's side, and in the chart a rim is a straight line. On the thin torus the lens is about 0.9 rad deep in the tube angle, roughly one whole lattice step. So even the planned half-step clearance would not keep nodes out of it (computed).

**Worked example (computed).** The frustum at δ 0.0728 with the large rim in 10 chords of 36° instead of 9: a chord now sags 0.049, under the 0.05 gap. The worst small-rim corner (225°, 9° from the chord's middle) sits at 0.938, inside the chord's 0.951. Every triangle the walk writes then faces outward. The large rim is shared with the outer cylinder wall, and that wall gets the same ten chords.

**What this makes true, and what it costs.**
- No vertex of a face's mesh lies past a chord of that face's own boundary. So the walk's refusal over a rim becomes a backstop that should never fire. On a walked cylinder the only remaining way to fold is a piece wider than a quarter turn, which N ≥ 5 already excludes.
- Meshes change only where a point actually sits in a lens. In practice that means faces thinner than about one chord sag: small chamfers and steps on turned parts, thin tubes, torus fillets, all at a coarse δ. Those faces get finer rims, which is the coarsest chording that keeps `[mesh.winding]`. A fillet ring of width 0.1 on radius 1 needs about 7 chords (computed).
- An edge's chords now depend on the other edges of its two faces. The chord pass becomes a refinement repeated until nothing changes: it only ever refines, it does not depend on order, and the mesh stays a function of (body, δ).
- **Unsure:** whether that repetition always ends. Where two edges of one face meet tangentially (a corner of zero angle), the gap shrinks along with the chords. It then needs a budget and a typed refusal that names the cause. This should be measured before building.
- **Unsure:** whether a point the lane adds later (a correction's side midpoint) can land in a lens. If it can, the lane must place it by the same test or refuse typed. Measure first.
- It is reversible: both are additions to existing clauses.
- It should unblock PR 8752's N = 5 (likely). The N = 5 torus refusal is this case, and the walk's case is cured at every N.

**Other answers I weighed and rejected:**
- **Make the walk pick third corners off the chord's middle, or send shallow frustums to the chart arm.** Neither can work on the traced body (premise 1).
- **Chord every rim so that its lens is below the clearance band, everywhere.** This needs no new test, but the lens passes 1/16 of a step once δ/r is above about 0.03. That would densify ordinary rims at ordinary δ, against "as coarse as possible".
- **Refuse typed, naming δ as the lever.** The reason would be true, but it refuses valid bodies the viewer asks for at a coarse δ, and finer chords mesh them.
- **Narrow `[mesh.winding]` for faces thinner than a sag.** That breaks a promise you ratified per triangle.
- **Runner-up: the same test, applied after the fact.** A fold over a chord splits that chord, and both faces are meshed again. It covers points placed later too, at the cost of a retry loop across faces. It ends in the same meshes with worse structure. I lean to deciding before the first attempt, which matches how the clearance was ratified.

**Ratified text this changes (yours to approve):**
- `[mesh.sizing]` "Rim chords use the face's grid step" (your review, S29): it gains the lens clause.
- "The lattice keeps clear of the boundary" (your PR 6966): it gains the lens beside the clearance box. The box and its planned move to 1/2 are untouched, because they serve a different purpose (no triangle of zero area).
- The `FoldedTriangle` doc and the trimmed lane's fold comment are re-worded so that they no longer offer the cure as the remedy for a fold over a chord.

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
