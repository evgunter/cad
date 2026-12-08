## Round 3 answers

**1. The measurements: they settle three things, and 7a confirms the move I make in answer 2. MEET.**
- **7a (the flat ring):** a flat ring with the frustum's radii refuses `Triangulation` on the planar lane, on the same crossing boundary (a 9-gon and an 8-gon; three 8-gon points outside the 9-gon). It also shows the defect only appears when a rim of radius 1 takes 9 chords or fewer. So the chord rule cannot be about the walk: the same boundary fails on a second lane, in a second way. The planar ring belongs in its scope.
- **7b (the N = 5 torus):** the outer nodes stand 15.17° off their chords' middles and are not past them (0.756 < 0.766). Only the middle node at 180° is past. Rule 1 takes out one node per rim row there; trace 6's 6/6 agreement stands. This settles the earlier column discrepancy.
- **7c (the P1 frustum):** three folds, at 135°, 180° and 225°, and none at 90°, 270° or 315°. The worked example's three cuts are confirmed, and on the cone the fold read matches the unrolled picture.

**2. The test's form and the faces it names: MOVED, to the boundary-points test on plane, cylinder and cone faces, on any lane.** I sign it as one rule.
- **Where it differs from my walk-triangle test:**
  - **A cone or cylinder face the chart arm takes.** The walk takes only a face with no ring whose loop is two rims and two rulings. A cut by a box, or a boss making a ring, sends the face to the chart arm (read: `walkable`). On a crossing boundary the chart arm refuses `Triangulation` today (the other reply read it in `constrain_boundary`; consistent with 7a). My test never looked at those faces. The surface test cures them.
  - **A planar face whose loops are not two circles on one axis**, such as a slot or a cut circle near an arc. The walk test does not exist there. The surface test reads it as it reads any plane face.
  - **A chord with two points of the other rim under it.** The walk joins the chord to one of them, but the boundary still crosses at the other. My test needs another round to find it; the surface test cuts at both in one round. The final chords are the same (likely).
  - **Elsewhere:** the same chords on walked frusta and rings (7c).
- **Why it is the true one.** A plane, cylinder or cone unrolls flat without stretching. There, "a boundary point stands past a chord, its foot strictly inside it" means the mesh's boundary crosses itself in the face. That is a fact about the mesh, whatever lane meshes it. On a torus or sphere the same read on a far pair is not that fact: the half-tube. Those faces are covered by rule 1 and by the named refusal.
- **Completeness on a plane (likely):** two chorded arcs cross only if a vertex of one stands past a chord of the other. I did not prove it for arcs that both bow into the face. The other reply flags whether the cuts end there; I agree it is unproved.

**3. A point taken out is not placed again, and the README says so: MEET, by moving.**
- The other reply is right that without it, "the rounds are bounded by the points placed" is false: a correction re-adds its midpoint, and only the correction budget ends the cycle.
- My own For Ev stated that bound, so the three words belong on the page. Whether the correction then tries another side is the code's.

**4. The read still out: nothing in my answer changes if it reads folded. HOLD.**
- **If folded (expected):** the surface scope stands as written.
- **If not folded:** the reason to exclude the torus and the sphere goes. One rule with no list of surfaces would then be defensible and simpler. I would take "every face" too, striking "plane, cylinder or cone" and "such", as the other reply offers. Rule 1, the refusal and the wording of the second bullet change in neither case.

**5. The wording I sign (final unless 4 surprises). MEET; it is the other reply's text.**
- *Rim chords use the face's grid step* gains: "A plane, cylinder or cone face's boundary does not cross itself in the face. Where a boundary point of such a face stands past one of that face's chords, by the one fold read with its foot strictly inside the chord, the chord takes a point at that foot, until none does. Every face is read against the same chords, and the cuts are applied together, so no order of edges is read."
- *The lattice keeps clear of the boundary* gains: "A point the lane places stands inside the face its chords bound. Where the triangulation joins such a point to a boundary chord it stands past, the point is taken out, not placed again, and the face is triangulated again. No point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant."

## For Ev

**Decision asked.** Approve one sentence or two under each of two `[mesh.sizing]` bullets you approved earlier. Both designers recommend the same answer. Confidence: likely.

