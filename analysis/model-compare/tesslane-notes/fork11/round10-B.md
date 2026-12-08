## Round 10 answers

**Your summary of what round 9 settled is right.** Text P; the refusal owed now goes in `region.rs`, cannot refuse a right mesh, and does not wait on Ev; the first bullet must not fix the number of cuts.

**1. Whose point is taken out: lattice nodes only. MOVED.**
- 7h measures it. Taking out only lattice nodes changes no outcome on the 48 meshed map cells or on the 495 ci rows. Taking out the cure's and the correction's points as well changes 21 cells and turns one ci row red, because those points come back and the two cycle.
- So "a point the lane placed" was wrong. The sentence now names a lattice node. A lattice node is laid once, before the first triangulation, so "for good" is true of it and ends.
- A fold whose lane corner is a cure's or a correction's point keeps the centre cure. Today that is all 8 measured two-boundary-corner folds, and every face meshes as on main.
- The correction midpoint landing in a lens, discussed in rounds 1 to 5, stays possible. It takes the centre cure and, if the cure cannot clear it, ends on the fold budget as `FoldedTriangle`, as today. It has never been measured, so nothing is built for it.

**2. A fold of boundary points alone: the centre cure, as today. MOVED, withdrawing "refuse at once".**
- 7h: 70 of 102 folds on the faces that fold today are of boundary points alone, and the centre cure mends them. Refusing them at once would refuse faces that mesh.
- The case the refusal was written for (a tube whose rims face each other, a chord opposite a point past it) did not appear in any cell measured.
- On plane, cylinder and cone faces the chord pass already keeps a boundary point from standing past a chord. On a torus or sphere such a fold takes the centre cure; if the cure cannot clear it, it refuses as `FoldedTriangle` at the budget's end, a true refusal.
- A rule that tells the two kinds apart (a triangle with a chord side and its opposite corner past it with its foot inside, where the centre provably cannot help) is decidable. Nothing needs it yet, so I would not build it.
- The new variant survives only as the name of `region.rs`'s check and of the chord pass's backstop.

**3. The pole: nothing is left. MEET.** Under the lattice-nodes rule all 48 meshed map cells and all 495 ci rows end as on main. The drop ran in 21 of those cells, and the cells folding at 1e-3 now mesh by dropping nodes.

**4. The foot: the repair checks out. I sign the first addition as written. MEET.**
- I checked the finding, by computation. Measured straight onto a chord, the foot of a point on the far side of a plain cylinder's circle lands at the chord's middle. The fold read on that triangle is a tie at best, so the test would fire on bodies that mesh right today.
- Measured as the nearest point of the chord's own curve, the foot of an opposite point is an end of the arc, not strictly inside, so it does not fire. On the frustum and on 7g's hole the nearest point is at the same azimuth, inside the span, so it fires as intended. The rim points beyond a hole have their nearest point on the hole's far arcs at an arc's end, so they do not fire.
- Likely, not shown: on a convex arc, every point inside the lens has its nearest point of the arc inside the span, so the repair loses no true case.
- "The chord takes a point at such a foot" leaves the number of cuts to the code.
- The builder must state where "nearest" is measured: on the face, in its unrolling, which for coaxial rims is the azimuth.

**5. The refusal owed now: neither form is wrong, with two notes for the unit.**
- The ring-inside form is sound but partial: it misses a hole that lands inside another hole's chords.
- The side form is the complete one. But a side the loop traverses twice (a seam, a slit, a pinch) has the face on both of its sides, and must be exempt or read per traversal. Otherwise it refuses right meshes.

## For Ev

**Decision asked.** Approve two additions to `[mesh.sizing]`, one under each of two bullets you approved earlier: "Rim chords use the face's grid step" (your review, S29) and "The lattice keeps clear of the boundary" (your PR 6966). Both designers recommend the same text. Confidence: likely.

**The defect.**
- The mesh draws a curved boundary as straight *chords*. The sliver of a face between a chord and its arc is that chord's *lens*. The face's chart counts it as inside the face; the mesh's boundary leaves it outside, and nothing in the mesher knows this.
- A point in a lens, joined to its chord, makes a triangle that faces into the surface, which `[mesh.winding]` refuses.
- It shows up where a chord's sag reaches across a face: a small chamfer or step on a turned part, a thin tube, a small hole near an edge, all at a coarse δ.
- At worst it is silent: a plate with a small hole near its rim meshes today with the hole filled, and nothing refuses (measured).

**What to do.**
1. **A grid point the mesher laid (a *lattice node*) that an inward-facing triangle joins to two boundary points is taken out for good, and the face is triangulated again.** No point is added.
   - The two boundary points are fixed for both faces that share them, so the node is the one corner this lane can change.
   - Today's cure instead adds the triangle's centre, which on a lens fold lies past the same chord, nearer the rim. It cannot succeed (computed, sure; measured as 18 and 31 rounds walking onto the rim).
   - Points the mesher adds later (a cure's point, a correction's point) are not taken out. Taking them out was measured to cycle, because they come back.
