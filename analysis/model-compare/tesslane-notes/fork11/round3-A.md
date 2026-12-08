# Round 3 reply (fork 11: the rim-chord fold)

Nothing run. "Computed" is by hand; "read" is the checkout or the lane's 7a–7c.

**1. The measurements.** MEET; none moves me, and 7a moves the other reply's conditional to a fact.
- **7a** settles that the planar lane has the same defect on the same boundary and names it `Triangulation`, which for a valid ring is untrue. Planar faces are named by the rule under either statement. It also says how narrow the window is: 3 δ of 42, and only at 9 chords or fewer for this width.
- **7b** settles my discrepancy. The window is the trim polygon's extent (50.34°), which I took from the curve (48.2°). The outer nodes are 15.17° off and not past. So at N = 5 rule 1 takes out two nodes (u 180°, rows v 150° and 210°). The middle chords then reach a node 64.8° from their middle, outside the chord's span. It is not past, and its triangle faces outward at all three corners (computed; the least dot is at the node, +0.26 before normalising). "Expected to mesh" stays `likely` until the lane runs it.
- **7c** settles the worked example: three folds, at 135°, 180°, 225°, as both reports have it.

**2. The test's form and the faces it names.** HOLD: the face's own boundary points, on plane, cylinder and cone faces, on any lane. The two statements differ on four kinds of body.
- **A cone face the chart arm takes.** `walkable` refuses a cylinder or cone face with a ring, with a side on no coordinate line (a chamfer cut by a slot's plane off the axis, a hole through it), or with more than two rim runs (read). A cone's triangulation runs in its unrolling, so crossing rims refuse `Triangulation` today (`constrain_boundary`; read, not run). Under "walked faces" that chamfer stays refused, under an untrue name. Under "by surface" its chord is cut and it meshes. A cylinder on the chart arm never reads past (its rims are straight in the unrolling).
- **A chord with two points of the other rim under it.** Take a large-rim chord 40° wide and a small rim chorded every 15° (its other face asked for more). One small point is 5° off the middle and past the chord; the next is 10° off and not past. The walk joins the chord to the later point, so "the walk's triangle on a rim chord" reads no fold there. The fold is in the walk's next triangle, whose base is the small-rim chord and whose third corner is the large chord's end (computed in the plane: the two triangles lie on one side of their shared edge with opposite windings). That corner is outside the small chord's span, so "the chord takes a point at that point's azimuth" names no cut. The boundary-point test reads the first small point past the large chord and cuts there, which is the cure.
- **A planar face whose loops are not coaxial circles.** "The chorded loops do not cross" is an invariant with no cut: it does not say which chord takes a point where. "A boundary point past a chord, foot strictly inside" says both. On a plane a point in a circular arc's lens always has its foot inside the chord (computed), so wherever two chorded loops cross, a point is read.
- **A hole wholly inside an outer chord's lens.** A small hole near a curved outer edge at a coarse δ: every chord point of the hole is outside the outer polygon, and no two chords cross. "Loops do not cross" does not name it. The boundary-point test does.
- **Why this is the one true of the mesh.** A plane, cylinder or cone unrolls flat without stretching. There "past a chord with the foot inside" says the boundary crosses itself in the face, which no triangulation winds outward. That holds whichever lane takes the face and whatever order the walk merges in. The walk-triangle statement is true only of one lane's output and, as worded, misses its own second case above.
- **The torus objection is answered by the surfaces.** The boundary-point test is not asked on a torus or sphere, where a far pair's read is not a crossing.

**3. A point taken out.** HOLD, with a smaller ask: it is not placed again, and the README says so in two words ("for good").
- The two ways are the same only if the correction has no second point to offer. A triangle on a boundary chord has two free sides, and `correction::point` picks one by distance (read). Whether it then tries the other is the code's.
- The rule is that the point is not one of this face's points. Without the words, "taken out, and the face is triangulated again" describes a cycle.
- If the other designer still wants them out, I will sign without them. Nothing Ev decides turns on it.

**4. The read still out.**
- **If it reads folded.** Nothing changes. It is the reason neither of us names torus or sphere faces.
- **If it does not.** My reading of the corner test or of the face's sense is wrong for that pair. I withdraw the half-tube example from what Ev reads. I keep the three surfaces: their reason is the unrolling, not that read. The projected test's agreement on 46 lattice-cornered triangles (trace 6) is measured and stands either way.

**5. The wording I sign.**
- *Rim chords use the face's grid step* gains: "On a plane, cylinder or cone face no boundary point stands past a chord of the same face: the triangle of the chord and the point is not wound against the face, by the one fold read. Such a face unrolls flat, so a point past a chord, its foot strictly inside the chord, is a boundary that crosses itself in its face, and no triangulation of it is wound outward. There the chord takes a point at that foot, until none does. Every face is read against the same chords and the cuts are applied together, so no order of edges is read."
- *The lattice keeps clear of the boundary* gains: "The surface between a boundary chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's. A point the lane placed that the triangulation joins to a chord it stands past is taken out for good, and the face is triangulated again. No point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."
- The second is the other reply's text plus "for good".

## For Ev

**Decision asked.** Two additions to `[mesh.sizing]`, one under each of two bullets you approved, and one choice on the first.

**The defect.** The mesh draws a boundary circle (a *rim*) as straight *chords*. The sliver of the face between a chord and its arc is that chord's *lens*. The face's chart counts the lens as inside the face; the mesh's boundary leaves it outside. A point is *past a chord* when the triangle of the chord and the point faces into the surface, by the mesher's one fold test. A point in a lens, joined to its chord, is past it. It happens when a chord's sag reaches across the face: a small chamfer or step on a turned part, a thin tube, at a coarse δ. Nothing in the mesher represents the lens today.

**Agreed by both designers.** `likely`
1. **The point past the chord is one the mesher placed** (the thin torus). It is taken out and the face triangulated again. No point is added. Today's cure adds the folded triangle's centre, which is in the same lens nearer the rim, so it cannot succeed at any budget (computed, `sure`; measured as 18 and 31 rounds). A face that meshes today is untouched (`sure`).
2. **The point past the chord is another boundary point of the same face** (the shallow frustum). Its rims are chorded separately, in 9 and 8 pieces, and they cross. No lane can mesh that boundary. The chord pass, which picks every edge's points before any face is meshed, cuts the chord at the offending point's azimuth. The point then sits at a chord's end and cannot fold.
3. **A fold of boundary points alone, if one is still met, refuses at once under its own name**: the chords are the cause and δ is the lever. That covers a tube thinner than its rim's sag.
4. The centre cure stays only for folds with no boundary chord (beside a sphere's pole).
5. PR 8752's clause is unchanged; the walked cylinder's quarter turn still binds.

**Measured since the first report.**
- A flat shoulder ring between radii 0.95 and 1 refuses on the planar lane at the same δ, as `Triangulation`. So the defect is not the cone's alone.
- It is narrow: 3 δ of 42 on that ring, and only when the large rim has 9 chords or fewer.
- On the frustum at δ 0.0728 three chords fold. The cut gives the large rim 12 uneven chords (15° to 40°); the small rim keeps 8.

**The one choice: how the chord pass's rule is stated.**
- **On the face's boundary points, for plane, cylinder and cone faces (my lean, `likely`).** Those faces unroll flat, so "a boundary point past a chord" means the boundary crosses itself, whichever lane meshes the face. It covers the frustum, the flat ring, a chamfer with a slot or hole through it (which today would refuse as the ring does), a small rim chorded finer than its large one, and a small hole sitting inside a large edge's lens.
- **On the triangles the walk will write, for walked faces, plus "a planar face's chorded loops do not cross" (the other designer, as of the last round).** It reads exactly what one lane will produce and never cuts where that lane would not fold. It leaves a cone face with a hole refused. As worded it misses the case where the small rim is the finer one (the fold is then in the next triangle over). On a plane it states what must hold without saying where to cut.
- Neither reads torus or sphere faces. There a bottom-rim point reads past a top-rim chord at any tube thickness (computed by both; being measured), which is no crossing.

**Text this changes (yours to approve).**
- Rim chords: "On a plane, cylinder or cone face no boundary point stands past a chord of the same face: the triangle of the chord and the point is not wound against the face, by the one fold read. Such a face unrolls flat, so a point past a chord, its foot strictly inside the chord, is a boundary that crosses itself in its face, and no triangulation of it is wound outward. There the chord takes a point at that foot, until none does. Every face is read against the same chords and the cuts are applied together, so no order of edges is read."
- The lattice keeps clear: "The surface between a boundary chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's. A point the lane placed that the triangulation joins to a chord it stands past is taken out for good, and the face is triangulated again. No point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."
- The clearance box and its move to 1/2 are untouched. 1/2 does not reach a lens, which is as deep as the rim's sag.

**Confidence.**
- Two causes, two homes: `likely`.
- No lane can mesh the frustum's boundary: `sure` for the flat ring (now measured), `likely` on the cone.
- Item 1 mends the traced torus cells and the N = 5 face: `likely`; the lane is running one cell.
- The statement by surface over the statement by lane: `likely`.

## For the orchestrator

**Where the two replies now differ.** One thing: the chord rule's statement (answer 2). On "for good" I hold lightly and will sign without it.

**A body that tells the two statements apart, cheap to run.** The P1 frustum with its small rim split by hand so that it carries points every 15° (`Body::split_edge`), at δ 0.0728. Read where `walk_face` raises: I expect a triangle whose base is a small-rim chord and whose third corner is a large-rim point outside that chord's span. If so, the walk-triangle wording names no cut for it. Not needed before Ev if the other designer accepts the plane computation.

**A hazard I have not read, off the question.** A planar face with a small hole wholly inside an outer chord's lens. Example: a disc of radius 1 with a through-hole of radius 0.01 centred 0.97 from the axis at a chord's middle azimuth, δ 1e9. The outer octagon passes 0.924 from the axis, so the hole's polygon is entirely outside it and no chords cross. What the planar lane's even-odd fill answers there is unread: a refusal, or a mesh with the hole filled. One run decides whether it is a row of its own.

**Assumed, not shown.**
- On a cone, the fold read on (chord, point with foot inside) coincides with crossing in the unrolling. 7c agrees on six points of one body.
- The chart arm refuses a cone face with crossing rims as `Triangulation`. Read from `constrain_boundary`, not run.
- The cut ends on a planar face away from tangent corners. Not proved; a budget and item 3's refusal cover it.

**After 7b.** The N = 5 face loses two nodes under rule 1, not six. The claim on PR 8752 should wait for the lane's run of that face with those two left out, as it does for the N = 8 cell.

**Docs to change with the code** (as the other reply lists): `FoldedTriangle`'s Display text; `trimmed.rs`'s census comment, "gets a point inside it" and "indices only grow"; `chords.rs`'s "a pure function of…"; and `planar.rs`'s comment calling a crossing constraint "corrupt input geometry", which 7a shows a valid body reaches.
