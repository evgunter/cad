# Round 4 reply (fork 11: the rim-chord fold): confirmation

Nothing run.

**1. Is the reading right?** MEET. All four points are as I hold them. On the fourth I was the one keeping the list; answer 3 removes that difference.

**2. One text.** MEET: a merge, rule first and reason after. It is the round 3 text reordered, with the other reply's opening sentence and "for good".

- *Rim chords use the face's grid step* gains: "A plane, cylinder or cone face's boundary does not cross itself in the face. Where a boundary point of such a face stands past one of that face's chords (the triangle of the chord and the point is wound against the face, by the one fold read) with its foot strictly inside the chord, the chord takes a point at that foot, until none does. Such a face unrolls flat, so a point past a chord there is a boundary that crosses itself, and no triangulation of it is wound outward. Every face is read against the same chords and the cuts are applied together, so no order of edges is read."
- *The lattice keeps clear of the boundary* gains: "A point the lane placed that the triangulation joins to a boundary chord it stands past is taken out for good, and the face is triangulated again; no point is added for such a fold. The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's, so a point there is not one of the face's. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."

**3. If the read comes back not folded.** MOVED: strike the surface list. The list is a special case, and that read is the only thing that earns it. Without the half-tube there is no face on which the test is known to say something untrue, and one rule with no list is the better page. The reason sentence then begins "On a face that unrolls flat this is a boundary that crosses itself…". The guard is the same either way: the cuts counted over the suites, zero expected on bodies that mesh today.

## For Ev

**Decision asked.** Approve an addition under each of two `[mesh.sizing]` bullets you approved earlier. Both designers recommend the same answer. `likely`

**The defect.**
- The mesh draws a boundary circle (a *rim*) as straight *chords*. The sliver of the face between a chord and its arc is that chord's *lens*.
- The face's chart counts the lens as inside the face. The mesh's boundary leaves it outside. Nothing in the mesher knows this.
- A point is *past a chord* when the triangle of the chord and the point faces into the surface, by the mesher's one fold test. A point in a lens, joined to its chord, is past it, and `[mesh.winding]` refuses the triangle.
- It shows up when a chord's sag reaches across a face: a small chamfer or step on a turned part, a thin tube, at a coarse δ.

