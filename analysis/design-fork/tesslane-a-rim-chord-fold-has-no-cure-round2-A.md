# Round 2 reply (fork 11: the rim-chord fold)

Nothing run. Your list of what is agreed is right as I read it.

**1. What the chord pass's test reads.** MOVED on the test's form, HOLD that it is not every face, and I now name the faces by surface, not by lane.

- **The computation, checked against `validate::folded` as read.** The read is folded when the dot at any read corner does not exceed the normal's rounding bound. On a torus's inner half the outward normal at a top-rim corner is the axis direction. The triangle (top chord, bottom-rim point at azimuth φ from the chord's middle), wound as the face, has axis component −2s·R·(cos φ − cos(w/2)), with s = R·sin(w/2). That is the dot at both chord corners; no tube radius appears. So the point reads past the chord whenever |φ| < w/2. The dot at the bottom-rim corner is positive, which the read does not weigh. This stands.
- **One correction to my round 1.** At a chord's end azimuth the dot is a tie, but the other reply's test asks for the foot inside the chord. If that is strict, aligned rims (`less_box`) are not cut, and the every-face rule ends on a half-tube: its cuts bring unaligned rims into alignment. So "never refines away" was wrong. What stands: it cuts the rims of every inner half-tube whose rims are unaligned, at any thickness, on faces that mesh today, and no triangle of those faces joins the pairs it reads.
- **What I take from the other reply.** The test reads the face's own boundary points: a chord, a boundary point of the same face, the point's foot strictly inside the chord, the one fold read. No triangulation is read. I drop "the walk's own triangle".
- **Why not every face.** On a plane, cylinder or cone the face unrolls flat without stretching. There "past a chord with its foot inside" says the boundary crosses itself in the face, and no triangulation of it winds outward (computed on the frustum; `likely` in general). That is a fact about the mesh whatever lane takes the face. On a torus or sphere the same read on a far pair is not that fact: the half-tube above; and on a sphere, a chord on one parallel and a point on a far one.
- **The invariant.** Every triangle on a boundary chord has a third corner that does not stand past it. Three parts keep it:
  - the chord pass, on plane, cylinder and cone faces, by making the boundary one that does not cross itself in its face;
  - the lane, by taking out its own point;
  - the refusal, for a triangle of boundary points alone.
- **Faces named.** Plane, cylinder and cone faces, on any lane. That includes a cone face on the chart arm, which today would refuse `Triangulation` on the same boundary (read).
- **A chart-arm face whose rims end joined directly after the removals.** On a cone or cylinder it cannot arise: the boundary was already uncrossed. On a torus or sphere it refuses at once under the new name. For a half-tube a cut would not help: the point then sits at a chord's end, where the read is a tie (computed).

**2. A point taken out: offered again?** MOVED to the other reply: never. Without it the correction re-adds its midpoint, and "the rounds are bounded by the points placed" is false; only the correction budget ends the cycle. The README sentence says it in three words (below). Whether the correction then tries its next free side is the code's.

**3. The corner-brick row.** MEET: nothing in the answer rests on it. Leave it open as it is.

**4. One wording.**
- *Rim chords use the face's grid step* gains: "A plane, cylinder or cone face's boundary does not cross itself in the face. Where a boundary point of such a face stands past one of that face's chords, by the one fold read with its foot strictly inside the chord, the chord takes a point at that foot, until none does. Every face is read against the same chords and the cuts are applied together, so no order of edges is read."
- *The lattice keeps clear of the boundary* gains: "A point the lane places stands inside the face its chords bound. Where the triangulation joins such a point to a boundary chord it stands past, the point is taken out, not placed again, and the face is triangulated again. No point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant."
- The first sentence is the other reply's but for the three surfaces. If Ev takes "every face", strike "plane, cylinder or cone" and "such".

**5. Measurements before Ev.** One more, and it is the one that separates the two scopes. The tie read on `less_box` tests aligned points, which the strict test excludes, so it will not decide question 1. Add: `validate::folded` on (a top-rim chord of that inner half, the point of the bottom rim's circle at the chord's middle azimuth), at tube 0.25. It is a point evaluated on the circle; no body changes. Expected: folded. If it reads not folded, my scope argument falls and I take "every face".

## For Ev

**Decision asked.** Two sentences added to `[mesh.sizing]`, one under each of two bullets you approved, and one choice on the first.

**The defect.** The mesh draws a boundary circle (a *rim*) as straight *chords*. A point is *past a chord* when the triangle made of the chord and the point faces into the surface, by the mesher's one fold test. On a flat ring that means the point lies between the chord and its arc. That sliver is inside the face as the face's chart draws it and outside the face as the mesh bounds it, and nothing in the mesher knows it. A triangle folds over a rim's chord from one of two causes.

**Agreed by both designers.** `likely`
1. **The point past the chord is one the mesher placed** (the thin torus). It is taken out, never placed again, and the face is triangulated again. No point is added. Today's cure adds the folded triangle's centre, which is past the same chord and nearer the rim, so it cannot succeed at any budget (computed, `sure`; the traces show 18 and 31 rounds).
2. **The point past the chord is another boundary point of the same face** (the shallow frustum). No lane can mesh that boundary: its rims, chorded separately in 9 and 8 pieces, cross (computed). The chord pass, which picks every edge's points before any face is meshed, cuts the chord at that point's azimuth. The point then sits at a chord's end and cannot fold.
3. **A fold of boundary points alone, if one is still met, refuses at once under its own name**: this face's chords cross at this δ, and δ is the lever. It is no longer called `FoldedTriangle`.
4. The centre cure stays only for a fold with no boundary chord (beside a sphere's pole).
5. PR 8752's question is unchanged. The walked cylinder's quarter turn still binds. Its "5 is expected" waits on item 1 being measured on the N = 5 torus.

**What it does to meshes.**
- A face that meshes today with no fold is untouched by item 1 (`sure`, by construction).
- Item 2 changes a rim only where a boundary point is past one of its chords. On the P1 frustum at δ 0.0728 the large rim gains points at 135°, 180° and 225° (12 uneven chords); the small rim keeps 8.
- A point the error correction wanted, taken out under item 1, leaves its face refused as over δ. That is a true, existing refusal.
- Between two rims of one axis the cuts end in one or two rounds. Where two curved edges meet tangentially they may not; that case gets a budget and item 3's refusal.

**The one choice: which faces the chord pass reads.**
- **Plane, cylinder and cone faces (my lean, `likely`).** These unroll flat, so "a boundary point past a chord" means the boundary crosses itself, and no lane can mesh it. It covers the frustum, a flat shoulder ring and a cone face on any lane. On a torus or sphere a thin face whose rims end joined directly refuses under item 3.
- **Every face (the other designer).** One rule with no list of surfaces, and it reaches thin torus and sphere faces before they refuse. But on a torus's inner half a bottom-rim point reads past a top-rim chord at any tube thickness (computed; being measured). So this cuts the rims of thick tubes that mesh today, where no triangle joins those points.
- If the measurement shows that read is not a fold, I take "every face".

**Text this changes (yours to approve).**
- Rim chords: "A plane, cylinder or cone face's boundary does not cross itself in the face. Where a boundary point of such a face stands past one of that face's chords, by the one fold read with its foot strictly inside the chord, the chord takes a point at that foot, until none does. Every face is read against the same chords and the cuts are applied together, so no order of edges is read."
- The lattice keeps clear: "A point the lane places stands inside the face its chords bound. Where the triangulation joins such a point to a boundary chord it stands past, the point is taken out, not placed again, and the face is triangulated again. No point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant."
- The clearance box and its planned move to 1/2 are untouched. 1/2 does not reach this: the sliver is as deep as the rim's sag.

**Confidence.**
- Two causes, two homes: `likely`.
- The frustum has no outward triangulation: `sure` for a flat ring, `likely` on the cone.
- Item 1 meshes the traced torus bodies: `likely`; one cell is being measured.
- The scope: `likely`, resting on the one read above.

## For the orchestrator

**Moved this round.**
- To the other reply's form of the chord test (boundary points only, foot strictly inside, no triangulation read).
- To "never placed again".
- Off my claim that the every-face rule never ends on a half-tube: with a strict foot it ends, by aligning the rims.

**Held.** The scope, now stated by surface (plane, cylinder, cone) and not by lane. That answers "true of the mesh, not only of a lane". It also widens my round 1 scope: a cone or cylinder face on the chart arm is read too.

**What decides the remaining difference.** The read in answer 5: a top-rim chord and a bottom-rim point at its middle azimuth, tube 0.25. The tie read at aligned points does not decide it.

**Assumed, not shown.**
- On a cone, "past with the foot inside" coincides with the boundary crossing in the unrolling. I computed it on the P1 frustum only; the three-chords measurement is its check.
- "Strictly inside" excludes a foot at a chord's end to f64. A foot within rounding of an end needs a decision the builder states, such as the edge's own chord parameters compared exactly, so that an aligned rim is not cut by a rounding.
- On a planar face with two arcs both bowing into the face, cuts on one arc can put points past the other's chords. I expect it to end away from tangent corners; I did not prove it.

**Docs to change with the code** (agreeing with the other reply): `FoldedTriangle`'s doc and Display text ("a finer δ may clear it" is untrue of the frustum); `trimmed.rs`'s "gets a point inside it" and "indices only grow"; `chords.rs`'s "a pure function of…", which now also reads a face's other boundary points.

**Still open under item 5 of the agreed list.** My column model against trace 6 at N = 5 (14.1° against 25.2°); the lane's window measurement answers it.
