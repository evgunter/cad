---
id: an-axis-planar-pick-reads-its-parameter-off-by-more-than-the-row-allows
kind: issue
title: An axis-planar pick reads its parameter 2.5e-6 off the reach, where the interior-hit row allows 1e-6, since PR 7928
status: open
opened: 2026-12-28
priority: P2
cost: E
---


`editor-core` `resolve::pick::tests::a_flat_triangles_interior_hits_are_accepted`
(`crates/editor-core/src/resolve/pick.rs`) is a counterexample search on a
random seed. It turned `closure.yml` red after PR 11749 merged (run
52018437954, PR 11749's head `0a2e78c4724`), on seed `0x50a1039edb18f7b5`:

```
axis-planar: t = 2.8990700121127175 for a hit at 2.8990773847605107; Ray { origin: Point3 { x: 0.28238521816641676, y: 0.2865338468920284, z: -0.7410577886750717 }, dir: Vec3 { x: -0.0006867361343624554, y: 0.0006214050827244673, z: -3.1268618718419036e-10 } }
```

The row asks that every draw whose conditioning is at least 1e-7 is a hit at
`reach` within 1e-6 of it. This one reads `t` 2.5e-6 of the reach short. The
ray is nearly in the triangle's plane (its out-of-plane part about 3e-7 of
its length), just above the row's conditioning floor.

**Since VGEOM PR 7928** (`vgeom/pick-band`, merge `1ceb5a5eba6`), which read
the crossing as a point of the triangle, its weights read beside each edge
(`crossed`): on that seed the merge's first parent passes and the merge fails
the same way. PR 11749 is a doc link and only drew the seed. The row's own
code has not changed since 2026-09-26. Main `070f3ba4009` fails the same way.

GREEN (lane C, round 13) pinned the draw red at every ε as
`a_flat_triangles_interior_hits_are_accepted_on_a_found_seed`, beside the
random row, which still meets it whenever it draws that seed.

## Done when

The parameter of a crossing at this conditioning is within the row's 1e-6, or
the row's bound is shown too tight for `crossed`'s point and set from its
error, and the pinned draw's wrapper comes off.
