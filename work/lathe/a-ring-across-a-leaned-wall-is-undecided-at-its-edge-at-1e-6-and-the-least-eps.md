---
id: a-ring-across-a-leaned-wall-is-undecided-at-its-edge-at-1e-6-and-the-least-eps
kind: issue
title: A ring across a leaned wall is undecided at its edge at 1e-6 and the least ε, since PR 10976 landed it
status: open
opened: 2026-12-30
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