2. **On a plane, cylinder or cone face, a boundary point that stands past a chord of its own face cuts that chord at its foot**, the point of the chord's curve nearest it, before any face is meshed.
   - These surfaces unroll flat. There such a point lies outside what the face's chords bound, though the face holds it: the boundary crosses itself, or a hole lands outside its loop. No lane can mesh that boundary.
   - The foot must be the nearest point on the curve. Measured straight onto the chord, the rule would cut every rim of a plain cylinder at an odd chord count (computed).
3. **Every other fold keeps today's centre cure**, including the folds of boundary points alone. On today's folding faces those are 70 of 102 folds, and the cure mends them (measured).

**Sooner, and not waiting on this decision.** A check where the mesher decides which side of the boundary is filled refuses a face whose hole lies outside its outer chords, or whose chords cross. It can only stop wrong meshes. Rule 2 then mends those faces, and the check stays as a backstop.

**What it does to meshes.**
- Rule 1 acts only on a fold, so a face that meshes today with no fold is untouched (sure). On the faces that fold today, nothing changes (measured over the pole map and the ci set).
- Rule 2 changes a rim only where a boundary point stands past one of its chords. On the measured frustum at δ 0.0728 the large rim gains points at 135°, 180° and 225°; the small rim keeps its 8.
- PR 8752's question is unchanged: the walked cylinder's quarter turn still binds. The N = 5 torus face that refused meshes under rule 1 (measured).
- The clearance box and its planned move to 1/2 are untouched. 1/2 would not reach a lens, which is as deep as the rim's sag.
- Both additions can be reversed.

**Measured.**
- The shallow frustum folds at three chords. Cut by hand at those three points, it meshes closed.
- A flat shoulder ring of the same radii refuses on the planar lane at the same δ, so this is the boundary's defect, not one lane's.
- The plate with a hole of radius 0.01 at 0.97 from the axis: the hole is filled at δ 1e9, 1 and 0.1, with no refusal. Rule 2 moves the hole inside the polygon (computed, not run).
- The traced thin torus meshes closed and outward once its folded lattice nodes are taken out, in two rounds; the N = 5 face meshes in one.
- Over the 48 meshed sphere-pole cells and the 495 ci rows, rule 1 changes no outcome.
- A torus's far rim reads "past" a chord at every tube thickness, which is why the torus and the sphere are not on rule 2's list.

**Not chosen.**
- Dropping lens points before triangulating. It needs a rule for which chords a point stands beside, and it moves meshes that are fine today.
- Taking out every point the mesher placed. Measured to cycle with the cures, and to refuse 21 cells that mesh today.
- Refusing every fold of boundary points alone. It would refuse faces the cure mends today.
- Rule 2 on every surface. On a torus a far rim's point reads "past" with no crossing (measured).
- One shared chord count for both rims, or finer even counts. These densify faces that do not need it, and the shared count would change PR 8752.

**The text.**
- Rim chords gains: "On a plane, cylinder or cone face no boundary point stands past a chord of the same face. Where one does (the triangle of the chord and the point is wound against the face, by the one fold read, and the point of the chord's curve nearest it, its foot, is strictly inside the chord's span), the chord takes a point at such a foot, until none stands past. Such a face unrolls flat, so a point past a chord there lies outside what the face's chords bound, though the face holds it: the chorded boundary crosses itself, or its loops no longer nest as the face's do, and no triangulation of that boundary is the face's. Every face is read against the same chords and the cuts of a round are applied together, so no order of edges is read."
- The lattice keeps clear gains: "A lattice node that a triangle wound against its face joins to two boundary points is taken out for good, and the face is triangulated again; no point is added for such a fold. The two boundary points are fixed by the chords both faces share, so the node is the one corner this lane can change. The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's, so a triangle from the chord to a node there is the plainest such fold. A point the lane adds later is not taken out, since it would come back; its folds, and folds of boundary points alone, keep the centre cure."

**Confidence.**
- Two causes, two homes: likely.
- No lane can mesh a frustum boundary that crosses itself: sure on a plane (measured), likely on a cone.
- Rule 1 as now worded: measured on the thin torus, the N = 5 face, the pole map and the ci set.
- The foot as defined leaves cylinders and plates with holes alone: likely, computed, not run.

## For the orchestrator

- **Withdrawn this round:** the boundary-only refusal "at once" and its sentence in text P. The variant is now only the name of the region check and the chord pass's backstop.
- **For the region unit:** both forms are acceptable. The side form needs an exemption for sides a loop traverses twice (seam, slit, pinch).
- **Before building rule 2:** count, over the suites, the boundary points past a chord under the nearest-point foot. Zero is expected on every face that meshes today. The same count answers the other designer's tie concern on walked cones.
- **The code's to decide:**
  - where "nearest" is measured (the unrolling);
  - a tie-break between two equally near feet;
  - the cut pass's budget;
  - rule 1's rounds, bounded by the lattice's node count.
- **Docs to change with the code:**
  - `FoldedTriangle`'s Display text;
  - in `trimmed.rs`, the census comment, "gets a point inside it" and "indices only grow";
  - in `chords.rs`, "a pure function of…";
  - in `planar.rs`, "corrupt input geometry".

