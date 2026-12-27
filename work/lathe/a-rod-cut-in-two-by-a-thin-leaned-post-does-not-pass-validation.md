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
it is its wall on one side against its wall and an end on the other. The two solids
lie either side of the post, so the thin way across its section should part them (read
off the vertices' places, and not computed for the curved faces between them). No
reading of the pair proposes that direction: the face pair's own axes and planes are
not the post's, and the post's wall is on other faces of the two solids.

Where to look: the directions that `crates/topo/src/separating.rs` and
`census::faces_parted` try for two solids. The two semi-axes of an elliptic wall
of either solid would add the one that is wanted here.

## Done when

Both poses pass `validate_pseudomanifold`, as a row, and a rod cut in two by a
slender leaned post is a body that a second Boolean takes.
