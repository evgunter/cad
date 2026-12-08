# Round 12 reply (fork 11: the rim-chord fold)

Nothing run. "Read" is the lane's three reports or the checkout; "computed" is by hand; "assumed" is marked. Your reading of the reports matches mine on all three points.

**1. The cone band: the reason sentence is not true of that face. AMEND.**

- **What is false.** At height 0.0231 the unrolled chords neither cross nor un-nest (read: the lane's computation; mine in round 11). The sentence says they do.
- **What is true there** (computed, on this face). The chord from 160° to 200° must take one triangle. Its apex is the small-rim point at 180°, which gives the fold main refuses, or any other boundary point, and every such triangle holds the 180° point inside it, because that point sits a hair inside the chord in the unrolling. So no triangulation of that boundary is wound outward, though the outline is sound.
- **Why "a hair".** The fold read in space and the crossing in the unrolling agree to leading order in the chord's angle and differ only beyond it (computed). Measured on one frustum, the band is 0.0228 to 0.0234. Likely, not shown: that it is as thin on every cone.
- **Where the lens is read: in space, and the README should say so.**
  - The fold read is in space; it is what `[mesh.winding]` holds a mesh to.
  - Read in the unrolling, the rule misses a face main refuses with a strict fold (read).
  - The count validates the space reading and no other.
- **The three surfaces survive, and the reason is stronger.** On a face that unrolls, a lens point read in space is at its chord in the unrolling too. On a torus the same reading fires on a point far across a right face (read: 1,369 times). The sentence now says both.
- The amended text is under answer 5.

**2. Ties: the words stand. STANDS.**
- "By the one fold read" already means a tie is a fold. A second meaning of "wound against" for this rule alone would be worse than a tie firing.
- The tie firing is right. On the disc less the tangent rod the hole's points lie on the outer chords' lines, and main refuses `UnresolvedWinding` there (read). One cut at the foot puts them strictly inside.
- A tie cannot fire on a right face by the count: zero on every right plane, cylinder and cone face, at both counts (read). The tie on a cylinder's own rim is stopped by the foot being the arc's end.
- **Left to the code: how the foot is found.** The lane's first pass sampled it, landed a hair inside the span, and counted ends as inside (read). The foot should be found by its parameter and clamped to the arc, so that an end is an end exactly. Any tolerance it needs goes in the eps inventory, which the hook's own literals tripped.

**3. Five pieces a turn: neither addition moves. STANDS.**
- The test at 5 fires on the same single ci row as at 8, and on no right face (read).
- What changes is how often rule 2 is needed. The lens is two and a half times deeper at 5 (computed: 0.191 of the radius against 0.076), so a hole at 0.90 is now inside it and meshes wrong (read).
- That bears on PR 8752's order, not on this text: five pieces a turn should not land ahead of the `region.rs` refusal.

**4. The torus control: nothing changes; it confirms the list. STANDS.**
- It replaces my one-triangle evidence (7d) with a count.
- **A later widening is not a longer list.** This test cannot be carried to a torus. A rule there would have to read the lens on the surface, in the chart, which is a different test and a new question.
- The thin torus's fold is a lattice node, so rule 1 owns it, as measured earlier.
- A torus or sphere face with a boundary point in a chord's lens is therefore not cured. It refuses, or the `region.rs` check stops it. I add that under "Not covered".

**5. The README texts.** The lattice bullet's addition is unchanged. The rim chords bullet's addition, whole:

"On a plane, cylinder or cone face no boundary point stands in the lens of a chord of the same face, between the chord and its arc. Where one does (the triangle of the chord and the point is wound against the face, by the one fold read; and the point of the chord's arc nearest it, its foot, is strictly inside the arc, with the point on the face's side of the arc there; all read in space), the chord takes a point at such a foot, until none stands in a lens. Such a face unrolls flat, and there the point lies past the chord or only just inside it. Past it, the face's chords no longer bound the face: the chorded boundary crosses itself, or its loops no longer nest as the face's do. Just inside it, the only triangle that chord can take is the fold of the two, since any other would hold the point. Either way no triangulation of that boundary is the face's and wound outward. On a surface that does not unroll, a point far across a right face reads the same, so the rule names these three. Every face is read against the same chords and the cuts of a round are applied together, so no order of edges is read."

## For Ev (changed parts only)

**Replaces "Why these", the rule 2 bullet:**
- **Rule 2:** these surfaces unroll flat. There a boundary point in a lens stands past its chord or only just inside it. Past it, the chords cross, or a hole lands on the wrong side of another loop. Just inside it, the only triangle the chord can take is a fold (measured on a frustum 0.0231 high, which refuses today). Either way no mesh of that boundary is right.

**Replaces "Evidence", from "Computed, not run" to the end:**
- **Measured:** rule 2's test fires on no plane, cylinder or cone face that meshes right today: the `mesh` ci set (7,418 faces) and eight added bodies, at 8 and at 5 pieces a turn.
- **Measured:** it fires on every body there that refuses or meshes wrong by a chord: the frustum, the flat ring, the filled hole, a thin D-shaped prism, and a disc less a rod tangent inside its rim.
- **Measured:** the frustum, the flat ring and the filled hole all mesh clean with their chords cut by hand where rule 2 says, the hole present.
- **Measured:** "past the chord" without the lens fires on right faces, a dovetail slot and a notched pipe among them.
- **Measured:** at five pieces a turn a hole 0.90 from the axis is filled where at eight it is right. Rule 2 is needed more often there.
- **Not built:** rule 2's cut itself. Not run: the slow set and a release build.

**Replaces "Not chosen", the torus line:**
- Rule 2 on a torus or sphere: the same test fires 1,369 times on torus faces that mesh right (measured). A rule there would be a different test, and a new question.

**Adds to "Not covered":**
- A torus or sphere face with a boundary point in a chord's lens is not mended. It refuses.

**Replaces "Confidence":**
- Rule 1: `sure` it mends the measured faces and costs nothing measured.
- Rule 2's test: `sure` on everything read; it fires where it should and nowhere else.
- Rule 2's cut: `likely`; three bodies are cut by hand and it is not built.
- "Only just inside" in rule 2's reason: `likely`; computed to leading order, measured on one frustum.

## For the orchestrator

- **A ci row will change when rule 2 lands.** `split_rulings::a_thin_d_prism_split_on_every_line_edge_refuses_as_its_split_caps_do` holds the D prism to a refusal, and it is the one ci body the test fires on. Whoever builds the cut should expect it and say what the body does afterwards.
- **One cut was enough on the filled hole** (read: both outer circles split at 22.5° only, and the test then reads zero). That supports leaving the number of cuts to the code.
- **Unmeasured:** curved edges that are not conics (192 pairs in ci, none firing), the slow set, and torus faces at 8 pieces.
- **The tangent-rod disc at fine δ** returns `Ok` with a mesh `check_mesh` reads as `NonManifoldEdge` (read). The body has an edge four faces meet, so it may not be a defect, and it is not this fork's. It wants its own look.
- **My round 11 assumption is confirmed:** the frustum's folds are a large chord with a small-rim point (read, the firing pairs).
- **Still not shown:** that the cut's rounds end. The builder owes a budget and a typed refusal.
