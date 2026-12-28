---
id: a-rod-cut-in-two-by-a-thin-leaned-post-does-not-pass-validation
kind: issue
title: A rod cut in two by a thin leaned post comes back as a body that validation can't decide, where its round twin's passes
status: open
opened: 2026-12-27
priority: P1
cost: M
refs: [an-elliptic-cylinder-face-is-not-read-by-the-embedding-or-clearance]
---

A rod less a post that runs along it, the post's section six times as wide as it is
thick, is two solids, one either side of the post. The cut returns them, its volume
right to the review's quadrature, and `topo::validate_pseudomanifold` refuses the
body: `CensusUndecidable`, "a curved face of one is within reach of the other". The
round twin of each pose passes.

Found by the review of parallel walls (branch `lathe/review-d`,
`review-d/probes/review_d_bodies.rs`, `tools`: `RB_SEED=7`, `RB_KIND=p`, `RB_ONLY` 6
and 29), at ε 1e-6 and 1e-9, 2 of 180 operations.

**What does not decide is not an elliptic face.** In case 6 it is a round wall of
one solid against a flat end of the other. In case 29 the rod is elliptic too, and
it is its wall on one side against its wall and an end on the other.

**A plane parts the two solids, and no face looks that way** (sampled, two million
points of the rod). The post ends inside the rod's length, on caps that lean almost
along it, so each piece is a sliver beside the post's wall at one end and nearly the
whole rod at the other, and the two pass each other like a pair of wedges. In the
plane of the post's thin way and its axis, off the thin way toward the axis:

| case | the direction that parts them best | the gap along it | the caps' normal |
|---|---|---|---|
| 6 | 2.9° | 5.6 mm | 9.6° |
| 29 | 4.1° | 69 mm | 9.6° |

Along the thin way itself the two overlap, by 0.15 m and 0.08 m. The two semi-axes of
the post's section were tried as directions of every face pair of the two solids
(`census::backstop_face_proximity`), and part none of the four pairs.

What would part them is a direction found from the two faces' own supports, and not
taken off a face: from the line between the two anchors, step to the line between the
two hulls' nearest points, a few times over (Gilbert's iteration). It only proposes; the
gap decided along it is the proof, as for every direction in
`crates/topo/src/separating.rs`. The supports there give a height and no point, so the
iteration wants the point as well. It would serve every pair of face kinds, a rod cut by
a leaning slab among them. *Not tried.*

## Done when

Both poses pass `validate_pseudomanifold`, as a row, and a rod cut in two by a
slender leaned post is a body that a second Boolean takes.
