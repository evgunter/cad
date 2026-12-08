## For Ev

**Recommendation: one missing idea fixes both lanes. Call it the *lens* of a boundary chord: the thin sliver of a face that lies between the arc and the straight chord the mesh draws in its place.** The face's chart counts that sliver as inside the face, but the mesh's boundary puts it outside. Any mesh point in it, joined to that chord, makes a folded triangle. Nothing in the mesher represents this sliver today. The fix is to say once, beside the fold read, what "past a boundary chord" means, and to apply that test up front in two places:

1. **The chord pass** (an extension of the rim-chord rule): an edge is chorded until no boundary point of either face it bounds lies in the lens of one of its chords. This cures the walk's frustum (`a-shallow-frustum-walks-into-a-fold`).
2. **The lattice** (an extension of "the lattice keeps clear of the boundary"): a node is not laid where it lies in a lens. Nothing is merged or moved, as now. This cures the torus less a box (`a-thin-torus-less-a-box-folds-past-its-rim-chord`).

The walk is unchanged. The fold cure stays for the folds it can cure (beside a sphere's pole). A fold over a boundary chord refuses at once rather than spending 32 rounds, because no number of rounds cures it (premise 2). Confidence in the recommendation: **likely**.

**Premise check: the question as asked would get a patch.**
- **The frustum is not a defect of the walk, and the chart arm would refuse it too.** Computed for the traced body (rims 0.95 and 1, the large rim in 9 chords of 40°, the small rim in 8 of 45°). Seen down the axis, the small rim's corner at 225° (radius 0.95) pokes past the large rim's chord, which passes 0.943 from the axis there. Around a point in that overlap, the boundary alone has a winding of −1. So every triangulation of those boundary points, with or without added points on the face, holds a triangle wound backwards in that view. The cone is a near-flat graph with a slope of about 11°. A triangle through three of its points tilts no more than that, so a triangle wound backwards in that view is folded. I computed that; the tilt bound is a standard property I assume, not prove. No walk order and no other lane can mesh this boundary outward. The rims' chord counts are what is wrong for this face.
- **The torus cure cannot converge, by construction.** Computed: when a triangle has one side on a chord and its third corner past it, its centroid is also past the chord, a third as deep and nearer the rim. So each round's point folds again, one step closer to the rim. That is exactly what the trace measured (points within 1e-8 of the rim).
- **The two refusals are one case: a rim chord's sag reaches across most of the face.** Computed from the traced numbers:
  - The frustum's 40° chord sags 0.060, which is more than the 0.05 gap between its rims.
  - The torus at N = 8 (tube 0.1, box at x ≥ 0.85): the 49.4° chord sags 0.091, against a tube of 0.1.
  - The torus at N = 5 (tube 0.25): the 80° chord sags 0.234, against a tube of 0.25.
  - At N = 8 with a tube of 0.25 the sag is at most 0.094, and that body meshes.
- **Neither existing rule reads the sag.** The rim-chord rule limits how far a chord runs along the edge, one lattice step on each chart axis. It says nothing about how deep the chord cuts into the face. The clearance keeps nodes a box of their own step away from the chart's side, and in the chart a rim is a straight line. On the thin torus the lens is about 0.9 rad deep in the tube angle, roughly one whole lattice step. So even the planned half-step clearance would not keep nodes out of it (computed).

**Worked example (computed).** The frustum at δ 0.0728 with the large rim in 10 chords of 36° instead of 9: a chord now sags 0.049, under the 0.05 gap. The worst small-rim corner (225°, 9° from the chord's middle) sits at 0.938, inside the chord's 0.951. Every triangle the walk writes then faces outward. The large rim is shared with the outer cylinder wall, and that wall gets the same ten chords.

**What this makes true, and what it costs.**
- No vertex of a face's mesh lies past a chord of that face's own boundary. So the walk's refusal over a rim becomes a backstop that should never fire. On a walked cylinder the only remaining way to fold is a piece wider than a quarter turn, which N ≥ 5 already excludes.
- Meshes change only where a point actually sits in a lens. In practice that means faces thinner than about one chord sag: small chamfers and steps on turned parts, thin tubes, torus fillets, all at a coarse δ. Those faces get finer rims, which is the coarsest chording that keeps `[mesh.winding]`. A fillet ring of width 0.1 on radius 1 needs about 7 chords (computed).
- An edge's chords now depend on the other edges of its two faces. The chord pass becomes a refinement repeated until nothing changes: it only ever refines, it does not depend on order, and the mesh stays a function of (body, δ).
- **Unsure:** whether that repetition always ends. Where two edges of one face meet tangentially (a corner of zero angle), the gap shrinks along with the chords. It then needs a budget and a typed refusal that names the cause. This should be measured before building.
- **Unsure:** whether a point the lane adds later (a correction's side midpoint) can land in a lens. If it can, the lane must place it by the same test or refuse typed. Measure first.
- It is reversible: both are additions to existing clauses.
- It should unblock PR 8752's N = 5 (likely). The N = 5 torus refusal is this case, and the walk's case is cured at every N.

**Other answers I weighed and rejected:**
- **Make the walk pick third corners off the chord's middle, or send shallow frustums to the chart arm.** Neither can work on the traced body (premise 1).
- **Chord every rim so that its lens is below the clearance band, everywhere.** This needs no new test, but the lens passes 1/16 of a step once δ/r is above about 0.03. That would densify ordinary rims at ordinary δ, against "as coarse as possible".
- **Refuse typed, naming δ as the lever.** The reason would be true, but it refuses valid bodies the viewer asks for at a coarse δ, and finer chords mesh them.
- **Narrow `[mesh.winding]` for faces thinner than a sag.** That breaks a promise you ratified per triangle.
- **Runner-up: the same test, applied after the fact.** A fold over a chord splits that chord, and both faces are meshed again. It covers points placed later too, at the cost of a retry loop across faces. It ends in the same meshes with worse structure. I lean to deciding before the first attempt, which matches how the clearance was ratified.

**Ratified text this changes (yours to approve):**
- `[mesh.sizing]` "Rim chords use the face's grid step" (your review, S29): it gains the lens clause.
- "The lattice keeps clear of the boundary" (your PR 6966): it gains the lens beside the clearance box. The box and its planned move to 1/2 are untouched, because they serve a different purpose (no triangle of zero area).
- The `FoldedTriangle` doc and the trimmed lane's fold comment are re-worded so that they no longer offer the cure as the remedy for a fold over a chord.

## For the orchestrator

**Read or computed vs. assumed:**
- Read: the brief; `designer.md`; the README; the three rows; the four neighbouring rows; `walkable`, `walk_face`, `attempt`, `inside_point`, `mid_cure`, the constants, `Rows::walk`, the `chords.rs` header, `AnalyticRow::folded`; fork-log row 269 (the clearance, ratified on PR 6966; Ev made the value temporary with 1/2 as where it ends).
- Computed by hand, nothing run: the frustum's winding −1 and its 10-chord check; the sag-against-width numbers; the centroid argument; the lens depth in the tube angle on the thin torus (≈0.91 rad against a capped step of ≈0.88 rad).
- Assumed: a plane through three points of a convex graph tilts no more than the graph does; that the lane's fold read agrees with "seen down the axis" on the near-flat frustum; that the torus less a box (box at 0.85) has a lens-free triangulation once lens nodes are dropped. For that last one I argued that a third corner near a chord's end never folds; I did not check it on the traced cell.
- Not checked: whether the box-section boundary points of the torus bodies sit in a rim chord's lens. If they do, rule 1 applies there too. Also not checked: which [ev] PR ratified the S29 rim-chord text; I saw only the commit title "[ev] S29 … (Ev's review)".

**Errors in the brief:**
- "Neither lane gets past it" frames the frustum as a lane defect. It is the boundary (premise 1). It also follows that "whether the chart arm would mesh the frustum" is answered in the negative for the traced body, by computation.
- `TessellateError::FoldedTriangle`'s doc (`types.rs`) does not promise a rebuild. It describes only a lattice point past a chord and says the census refuses. The promise is in `trimmed.rs`'s winding-census comment and module doc ("takes the fold apart"). Both texts are incomplete: neither covers boundary points past a chord.
- The test ρ·cos φ > R·cos(w/2) is a reading seen down the axis. It holds near a rim whose normal is axial. On a steep cone the development's test r₁/r₂ > cos(w·sin α/2) differs from it: the two agree on the traced cone (0.940 vs 0.942), but on a cylinder the axial reading would say "fold" where nothing folds. So the shared test must be the fold read itself, applied to (chord, point) with the point's foot inside the chord's span, not either formula.

**Measurements owed before building:**
1. The frustum's 40-point δ sweep and the split-edge witness under rule 1.
2. The 17-plane torus sweep and N = 5 under rules 1 and 2.
3. How many correction points land in a lens over the suites.
4. Whether the chord fixpoint ends near tangent (zero-angle) corners.
5. The mesh diff at default δ, expected near zero.

**Neighbouring rows:**
- `a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta` is likely this case. At δ 3 the angular cap binds on ring 10, a chord sags about 0.96, and the tube is 0.5 (computed). Its meshing at δ 1, where the sag is about as deep, points again to where the lattice lands. Check it with the lens test before closing.
- The sphere-pole fold and the join-split folds are not this case: neither has a chord-and-corner shape. The bored ball's N = 4 join fold is on the inner equator, not on a rim chord.
- `chords.rs`'s module doc ("a pure function of … each adjacent face's lattice …") must be widened when rule 1 lands.

