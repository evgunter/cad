## Round 13 answers

Nothing run. "Read" means the lane's reports and the other designer's round 12 reply; "computed" means by hand; assumptions are marked. Your reading of what round 12 agreed is right.

**1. The reason: the geometric one. MOVED.**
- **A count cannot be the reason on the page.** My text says "on every face … and on none (counted over the test suites)". That is a claim about all faces carried by a count that read no slow row, no `sweep` row and 192 non-conic pairs (read). The count is evidence, and it belongs in the PR body and in Ev's evidence list.
- **What the page should state is why the test is right.** The README does carry measured statements (`MAX_FOLD_ROUNDS`, `BOUNDARY_CLEARANCE`), but those are values and their basis. This would be a universal claim.
- **The geometric sentence.**
  - "Past the chord" is exact on a plane, and in the unrolling of a cylinder or cone.
  - "Just inside: any other triangle on that chord would hold the point" is general geometry (computed). A point nearer the chord than any other apex, with its foot strictly inside, lies inside every triangle on that chord whose apex is on the face's side. So the chord's one triangle is the fold.
  - What is shown only on one frustum, to leading order, is that every point the space reading adds beyond the unrolled one is "only just inside". If one were not, the test still decides correctly, because the fold read decides it; only the explanation would be incomplete.
  - So the sentence is likely, and it is the right kind of sentence for the page.

**2. "Read in space" goes inside the parenthesis: "all read in space". MOVED.** It qualifies the test: the fold read, the foot and the side. It is not part of the statement of what must hold.

**3. The surfaces left out: name the torus. AMEND.**
- "A surface that does not unroll, a point far across a right face reads the same" is measured on the torus only.
- The sphere is not shown either way. The other designer computed, on one meridian, that the sphere's read changes sign only between chord and arc, which leans the other way.
- I would write: "On a torus the same read holds a point far across a face that meshes right, and no other surface has been shown, so the rule names these three." It is true now, and it leaves the sphere open, to be shown on its own test.

**4. The first addition I sign, whole.** It is the other designer's text with the one change of answer 3:

"On a plane, cylinder or cone face no boundary point stands in the lens of a chord of the same face, between the chord and its arc. Where one does (the triangle of the chord and the point is wound against the face, by the one fold read; and the point of the chord's arc nearest it, its foot, is strictly inside the arc, with the point on the face's side of the arc there; all read in space), the chord takes a point at such a foot, until none stands in a lens. Such a face unrolls flat, and there the point lies past the chord or only just inside it. Past it, the face's chords no longer bound the face: the chorded boundary crosses itself, or its loops no longer nest as the face's do. Just inside it, the only triangle that chord can take is the fold of the two, since any other would hold the point. Either way no triangulation of that boundary is the face's and wound outward. On a torus the same read holds a point far across a face that meshes right, and no other surface has been shown, so the rule names these three. Every face is read against the same chords and the cuts of a round are applied together, so no order of edges is read."

## For Ev: changed parts only

I take the other designer's round 12 For Ev parts, with these three differences:

**Replaces "Not chosen", the torus line:**
- Rule 2 on a torus or sphere: on torus faces that mesh right, the same test fires 1,369 times (measured). The sphere has not been tried. A rule there would be a different test, and a new question.

**Adds to "Not covered":**
- A torus or sphere face with a boundary point in a chord's lens is not mended. It refuses, or the new check stops it.

**Replaces "Confidence", the line on rule 2's test:**
- Rule 2's test: likely. It fires where it should and nowhere else on everything counted: the `mesh` test set and eight added bodies, at 8 and at 5 pieces a turn. The slow set, the `sweep` tests and non-conic curved edges were not counted.

## For the orchestrator

- **The torus wording:** the "does not unroll" generalisation is measured on the torus only, and the other designer's own sphere computation leans the other way. My text names the torus and leaves the sphere open. That is the one difference from the other designer's text.
- **The PR body, not the README, carries the count:** 7,418 faces, 8 added bodies, both N, and what was not read.
- **Before building:** the slow set and the `sweep` tests under the test (to back "nowhere else"); the non-conic curved edges; the cut's round budget and its typed refusal; finding the foot by its parameter, clamped to the arc; and the D prism ci row, which will change.
- **Filed separately:** the tangent-rod disc at fine δ, which meshes non-manifold where four faces meet.

