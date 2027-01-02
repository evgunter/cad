---
id: two-smooth-loft-walls-are-refused-departure-where-the-seam-between-them-is-cut-in-two
kind: issue
title: Two smooth walls of a loft are refused Departure where the seam between them is cut in two
status: closed
opened: 2026-12-24
closed: 2026-12-29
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

## Read 2026-12-26 (nothing run)

Does PR 10151's mend cover this seam? No, by the code
(`crates/topo/src/injective.rs`). With two shared edges and no curved zero,
`graph_pieces` gets its edge only from `seam_of`. That asks both faces for a side
along both edges that has parameters (`lists_both`). Parameters over two edges
come from `seam_params`, which returns `None` unless the two carriers are one
conic (`one_conic`, `ce.conic()?`). A ruling's carrier is a line or a spline, so
there are none, and if both walls are read by sides along the ruling no graph is
offered in any cell that holds both halves of the seam. That is likely the
cause; which zeros the walls present there was not traced.

Next step: a print of both zeros in the cell at the inserted vertex. If both are
`Zero::Side` along the two edges, the unit is `seam_params` for two spans of one
line or one spline carrier, whose parameters need no turns.

## Closed 2026-12-29

The cause read above was right, and the seam's carrier is a spline. Two shared
edges that are two pieces of one stored spline have one graph over both
(`injective::one_spline`, `seam_of`). All 24 bodies are embedded, `f64`, ε 1e-9:
238 splits each untilted, 565 each tilted by 0.3. The row is
`a_pinched_elbow_with_a_seam_in_two_edges_is_embedded`.
