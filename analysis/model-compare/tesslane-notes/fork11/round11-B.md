## Round 11 answers

Nothing run. "Read" means the checkout or the lane's measurements 7d to 7h; "computed" means by hand; assumptions are marked. Your reading of what round 10 settled is right.

**1. The first addition's test: I sign the lens text. MOVED.**
- **The dovetail is a counter-example to the nearest-point text as it would be built** (computed).
  - A straight edge is chorded as one chord (read: `chords.rs`, "Line carriers: 1 chord"), so the slot bottom from x = 1 to 2 is a chord.
  - The mouth's corner at x = 1.3 lies on the slot's side of that line, so the triangle of that chord and the corner faces inward and the fold read calls it past. Its nearest point, (1.3, 0), is strictly inside the side.
  - The rule would cut a side of a face with nothing wrong, and the reason sentence ("the chorded boundary crosses itself") would be false of it. The cascade does stop after that one cut: both new sub-sides have their nearest point at an end. But one cut on a right face is already the defect.
- **The lens test clears it.** A straight side's arc is its chord, so its lens is empty, and no point can be past the chord while on the face's side of the arc.
- **Checked against the three measured bodies** (computed). Each fires: the point's foot on the large or outer arc is at its own azimuth, strictly inside the arc, and the point lies on the face's side.
  - The frustum: the small-rim point at 225°, radius 0.95, against the large arc.
  - The flat ring: the same point.
  - The filled hole: the hole's points at 0.96 to 0.98 against the outer arc.
- **No counter-example of its own that I can find.**
  - A plain cylinder's opposite point has its foot at an end of the arc, so it does not fire.
  - A hole's chords sag into the hole, so their lens is not part of the face and never fires.
  - A ring that touches its outer loop at a pinch does fire for ring points near the pinch that lie in the outer chord's lens. Those points are outside the outer chorded polygon, so today that face already refuses or meshes wrong, and firing there is right.
  - Two cases remain where I can only lean, not show: the tie on a walked cone (the other designer's concern, round 9), and where "the face's side of the arc" is decided on a cone or a cylinder. My reading: on the surface, in the face's unrolling, where both the point and the arc lie. The builder states it. The count answers both.
- **The text I sign** is the other designer's amended first addition, word for word. It is in "The text" below.

**2. The second bullet's text: I sign the other designer's. MOVED.**
- Its reason, that a point the cure or the correction added comes back when taken out, is the measured one (7h). "The one corner the lane can give up" is truer than my "the one corner this lane can change".
- Its last sentence names what keeps the centre cure without a second clause.
- The text is in "The text" below.

**3. The count: right as you put it, with four additions. AMEND.**
- Also count on the dovetail plate. Expect the nearest-point test to fire and the lens test not to; this is the one body that separates the two tests.
- Also count on a ring tangent to its outer loop at a pinch (`PinchWedge`'s faces, read). Expect the lens test to fire only where today's mesh refuses or is wrong; say which.
- For every point the lens test fires on in a walked cone face, report whether the fold read was a tie. That answers the walked-cone band.
- Report the thin-torus faces of 7e too. They should fire nothing, because the rule is not asked on a torus.
- **Before Ev:** the count. Zero on every face that meshes right today, nonzero on the three bodies.
- **Only before building:**
  - 7e's two cells re-run under the lattice-node spelling (today read from the order of rounds);
  - the cut's budget and whether it ends;
  - the slow set.

**4. My For Ev moves.** It is given whole below.

## For Ev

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

## For the orchestrator

- **The count's additions** (answer 3): the dovetail plate, a pinch ring, ties on walked cones, and 7e's torus faces as a zero control.
- **The code's to decide:**
  - where "the face's side of the arc" and "nearest" are measured on a cone or a cylinder (I read: in the unrolling);
  - a tie-break between two equally near feet;
  - the cut's round budget and its typed refusal;
  - rule 1's rounds, bounded by the lattice's node count.
- **Before building:** 7e's two cells under the lattice-node spelling; the slow set; a release run.
- **Not verified by me:** the other designer's citation of PR 7485 for "no lane reads its neighbour". My For Ev states the reason without that citation.
- **Docs to change with the code:**
  - `FoldedTriangle`'s Display text;
  - `trimmed.rs`: the census comment, "gets a point inside it" and "indices only grow";
  - `chords.rs`: "a pure function of…";
  - `planar.rs`: "corrupt input geometry".

