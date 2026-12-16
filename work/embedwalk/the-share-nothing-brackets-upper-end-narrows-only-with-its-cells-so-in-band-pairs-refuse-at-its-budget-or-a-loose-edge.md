---
id: the-share-nothing-brackets-upper-end-narrows-only-with-its-cells-so-in-band-pairs-refuse-at-its-budget-or-a-loose-edge
kind: issue
title: The share-nothing bracket's upper end is centre stations, which narrow only with the cells, so pairs in the band refuse at the bracket's budget or with an upper end millimetres out
status: open
opened: 2026-12-15
priority: P2
cost: M
refs: [a-slabs-two-caps-k-eps-apart-sharing-nothing-spend-the-pair-budget-in-the-distance-walk]
---



## Finding

From `embedwalk/slab-caps`. The bracket of two faces that share
nothing (`clearance::least_distance`) takes its upper end from the
separation of two centre stations, each placed on its face
(`bracket_witness`), as `min_separation` does (`Bracket::witness`).
Two stations face each other only where the two faces' cell grids
line up. Otherwise the upper end narrows only as fast as the cells
shrink, or stops at the grids' offset. The lower end reaches the true
gap within a level or two. So a pair whose least distance is in the
band reads a bracket across the band's edge rather than wholly in it:
- **the `0.7Kε` dip, turned, at ε = 1e-12** (`narrow_faces_rows`;
  trace run 49678716241, MEASUREMENT ONLY): lower end `6.99997e-12`,
  upper end `7.8e-5`, still halving when the bracket's 4096 pairs run
  out. It refuses `BracketBudget`.
- **loose upper ends where the bracket stalls**: the same dip's bracket
  reads `(3.0e-9, 3.5e-3)` at the default ε; the revolved notch 0.3
  bands over its plate reads `(3.0e-9, 0.187)`; and two unit bricks'
  facing faces, `K·ε/2` apart and set `0.3` apart along `y`, read
  `(5.0e-9, 0.05)` (`clearance::bracket_rows`).

Each refusal is sound, since neither end parts the pair, and each is
typed as `[tolerance.measure]` reads it. The upper end is what keeps
them from reading the band's finding (`BandGap`, wholly in the band) or
parting.

## What a fix needs

An upper end that converges to the least distance: a closest-point
witness between the two cells, for example a foot-point solve whose
two points are then evaluated and placed on their faces as the
stations are today. With it, a pair in the band reads wholly in the
band, and one past it parts.
