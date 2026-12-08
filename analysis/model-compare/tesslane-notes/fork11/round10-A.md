# Round 10 reply (fork 11: the rim-chord fold)

Nothing run. "Read" is the checkout or the lane's 7d to 7h; "computed" is by hand; "assumed" is marked. Your reading of what round 9 settled is right, except that text P now changes (answers 1 and 2).

**1. Whose point is taken out: lattice nodes only. MOVED, on 7h.**
- The sentence names the lattice node. P's reason was half right: the lane can change a cure's or a correction's point too, but each comes back when taken out, and the two cycle (read, 7h).
- A fold whose lane corner is a cure's or a correction's point keeps the centre cure and its rounds, and refuses `FoldedTriangle` when they run out, as today. The eight such folds measured all end in a mesh (read).
- A correction's midpoint in a lens is not mended by this rule. I computed earlier that the centre of such a fold is past the same chord, so it would spend its rounds and refuse, loudly. None has been seen, so I make no rule for it.

**2. A fold of boundary points alone: no at-once refusal. MOVED; I withdraw item 3 as a rule about folds.**
- Its reason was that no added point can mend a fold no lane point made. 70 measured folds contradict that.
- Nothing needs to tell them apart. The cure's own budget decides, as today, and a fold it cannot mend refuses `FoldedTriangle` when the rounds run out. That name is still true: δ moves the chords.
- I looked for a narrower rule and found none the evidence supports. Limiting it to plane, cylinder and cone faces does not work: a triangle at a cone's apex is three boundary points, and the funnel's cone is one of the 12 faces (read; whether its folds are of that kind is not broken out).
- The case it was written for has no measured instance. A README sentence for it would be untested text.
- The new variant keeps one use: the `region.rs` refusal, where "this face's chords do not bound it" is literally true.

**3. The pole: nothing is left for this fork.** The lattice-node spelling does not touch the pole cure, so neither a named exception nor a return to the designers arises. My old item 4 ("the centre cure only for folds with at most one boundary corner") is wrong and becomes "every other fold keeps it". The nine cells refusing at 1e-7 are unchanged and belong to the sphere arm's own row.

**4. The foot: my repair was necessary but not enough. AMEND.**
- **The perpendicular foot does fire across the face** (re-checked, computed). On a plain cylinder at an odd count the rim point opposite a chord gives a triangle that is a tie on the same rim and negative on the other rim, with its foot at the chord's middle.
- **The nearest-point foot still fires on a good face** (computed). Take a plate with a dovetail slot, all straight sides: slot bottom from x = 1 to 2, mouth from 1.3 to 1.7. The mouth's corner stands past the slot's bottom side, and its nearest point on that side is strictly inside it. The rule would cut a side of a face with nothing wrong.
- **What was missing:** the point must be in the chord's lens, past the chord but not past its arc. A straight side has no lens. A hole's chords have theirs on the hole's side, so they never fire.
- **A test the code can decide:** the foot is the nearest point of the chord's own arc, strictly inside it (not of the whole curve, so opposite points land on an end). At the foot the point is on the face's side of the arc.
- **Checked against the cases** (computed): the hole filled today, the frustum and the flat ring all fire. The dovetail, the plain cylinder and a plate with a hole do not.
- **Amended first addition:**

"On a plane, cylinder or cone face no boundary point stands in the lens of a chord of the same face, between the chord and its arc. Where one does (the triangle of the chord and the point is wound against the face, by the one fold read; and the point of the chord's arc nearest it, its foot, is strictly inside the arc, with the point on the face's side of the arc there), the chord takes a point at such a foot, until none stands in a lens. Such a face unrolls flat, so a point in a chord's lens lies outside what the face's chords bound, though the face holds it: the chorded boundary crosses itself, or its loops no longer nest as the face's do, and no triangulation of that boundary is the face's. Every face is read against the same chords and the cuts of a round are applied together, so no order of edges is read."

