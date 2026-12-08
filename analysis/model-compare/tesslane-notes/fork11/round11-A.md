# Round 11 reply (fork 11: the rim-chord fold)

Nothing run. "Read" is the checkout or the lane's 7a to 7h; "computed" is by hand; "assumed" is marked. Your reading of what round 10 settled is right.

**1. The first addition's test: the lens text. STANDS.**

- **The dovetail is a counter-example to the nearest-point text as built.**
  - A straight side is a chord in the code's own terms: "Line carriers: 1 chord" (read, `chords.rs` module doc).
  - Exempting straight sides does not save it. Give the slot's bottom a slight crown (an arc bulging into the slot): the mouth's corner is past its chord and its nearest point on the arc is inside the span (computed).
  - What it costs is not a wrong mesh. The rule would add two useless points to each such slot. But the README's reason would then be false: that corner does not lie outside what the chords bound.
- **The lens test: I found no counter-example.**
  - **The three bodies fire** (computed; the fold read is exact on a plane).
    - Filled hole: every hole point is past the chord 0° to 45°, inside the unit circle, with its foot inside the arc.
    - Flat ring (outer 40° chords, inner points every 45° at 0.95): the points at 135°, 180° and 225° fire. The outer chord stands 0.943, 0.940 and 0.943 from the axis there. Those at 45° and 90° do not (0.973, 0.954), and the one at 0° sits at a chord's end.
    - Frustum: the same three azimuths, where the lane measured the folds. Assumed: those folds are the triangles of a large chord and a small-rim point.
  - **Right faces do not fire** (computed).
    - The dovetail, plain and crowned: the corner is on the far side of the arc from the face.
    - A plain cylinder: a point on the same rim is a tie, but its nearest point on the arc is the arc's end. A point above a rim chord is never folded.
    - A hole's own chords: their lens is on the hole's side.
    - A thin spike of face between an arc and a side leaving its end: it fires, rightly. The chorded outline is inverted there.
- **One inexactness, on cones.** The fold read is taken in space, the crossing in the unrolling. On one frustum (radii 0.95 and 1, 40° chords) the read fires for heights up to 0.0234 and the unrolling crosses only up to 0.0228 (computed). In that band the rule cuts a chord the unrolling did not need cut. It costs one rim point and the walk's triangle there is a fold anyway. I did not show the read always fires where the unrolling crosses.
- **The text I sign** is my round 10 sentence unchanged; it is in `## For Ev` below.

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

## For the orchestrator

- **The two tests will likely read the same on today's suites.** Only the added bodies under answer 3 separate them. If the lane cannot add bodies, the dovetail stands as computed.
- **The cone band** (answer 1) makes the reason sentence slightly stronger than the truth on a cone: in the band the unrolled chords do not cross. I leave the sentence, since the cut there is harmless. Say so in the PR body if the count finds a face in the band.
- **For the builder of rule 2:** where "nearest" is measured, a budget and typed refusal for the cut's rounds, and a tie-break for two feet equally near.
- **The other designer's list of docs to change with the code** is right, and I have nothing to add to it.