**What to do.**
1. **A point the mesher placed that its triangulation joins to a chord it stands past** (the thin torus) is taken out for good, and the face is triangulated again. No point is added.
2. **A boundary point past a chord of the same face, on a plane, cylinder or cone face** (the shallow frustum): the chord pass, which picks every edge's points before any face is meshed, cuts that chord at the point's azimuth. The point then sits at a chord's end and cannot fold.
3. **A triangle of boundary points alone that still faces inward** refuses at once under its own name, with the chords as the cause and δ as the lever. It is no longer called `FoldedTriangle`. A tube thinner than its rim's sag is the case.
4. **The centre cure stays** only for a fold with no boundary chord (beside a sphere's pole).

**Why these, and not a cure inside a lane.**
- On the frustum the two rims are chorded separately, in 9 and 8 pieces, and they cross. A plane, cylinder or cone unrolls flat without stretching, and a boundary that crosses itself there has no triangulation wound one way. No lane can mesh it.
- On the torus today's cure adds the folded triangle's centre. That centre is in the same lens, nearer the rim, so it cannot succeed at any budget (computed, `sure`).

**What it does to meshes.**
- A face that meshes today with no fold is untouched by item 1 (`sure`, by construction).
- Item 2 changes a rim only where a boundary point is past one of its chords. On the measured frustum at δ 0.0728 the large rim gains points at 135°, 180° and 225°: 9 chords become 12, of 15° to 40°. The small rim keeps 8.
- A point the error correction wanted, taken out under item 1, leaves its face refused as over δ. That refusal exists today and is true.
- PR 8752's clause is unchanged: the walked cylinder's quarter turn still binds.
- The clearance box and its move to 1/2 are untouched. 1/2 would not reach a lens, which is as deep as the rim's sag.
- Both are added sentences and can be reversed.

**Measured.**
- The frustum refuses on the walk. Three of its chords fold, at the three azimuths above.
- A flat shoulder ring between the same radii refuses on the planar lane at the same δ, as `Triangulation`. So the defect is the boundary's, on two lanes.
- It is narrow: 3 δ of 42 on that ring, and only while the large rim has 9 chords or fewer.
- On the thin torus the folds walk onto the rim for 18 and 31 rounds. At N = 5 exactly two nodes stand past a chord.

**Still being measured.**
- The frustum with its large rim split by hand at the three azimuths (expected: meshes, closed).
- The thin-torus cell with its folded nodes left out (expected: meshes).
- One read on a thick torus: a bottom-rim point against a top-rim chord. Both designers computed that it reads "past" at any tube thickness, which is why item 2 lists three surfaces. If it reads otherwise, the list is struck and item 2 covers every face. You need not decide that unless the read surprises.

**Not chosen.**
- Dropping lens points before triangulating. It needs a rule for which chords a point stands beside, which the triangulation answers for free. It would also move meshes that are fine today.
- An even finer count on the rim. Up to 71 chords for a face 0.1% of its radius wide, where a cut adds one to three points.
- One shared count for both rims. It chords a taper's small end as its large one and would change PR 8752's input.
- The chord rule stated on the walk's own triangles. The same boundary fails on the planar lane and would fail on a cone face with a hole.
- Refusal only. True, but an everyday chamfer would still refuse at some δ.
- Loosening the fold test. `[mesh.winding]` promises against exactly this triangle.

**The text.**
- "Rim chords use the face's grid step" (your review, S29) gains: "A plane, cylinder or cone face's boundary does not cross itself in the face. Where a boundary point of such a face stands past one of that face's chords (the triangle of the chord and the point is wound against the face, by the one fold read) with its foot strictly inside the chord, the chord takes a point at that foot, until none does. Such a face unrolls flat, so a point past a chord there is a boundary that crosses itself, and no triangulation of it is wound outward. Every face is read against the same chords and the cuts are applied together, so no order of edges is read."
- "The lattice keeps clear of the boundary" (your PR 6966) gains: "A point the lane placed that the triangulation joins to a boundary chord it stands past is taken out for good, and the face is triangulated again; no point is added for such a fold. The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's, so a point there is not one of the face's. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."

**Confidence.**
- Two causes, two homes: `likely`.
- No lane can mesh the crossing boundary: `sure` on a plane (measured), `likely` on a cone.
- Today's torus cure cannot converge: `sure`.
- Item 1 mends the traced torus faces, N = 5 included: `likely`, being measured.
- The cuts always end: `sure` between two rims of one axis, unproved where two arcs both bow into a face. A budget and item 3's refusal cover that.

## For the orchestrator

**Converged** on every point, including the conditional: if the half-tube read is not folded, both strike the surface list.

**The code's, not the page's.**
- The new variant's name.
- Whether removal rounds share `MAX_FOLD_ROUNDS` or run on the count of placed points.
- Whether the correction tries its other free side once a point is barred.
- How "foot strictly inside" is decided to f64. I would compare the edge's own chord parameters, so that an aligned rim is not cut by a rounding.
- The cut pass's budget.

**Measure before building.**
- The cuts made over the suites: zero expected on bodies that mesh today. This is the guard on the rule's scope either way.
- Rule 1 on the 12 faces that take fold rounds and on the 72-cell pole map.
- Corrections left refused by a barred point.
- The cut pass on a planar face with two arcs bowing into it, and at a tangent corner.
- The N = 5 face with its two nodes left out, before PR 8752 says 5.

**Raised in round 3, still unread.**
- A planar face with a small hole wholly inside an outer chord's lens. The rule as signed cuts for it; what the planar lane answers today is not known.
- The frustum with its small rim chorded finer than its large one.

**One possible extension, not in the signed text.** On a sphere the three corner dots are one number, the triangle's plane against the centre. For a point under a chord's span it changes sign only between the chord and its arc (computed, on the chord's middle meridian only). So the sphere may belong beside the three surfaces. There is no witness body. It is a row, not part of this decision.

**Docs that change with the code.**
- `FoldedTriangle`'s doc and Display text ("a finer δ may clear it" is untrue of the frustum).
- `trimmed.rs`: the census comment, "gets a point inside it", "indices only grow".
- `chords.rs`: "a pure function of…", which now also reads a face's other boundary points.
- `planar.rs`: the comment calling a crossing constraint "corrupt input geometry", which 7a shows a valid body reaches.

**The corner-brick row** stays open; nothing rests on it.