**5. The two forms: neither is wrong; one caution each.**
- **Ring inside the outer polygon.** A ring may touch its outer loop at a shared point (read: `PinchWedge`'s doc describes such faces). "Inside" read strictly would refuse one, so a ring point equal to an outer point must pass. It also misses a hole inside another hole's chords.
- **Kept triangle on the face's side.** It needs each loop's direction. Where that is not stored, a loop's own signed area gives its inner side, but not for a loop that runs round a period (assumed, not read).

## For Ev

**Recommend: approve two additions to `crates/mesh/README.md`. The frustum and the thin torus then mesh, and PR 8752 (five pieces a turn) is unblocked.**

**Terms.**
- **Chord:** the straight side the mesh draws for a piece of a boundary circle. Its ends are **boundary points**, shared with the neighbouring face.
- **Lens:** the sliver of face between a chord and its arc. It is part of the face, but outside the mesh's outline.
- **Fold:** a triangle facing inward, which the mesher refuses to return.
- **Lattice node:** a point the mesher's own grid puts inside a face.

**The defect.** A triangle from a chord to a point in that chord's lens is a fold. It happens two ways.
- **The point is a lattice node** (thin torus less a box). Today's cure adds a point at the fold's centre, which is in the same lens.
- **The point is another boundary point of the same face** (shallow frustum: a small-rim point lies in the lens of a large-rim chord). No triangulation mends this; the chords are wrong.
- **At its worst it is silent.** A disc with a small hole in an outer chord's lens comes back with the hole filled, and nothing refuses (measured).

**What changes.**
1. **A lattice node that a fold joins to two boundary points is removed for good,** and the face is triangulated again. No point is added. It lives in the chart lane's fold cure.
2. **On a plane, cylinder or cone face, a boundary point in the lens of one of that face's chords gives that chord an extra point,** at the nearest point of its arc. It lives in the chord pass, because both faces must share the new point and no lane reads its neighbour (your ruling, PR 7485).
3. **Every other fold keeps today's cure and today's refusal.**

**Why these.**
- **Rule 1:** the boundary points are fixed for both faces, and a point the cure or the correction added comes back if removed. The lattice node is the one corner the mesher can give up.
- **Rule 2:** these surfaces unroll flat. There a boundary point in a lens means the chords cross, or a hole lands on the wrong side of another loop. No mesh of that boundary is the face.

**Withdrawn.** I had proposed refusing at once any fold made of boundary points alone. Measured: 70 of the 102 folds on faces that mesh today are of that kind, and the centre cure mends them. They keep it.

**Sooner, and not waiting on you.** The filled hole is being stopped by a check where the fill is decided. It can only refuse a mesh that would be wrong. Rule 2 then mends those faces.

**Evidence.**
- **Measured:** rule 1 meshes the thin torus at 8 pieces a turn (14 nodes out, 2 rounds) and at 5 (2 nodes, 1 round).
- **Measured:** rule 1 changes no other outcome: 48 pole cells as on main, the `mesh` ci set 495 of 495.
- **Measured:** the frustum meshes with its large rim split by hand at the three points rule 2 names.
- **Computed, not run:** rule 2 on the filled hole puts the hole inside the outline. It leaves plain cylinders, plates with holes and dovetail slots alone.
- **Not built:** rule 2's test itself. Not run: the slow set and a release build.

**Not covered.**
- Sphere faces beside a pole at the tightest tolerance still refuse; that has its own row.
- A fold on a point the cure or the correction added still refuses when the rounds run out. None seen.
- PR 8752's own clause is unchanged: a walked cylinder still needs under a quarter turn a piece.

**The text, first bullet ("Rim chords use the face's grid step"), added:** the sentence under answer 4 above.

**The text, second bullet ("The lattice keeps clear of the boundary"), added:**

"A lattice node that a triangle wound against its face joins to two boundary points is taken out for good, and the face is triangulated again; no point is added for such a fold. The two boundary points are fixed by the chords both faces share, and a point the fold's cure or the δ correction added comes back when it is taken out, so the lattice node is the one corner the lane can give up. The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's, so a triangle from the chord to a node there is the plainest such fold. Every other fold, one of boundary points alone included, keeps the cure at its centre."

**Confidence.** Rule 1: `sure` it mends the measured faces and costs nothing measured. Rule 2: `likely`; its geometry is computed and its one body is hand-split, but its test is not built. The lens test as now worded: `likely`; it has been amended twice in two rounds, each time by a counter-example found by hand.

## For the orchestrator

- **The lens test wants a measurement before it goes to Ev.** Without building the cut, count over the suites the boundary points the test fires on. It should be zero on every face that meshes today, and nonzero on the frustum, the flat ring and the filled hole.
- **Put the dovetail to the other designer.** It is against a sentence both signed, and against my own repair.
- **The cut's loop needs a round budget and a typed refusal.** I assume it ends (each cut makes shallower lenses) and did not prove it.
- **Under the lattice-node spelling, 7e's two cells were not re-run** (read from the order of rounds). The unit that builds rule 1 should show them.
- **The band on a walked cone** (round 9) is unchanged, and the same count answers it.
