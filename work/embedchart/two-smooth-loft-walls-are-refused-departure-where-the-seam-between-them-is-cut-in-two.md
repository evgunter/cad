---
id: two-smooth-loft-walls-are-refused-departure-where-the-seam-between-them-is-cut-in-two
kind: issue
title: Two smooth walls of a loft are refused Departure where the seam between them is cut in two
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## Finding

A circle elbow (`sweep`'s `a_pinched_elbow_is_embedded_however_its_rims_are_cut`,
turned `0.1` about an axis `300 ε` past its rim) has four walls, joined
smoothly along four seams. Whole, it is embedded. With any one of the seams
cut in two at 0.4, 0.5 or 0.7 of its length, the body passes tier 3 and the
embedding question refuses it: `Uncertified { arm: Departure }`, naming the
two walls beside that seam. Untilted and tilted by `0.3` alike, all 24
bodies, after 715 to 1,334 splits (`f64`, ε 1e-9, main at `416f49cff6` with
PR 10333 merged onto it). They read the same with PR 10333's rule switched
off, so it is not that rule's.

Not traced. The shape is
`two-faces-of-one-torus-across-a-seam-of-two-shared-edges-are-offered-no-graph`'s,
which PR 10151 mends where the seam is a circle on a torus: two faces tangent
along a seam that is two shared edges at a vertex. Here the seam is a ruling
of two fitted walls, and the vertex is one nothing else meets.

No door is known to leave such a body: the vertex was put there by hand.
