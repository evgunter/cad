---
id: a-ring-across-a-leaned-wall-is-undecided-at-its-edge-at-1e-6-and-the-least-eps
kind: issue
title: A ring across a leaned wall is undecided at its edge at 1e-6 and the least ε, since PR 10976 landed it
status: closed
opened: 2026-12-30
closed: 2027-01-02
priority: P2
cost: M
---


`crates/sweep/tests/a_ball_and_a_ring_cross_a_leaned_post.rs`,
`a_ring_combines_with_a_leaned_post` and `a_ring_combines_with_a_leaned_bore`,
are red at 1e-6 and at the least ε from **LATHE PR 10976** (merge
`97ff94cf10c`), which added them. The 12-29 nightly (main `ea04d42367`) reads:

```
1e-6:  a ring in the post, the union: whether an edge leaves a curved face steeply enough against its bend to read which side it goes is undecided: enclosure [6.366006189808923e-6, inf] cannot be classified against the ambiguity band (1e-6, 9.999999999999999e-6)
least: a ring in the post, the union: at an edge of the second operand against a curved face of the other, whether an arc crosses a cylinder wall, grazes it or misses it is undecided: margin 9.551815627081875e-12 lies inside the ambiguity band (1.37e-12, 1.37e-11)
```

The bore reads the same, with margin 9.57e-12 at the least ε. Both fail the same
way at that merge and on main `6355d31ecc2` (2026-12-29), in a release build.
At 1e-9 both pass.

GREEN (lane C, round 16) pinned both at 1e-6 and the least ε on those words.

## Done when

The ring unites with the leaned post and bore at every row, or the row says
why a margin of about 7 ε is undecided there, and the pins come off.

## Closed

Both rows build at every ε, on their closed volumes, and the pins are out. The pose
is near nothing. Two questions were read badly, one at each ε.

**At the least ε, a cut edge ends on the wall.** The edge is the rim of the ring from
its seam to where it meets the wall. `curve_face::conic_elliptic::clear` asked the
middles of the span's pieces alone, which close on that end by halves, and it stopped
after 40 halvings, where the last piece was still some ε long. So the last middle's
distance, 9.55e-12, was reported as the edge's own. The span's ends are asked now, and
the halvings go to a double's mantissa.

**At 1e-6, a bisector stands near the wall.** The bound is no edge: it is the
direction that splits the ring's face at a crossing, which goes straight up there,
0.0054 rad off the wall. Its side is charged for how far the wall could bend back to
it, and the charge took the wall's bend square across the rulings. The direction goes
0.38 rad off the rulings, along which the wall bends a seventh as much. A wall's charge
along a ray is levered by that angle now, on a round wall as on an elliptic one
(`ChargeLever::along`, `crates/topo/src/bound_side.rs`).

What stays: a bisector stands where the face's corner puts it, and one that comes
nearer the wall is still undecided at a coarse ε, though nothing of the solids is near.
That is `a-tools-side-nearly-in-the-wall-refuses-where-its-face-crosses-it`, whose cure,
another direction to split at, would do for this one too.
