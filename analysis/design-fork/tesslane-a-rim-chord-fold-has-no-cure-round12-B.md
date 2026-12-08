## Round 12 answers

Nothing run. "Read" means the lane's 7i and follow-ups; "computed" means by hand; assumptions are marked. Your reading of the count is right, and I checked it against the tables. The lens test read in space (the lane's T2) is zero on every plane, cylinder and cone face that meshes right, at both 8 and 5 pieces a turn. It is nonzero on every body that refuses or meshes wrong because of a chord. The nearest-point test (T1) fires on right faces: the notched pipe and the dovetails.

**1. The cone band: the reason sentence is false of that face, and it changes. AMEND.**
- **What the count shows.**
  - The frustum at height 0.0231 folds strictly on main (dots −1.73e-4, −1.73e-4, +2.27e-4, read), yet its unrolled chords cross only below 0.0228 (read; computed by the lane).
  - Seen down the axis the boundary "crosses" at every height: the point at 0.95 against a chord at 0.9397 (computed). Yet at 0.0240 nothing folds.
  - So neither the unrolling nor a projection decides the fold. Only the fold read in space does, and the 3-space lens test matches it at all three heights (read).
  - The sentence's claim, that the boundary crosses itself or un-nests and so no triangulation of it is the face's, is proved on a plane. On a cone it is false at h 0.0231, where the unrolled boundary does neither.
- **Where the lens is read: in space, and the README should say so.** The unrolled reading misses a body main refuses (read). Nearest point and face side are then read on the arc in space, as the lane did.
- **The reason for the three surfaces, kept and made true.**
  - On a plane, the crossing argument is exact.
  - On a cylinder or cone, the chords leave the surface. A triangle from such a chord to a point in its lens faces inward even when the unrolled boundary does not cross (measured on the frustum).
  - What decides the list is the count. Read in space, the test fires on every face of those surfaces whose chords make the mesh refuse or come out wrong, and on none that meshes right. On a torus the same read fires 1,369 times at 5 pieces a turn, nearly all on right meshes (read).
  - That is a measured reason, stated as one, in the way the README states `MAX_FOLD_ROUNDS`. The whole text is under 5.

**2. Ties: the words stand, and nothing new is left to the code. STANDS.**
- "Wound against the face, by the one fold read" already counts a tie as folded (read: `validate::folded` folds at or under the bound). So the disc less a tangent rod fires as worded, and main refuses that body today (`UnresolvedWinding`).
- Cutting at those feet puts the hole's points at chord ends, which I expect mends the refusal (assumed, not run).
- Not this fork's: at δ 0.01 the same body meshes non-manifold where four faces meet at the tangent line. Whether that mesh is wrong is the body's question; file it on its own.

**3. Five pieces a turn: neither addition's text moves. STANDS, with one line for Ev.**
- At 5 pieces a turn, the disc whose hole sits at 0.90 comes back filled, where at 8 it meshes right (read). The test fires there (12 firings), so rule 2 covers it (read).
- A smaller N makes the filled hole more frequent. Both `region.rs`'s refusal and rule 2 are owed before PR 8752 moves N to 5. That belongs in For Ev, not in either README text.

**4. The torus control confirms the list and the order of any widening. STANDS, and now measured.**
- The torus was left out on 7d's far-rim tie. It is now measured: the 3-space lens fires on right torus meshes, ties at the tube's top and bottom among them.
- It does not see the thin torus's own fold, which is a lattice node and therefore rule 1's (read).
- A later widening to the torus or the sphere needs a test of its own, shown on a count like this one, not this test carried over.

**5. The first README text, changed, whole.**

"On a plane, cylinder or cone face no boundary point stands in the lens of a chord of the same face, between the chord and its arc, read in space. Where one does (the triangle of the chord and the point is wound against the face, by the one fold read; and the point of the chord's arc nearest it, its foot, is strictly inside the arc, with the point on the face's side of the arc there), the chord takes a point at such a foot, until none stands in a lens. On a plane such a point lies outside what the face's chords bound, though the face holds it: the chorded boundary crosses itself, or its loops no longer nest as the face's do, and no triangulation of that boundary is the face's. On a cylinder or cone the chords leave the surface, and a triangle from such a chord to such a point is wound against the face even where the unrolled boundary does not cross. Read so, the lens holds a point on every face of these three surfaces whose chords make its mesh refuse or come out wrong, and on none that meshes right (counted over the test suites); on a torus it holds points across a tube where nothing is wrong, so the rule names these three. Every face is read against the same chords and the cuts of a round are applied together, so no order of edges is read."

The second README text is unchanged.

## For Ev: changed parts only

**Replaces "Why these", the Rule 2 bullet:**
- **Rule 2:** on a plane, a boundary point in a chord's lens means the chords cross, or a hole lands outside its loop, so no mesh of that boundary is the face. On a cylinder or cone the chords leave the surface, and the same point folds the face even where the unrolled outline does not cross (measured on a frustum). The lens is read in space. Read so, it was counted over the whole `mesh` test set and the added bodies: it finds a point on every plane, cylinder or cone face whose chords make the mesh refuse or come out wrong, and on none that meshes right. On torus faces it finds points on right meshes, which is why the rule names three surfaces.

**Replaces "Evidence", the "Computed, not run" and "Being counted" lines:**
- **Counted** (no cut built), at 8 and at 5 pieces a turn:
  - The test fires on the frustum, the flat ring, the filled hole, a thin D prism its test holds to a refusal, and a disc less a rod tangent inside its rim.
  - It is silent on every other plane, cylinder and cone face, including plain cylinders, plates with holes, a notched pipe and dovetail slots.
- **Measured:** cut by hand where the test fires, the flat ring and the filled hole mesh clean, with the hole present.

**Added under "Not covered":**
- At five pieces a turn, a plate whose hole meshes right at eight comes back with the hole filled (measured). So the check and rule 2 are owed before PR 8752 moves to five.

**Replaces "Confidence", the Rule 2 line:**
- **Rule 2:** likely. Its test is counted over the suites and matches every case; its cut is shown on two bodies cut by hand, not built.

## For the orchestrator

- **The README must say "read in space".** The unrolled reading misses the frustum band at heights 0.0228 to about 0.0234, which main refuses (read). The lane's 3-space reading is the rule.
- **File separately:** the disc less a tangent rod at δ 0.01, meshed non-manifold with four faces at the tangent line. Whether that is wrong is the body's question.
- **Sequencing for PR 8752:** `region.rs`'s refusal and rule 2 land before N moves to 5. At 5 the disc with its hole at 0.90 is filled (read).
- **Before building rule 2:**
  - 7e's two cells under the lattice-node spelling;
  - the slow set and `sweep` under the test;
  - non-conic curved edges, of which the count read only 192 pairs;
  - the cut's round budget and its typed refusal.
- **The code's to decide:** how the arc's nearest point is found (the lane sampled, then refined; an exact foot on a conic is available); and that an end foot never counts as inside. The lane's first pass counted sampled feet a hair inside the span.
- **Docs to change with the code:** as listed in round 11.

