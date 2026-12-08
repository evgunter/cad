## Round 7 answers

**1. The four remaining folds are not the lens of any one chord. Most likely they are the thin tube's fold reached through a side that is not a chord, made reachable by the 12 removals.** I could not pin the mechanism from the numbers given.
- **Computed:** the middle-row nodes stand at ρ = R − r = 0.9, inside every 49.4° rim chord, whose middle is at cos 24.7° = 0.909. So no middle-row node is past a rim chord.
- **Computed:** the box face at x = 0.85 meets the inner half between u = acos(0.85/1) = 31.8° at the rim and acos(0.85/0.9) = 19.2° at the equator. The folded triangles sit in that corner, where a rim chord meets the section curve.
- **Read:** the rim point and the section point share no constraint, so the triangle's side between them is a diagonal across the face's corner, not a boundary chord. The signed rule names no chord there, which is exactly what 7e shows.
- **Likely, not proved:** with the rows at v 135° and 225° gone, each triangle from the rim to the middle row spans a quarter of the tube, where the surface normal turns by 90°. The sag (0.091) nearly equals the tube (0.1), so the strip between a rim chord's line and the equator is 0.009 deep. A small offset in azimuth then tips the dot at a rim corner negative. This is the thin-face cause the rule already addresses, seen through a side that is not a chord. The removals create it, but it is not an artefact: any lane point there joined to those two boundary points folds.

**2. The rule is wider: the lane's point of any folded triangle with two boundary corners. MOVED to variant B.**
- **Why it is true of the mesh, not only of this cell:** in such a triangle two corners are fixed by the chord pass for both faces, so the lane's point is the only corner this lane can change. Adding a centre point there pulls toward the same fixed pair. For a chord, that point is provably still past it (computed); for a pair with no chord, 7e measures the same alternation.
- The chord case is the instance of this rule that I can prove. The wider rule rests on 7e's two cells, so its confidence is likely, not sure.
- **Beside a sphere's pole** the edge-on folds are a boundary chord along a meridian plus a node or the pole vertex (read: the sphere-arm row). The signed text already took those nodes out wherever the fold read calls them past, and B takes out every pole fold with two boundary corners. Today those faces converge under the centre cure in 2 to 12 rounds. Under B they lose the node instead, and either mesh or, if the boundary alone folds, refuse under the new name. A face that meshes today could then refuse.
- That is the one consequence nobody has measured. The 72-cell pole map and the 12 faces that take fold rounds, run under B, are owed before building, and Ev should be told they are.
- If they regress, keep B but leave the centre cure to the pole faces, as a named exception with that measurement as its reason. The sphere arm's own plane, filed as `the-sphere-arm-triangulates-in-one-affine-image-of-its-chart`, removes the exception later.

**3. The text: the second bullet's addition, as I would now sign it.**
"A point the lane placed that a triangle wound against its face joins to two boundary points is taken out for good, and the face is triangulated again; no point is added for such a fold. The two boundary points are fixed by the chords both faces share, so the lane's point is the one corner this lane can change. The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's, so a triangle from the chord to a point there is the plainest such fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."

**4. The chord pass addition and the refusal stand unchanged.**
- 7f confirms the chord pass: the frustum meshes with the three cuts.
- 7d confirms why torus and sphere faces stay off the chord pass's list.
- One knock-on: the centre cure is now offered only to a fold with at most one boundary corner.

## Changed lines in my `## For Ev`

- **Rule 1 becomes:** A point the mesher placed that a folded triangle joins to two boundary points is taken out for good, and the face is triangulated again. No point is added. The two boundary points are fixed for both faces; the mesher's point is the only corner it can change. A point in a chord's lens is the plainest case. On the traced thin torus, taking out only points that stand past a chord left four folds across the face's corner, and the face did not mesh. The wider rule meshes it in two rounds, and the N = 5 face in one (measured).
- **Rule 4 becomes:** the centre cure stays only for a fold with at most one boundary corner.
- **Added under "Measured":**
  - the frustum with its large rim cut at the three points meshes closed at δ 0.0728 and 0.075;
  - the torus read across the tube is a fold at every thickness, as computed, so torus and sphere faces stay off the chord pass's list.
- **Added under "Still to measure, before building":** the wider rule on the 72-cell sphere-pole map and the 12 faces that take fold rounds today. Those pole folds now lose a node instead of taking the centre cure. If any face that meshes today then refuses, the pole keeps the centre cure as a named exception, until the sphere arm's own plane replaces it.
- **Confidence:**
  - Rule 1 as widened: likely (two cells measured).
  - That it costs no pole face: unsure, measurement owed.
