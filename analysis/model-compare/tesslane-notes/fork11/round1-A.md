# Round 1 reply (fork 11: the rim-chord fold)

Nothing run. "Computed" is by hand from the trace's figures and `validate::folded`; "read" is the checkout.

**1. What moves me.** MOVED on four points, HOLD on two.
- MOVED: `TessellateError::FoldedTriangle`'s doc does not promise a rebuild (read again, `types.rs`). The promise is in `trimmed.rs`'s census comment and module doc. My first report was wrong there.
- MOVED: the corner-brick row may be this case. Its ring-10 chord sags 0.96 against a tube of 0.5 (computed, agrees with the other report). My "all three corners negative" signature does not exclude it: the frustum's fold is negative at all three too.
- MOVED: I take the name *lens*, and the other report's one-line cause (a chord's sag reaches across the face). The test is said once, beside the fold read.
- MOVED: its note that neither formula is the test, only the fold read on (chord, point).
- HOLD: when the test is asked. "The point's foot inside the chord's span" is not enough (below, computed).
- HOLD: how the chord pass refines. The other report leaves its own "does it end" open, and does not address a thin face whose rims' vertices are misaligned at a coarse δ.

**2. The lane's own point.** HOLD: after a fold. MEET on the test and its name.
- **Why not before.** "In a lens" has to mean "past the chord, in the piece of surface joined to that chord". The fold read with "foot inside the span" does not say the second half. Computed on a torus's inner half: a point of the bottom rim under a top-rim chord reads past it at any tube thickness. The dot at the chord's corner is −2s·R·(cos φ − cos(w/2)), which does not contain the tube radius. At a chord's end azimuth it is zero, a tie, which the read calls a fold. So nodes and rim points across a thick tube read "in a lens".
- **Two chords or none.** Before: a node under two spans is tested against both and dropped if either reads past, which on a tube is the far rim's chord too. A node under no span is never tested, though a chord can still be joined to it. After: neither question arises, because the triangulation names the one chord and the one point.
- **Cost on a face that meshes today.** After: nothing; the rule acts only on a fold (sure, by construction). Before: every node past a chord it is not joined to is dropped. Digests move, and triangles beside the boundary grow, for no promise kept.
- **A correction's midpoint.** After: it is a lane point like any other. If the triangulation joins it to a chord it stands past, it is removed; the triangle is over δ again, and the face ends `CertificateExceeded` on its correction budget. That is true: no point of the face brings that chord's triangle within δ. Before: the correction needs the test at placement and a second choice of point.
- **The join's split point.** Unchanged under either: `join::held` reads each piece and refuses typed, as PR 7485 decided.
- **What would move me.** If lens membership is defined as the joined piece, and over the suites it picks exactly the nodes that fold today, "before" gives the same meshes with no rounds, and I would take it.

**3. The chord pass's rule.** HOLD: a point cut at the offending azimuth. MEET on the invariant, for the faces it can be stated on.
- **Faces read.** Walked faces. There the lane's triangles are known from the chords alone (the walk is a merge by azimuth), so "past" is asked of a triangle that will exist. The planar ring joins them if the measurement shows it refuses. Not every face: by the computation in 2, "either face it bounds" flags every half-tube between two circles, thick or thin, matched or not, and a tie never refines away.
- **Does it end.** Yes. Each cut copies an azimuth already on the face's other rim, and there are finitely many. A walked face has no tangent corner (rims meet rulings square).
- **Order.** None exists: in a round every walked face is read against the same chords and all cuts are applied together.
- **An everyday chamfer.** At nearly every δ both rims take one count and nothing changes. In the narrow window where they take 9 and 8 (the P1 body), the large rim gains points at 135°, 180° and 225°: twelve chords of 15° to 40°. The small rim keeps 8. The cylinder wall above shares the twelve.
- **Against refining by count.** P1 ends evenly at 10 and 8, which is better looking. But a face 0.1% of its radius wide with misaligned rim vertices needs 71 chords at any δ (computed) where a cut adds one to three points.

**4. What is left over.** MEET.
- A triangle of boundary points alone wound against its face: a chart-arm face thin enough that its rims are joined directly, or a walked cylinder piece past a quarter turn. It refuses at once under its own variant, which says the chords are the cause and names δ. The centre cure is not offered.
- A lane point past a chord: removed, never given the centre.
- A fold with no boundary side (beside a pole or apex): `FoldedTriangle`, with the centre cure and `MAX_FOLD_ROUNDS`, until the sphere arm's plane replaces it.
- A join piece that folds: the join's own refusal, as now.

**5. PR 8752's input.** HOLD: no change to the clause. The walked cylinder's quarter turn stands. The frustum states no width (its limit depends on the face, as that PR already says). The N = 5 torus refusal is expected to go, pending the u-window measurement. Only "one count" would remove the quarter turn; I do not hold it.

**6. The wording.**
- *Rim chords use the face's grid step* gains: "A walked face is triangulated from its boundary points alone, so its boundary is one the walk can wind outward. Where the walk's triangle on a rim chord is wound against the face (a point of the other rim stands past that chord), the chord takes a point at that point's azimuth, and every walked face is read again until none is. Each added point is at an azimuth its face already holds, so the pass ends, and a round reads every face against the same chords, so no order is read."
- *The lattice keeps clear of the boundary* gains: "The surface between a boundary chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's. A point the lane placed that the triangulation joins to a chord it stands past is taken out and the face triangulated again; no point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause."