**The defect.**
- The mesh draws a boundary circle (a *rim*) as straight *chords*.
- A point is *past a chord* when the triangle made of the chord and the point faces into the surface, by the mesher's one fold test. On a flat ring that means the point lies between the chord and its arc.
- That sliver is inside the face as the chart draws it and outside the face as the mesh bounds it, and nothing in the mesher knows it.
- It shows up when a chord's sag reaches across most of a face: a small chamfer or step on a turned part, or a thin tube, at a coarse δ.

**What to do.**
1. **A point the mesher placed that stands past a chord** (the thin torus) is taken out, not placed again, and the face is triangulated again. No point is added for such a fold.
   - Today's cure adds the folded triangle's centre. That centre is past the same chord and nearer the rim, so it cannot succeed at any budget (computed, sure; the traces show 18 and 31 rounds).
   - A face that meshes today with no fold is untouched (sure).
2. **A boundary point that stands past a chord of the same face, on a plane, cylinder or cone face:** the chord pass cuts that chord at the point's azimuth before any face is meshed.
   - These surfaces unroll flat. There, such a point means the face's boundary crosses itself, and no lane can mesh it.
   - It was measured on two lanes: the frustum refuses on the walk, and a flat ring with the same radii refuses on the planar lane.
   - Example: on the measured frustum at δ 0.0728 the large rim gains points at 135°, 180° and 225° (9 chords become 12, uneven), and the small rim keeps its 8.
   - Rims change only where a point is past a chord.
3. **A triangle of boundary points alone that still faces inward** (for example a tube thinner than its rim's sag) refuses at once under its own name: the chords are the cause, and δ is the lever. It is no longer called `FoldedTriangle`.
4. **The centre cure stays only for folds with no boundary chord** (beside a sphere's pole).

**What else it means.**
- PR 8752's question is unchanged: the walked cylinder's quarter turn still binds.
- The N = 5 torus refusal is expected to go. At N = 5 only one node per rim row stands past its chord (measured), and rule 1 takes it out.
- The clearance box and its planned move to 1/2 are untouched; 1/2 would not reach the sliver.
- Both changes are added sentences, so they are reversible.

**Not chosen:**
- Dropping such points before triangulating. The only workable test also flags points across a thick tube, and it would move meshes that are fine today.
- One shared chord count for both rims. It densifies small ends and would change PR 8752.
- Even finer counts. Up to 71 chords where a cut adds one to three points.
- The chord rule on every surface. On a torus a far rim's point reads "past" at any tube thickness (computed; one measurement pending). If that read surprises, the rule simply drops its surface list.

**The text.**
- "Rim chords use the face's grid step" (your review, S29) gains: "A plane, cylinder or cone face's boundary does not cross itself in the face. Where a boundary point of such a face stands past one of that face's chords, by the one fold read with its foot strictly inside the chord, the chord takes a point at that foot, until none does. Every face is read against the same chords, and the cuts are applied together, so no order of edges is read."
- "The lattice keeps clear of the boundary" (your PR 6966) gains: "A point the lane places stands inside the face its chords bound. Where the triangulation joins such a point to a boundary chord it stands past, the point is taken out, not placed again, and the face is triangulated again. No point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant."

## For the orchestrator

- **Converged.** I moved to the other reply's chord test (boundary points, foot strictly inside, plane, cylinder and cone, any lane) and to "not placed again" in the README. The wording is the other reply's, signed as is.
- **The one conditional:** the read in question 4. If it reads not folded, both of us take "every face" by striking the surface list. Nothing else moves.
- **Still running and expected to agree:** the frustum split by hand at 135°, 180° and 225° (expected: meshes, closed); the thin-torus cell with its folded nodes left out.
- **Assumed, not proved:**
  - On a plane, two chorded arcs cross only if a vertex stands past a chord.
  - The cuts end where both arcs bow into the face.
  - A foot within rounding of a chord's end needs an exact decision the builder states, for instance comparing the edge's chord parameters, so that an aligned rim is not cut by a rounding.
- **Docs to change with the code:**
  - `FoldedTriangle`'s doc and Display text ("a finer δ may clear it": untrue of the frustum).
  - `trimmed.rs`: "gets a point inside it" and "indices only grow".
  - `chords.rs`: "a pure function of …", which now also reads a face's other boundary points.
- **Settled by neither designer (code matters):** the new variant's name; whether removal rounds share `MAX_FOLD_ROUNDS`.
- **The corner-brick row stays open;** nothing rests on it.