**7. Measurements.**
- Before Ev: the flat ring (it sets the rule's scope and how wide the defect is); the three large chords on P1 (it checks my reading of the fold test); the N = 5 window and column count (it decides whether "unblocks N = 5" may be said). One more, cheap: the traced torus cell (tube 0.1, plane 0.85) with its 12 folded nodes left out by hand. Both reports rest on it meshing.
- Before building only: rule 1 on the 12 fold-round faces and the 72-cell pole map; how many correction points are removed over the suites; the cuts made over the suites (zero expected on bodies that mesh today); the corner-brick body under the lens test.
- Only if the other shapes are chosen: whether count refinement ends near tangent corners; lens nodes dropped from faces that mesh today.

## For Ev

**Decision asked.** Two sentences added to `[mesh.sizing]`, and one choice between designers on each.

**The defect, in one idea.** The mesh draws a boundary circle (a *rim*) as straight *chords*. The sliver of the face between a chord and its arc is the chord's *lens*. The face's chart counts the lens as inside the face; the mesh's boundary puts it outside. A point in a chord's lens, joined to that chord, makes a triangle wound against the face. It happens when a chord's sag reaches across the face: a small chamfer or step, a thin tube, at a coarse δ. Nothing in the mesher represents the lens today. Both designers agree on this.

**What is agreed.**
- **The frustum is not a lane's defect.** Its two rims are chorded separately (9 and 8 chords), and a small-rim point lands in a large-rim chord's lens. That boundary has no outward triangulation by any lane (computed). The chord pass has to change.
- **The torus's cure cannot work.** A lattice node sits in a rim chord's lens. The cure adds the folded triangle's centre, which is in the same lens, nearer the rim (computed; the traces show 18 and 31 rounds). The node has to go, not gain a neighbour.
- **A fold of boundary points alone refuses at once**, under its own name, saying the chords are the cause and δ is the lever.
- **The centre cure stays** only for folds with no boundary chord (beside a sphere's pole).

**Recommendation.** `likely` on both.
1. **The lane's own point: after a fold.** A lane point that the triangulation joins to a chord it stands past is taken out, and the face is triangulated again.
2. **The chord pass: a cut where needed, on walked faces.** (The *walk* meshes a cylinder or cone face between two rims from boundary points only.) Where the walk's triangle on a rim chord would be wound against the face, that chord takes a point at the offending point's azimuth; repeat until none.

**Choice 1: the node is dropped before the first triangulation, or after a fold?**
- *Before* (the other designer): a node is not laid in a lens. One pass and no rebuild, the way the clearance works. It needs a definition of "in a lens" for a node the triangulation has not yet joined to anything. The test proposed, the fold read on (chord, node under the chord's span), reads a point across a thick tube as past the far rim's chord (computed). It also drops nodes from faces that mesh today.
- *After* (mine): the triangulation says which chord and which point. A face that meshes today is untouched. It costs rebuild rounds, at most one per lattice row the lens covers.
- I would take *before* if the lens is defined as the piece of surface joined to its chord and that picks the same nodes as today's folds.

**Choice 2: how the chord pass refines.**
- *A cut* (mine): bounded and certain to end. Chords come out uneven. On the P1 frustum the large rim goes from 9 chords to 12, of 15° to 40°; the small rim keeps 8.
- *A finer count* (the other designer): even chords, 10 and 8 on that body. A very thin face with misaligned rim vertices needs many (71 for a face 0.1% of its radius wide; computed), and whether it always ends is open.
- *One count for both rims of a walked face*: every walked quad is flat and the walk's quarter-turn limit goes, which changes PR 8752's input. A taper's small rim is chorded as its large one.
- The other designer reads every face; I read walked faces, and a flat ring if it is measured to refuse the same way. On a face with a lattice, "a boundary point past a chord" is true of every tube's opposite rims and means nothing there (computed).

**What changes on the page.** "Rim chords use the face's grid step" (your review, S29) and "The lattice keeps clear of the boundary" (your PR 6966) each gain a sentence or two. The clearance box and its move to 1/2 are untouched; 1/2 does not reach a lens, which is as deep as the rim's sag.

**Confidence.** The shared diagnosis: `sure` for the torus cure, `likely` for the frustum. After over before: `likely`. A cut over a count: `unsure`. That either makes N = 5 reachable: `likely`, one measurement outstanding.

## For the orchestrator

**Where the two reports stand.**
- Agreed: the diagnosis, the lens as the missing idea, the test being the fold read and no formula, the refusal at once for a boundary-only fold, and that this is Ev's.
- Crossed: before or after for the lattice, and count refinement over every face or a cut on walked faces.

**The one computation to check.** On a torus's inner half, a bottom-rim point under a top-rim chord reads past it at any tube thickness. I have not run it. If it holds, the other report's rule 1 as worded never ends on a half-tube, and its lattice rule over-drops on a face that wraps past the tube's far side. A lane can confirm it on `join::tests::less_box` at tube 0.25, which meshes today: read `validate::folded` on (top chord, bottom-rim point at the same azimuths). Expected: a tie, read as folded.

**Corrections to my first report.**
- `FoldedTriangle`'s doc: as in answer 1. Its Display text says "a finer δ may clear it", which is not true of the frustum (δ 0.065 and 0.08 both mesh).
- The corner-brick row: open, not "likely not this class".
- "Acts only where the walk refuses today" holds for (a) only if the chord pass tests the walk's own triangles, as answer 3 words it. A set-closure test over "any point under the span" would cut bodies that mesh today.

**Still unresolved.** My column model gives 14.1° where trace 6 reports 25.2° at N = 5; the lane's u-window measurement answers it.

**Not settled by me.**
- Whether removal rounds share `MAX_FOLD_ROUNDS` or run on the node count.
- The new variant's name.
- Whether a removed correction point should be remembered so the correction does not ask for it again. Without that the face spends its correction budget before refusing, which is slow but not wrong.
