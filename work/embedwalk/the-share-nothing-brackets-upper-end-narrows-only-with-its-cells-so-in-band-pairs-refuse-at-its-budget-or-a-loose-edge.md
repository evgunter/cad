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
(`Bracket::witness`, `min_separation`'s own).
Two stations face each other only where the two faces' cell grids
line up. Otherwise the upper end narrows only as fast as the cells
shrink, or stops at the grids' offset. The lower end reaches the true
gap within a level or two. So a pair whose least distance is in the
band reads a bracket across the band's edge rather than wholly in it:
- **the `3ε` and `0.7Kε` dips, turned** (`narrow_faces_rows`; probe
  runs 49740348644, 49740357377, 49740368565, MEASUREMENT ONLY): the
  lower end reads the dip, the upper end about `5.5e-5`, still halving
  when the bracket's 4096 pairs run out, at every ε. They refuse
  `BracketBudget`.
- **loose upper ends where the bracket stalls**: the same dips as built
  and mirrored read `(3.0e-9, 3.5e-3)` at the default ε; the revolved
  notch 0.3 bands over its plate reads `(3.0e-9, 0.187)` on `P`
  against `T`; and two unit bricks' facing faces, `K·ε/2` apart and set
  `0.3` apart along `y`, read `(5.0e-9, 0.05)`
  (`clearance::bracket_rows`).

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

## Measured: the tight rim's slab in placements (2026-12-17, EMBEDCORNER `embedcorner/thin-face-cap`, PR 9513)

The slab `rect(2, f·Kε)` extruded by `(ε, 0, Kε)` (caps `1v1`/`2v1`
exactly `Kε` apart, sharing nothing), with its end faces read whole
(PR 9513), asked on main and on the gate merge alike at f64
(`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`):

| placement | f = 1.002 | f = 1.1, 1.5 |
|---|---|---|
| as built, non-dyadic shift | Embedded | Embedded |
| turned about `(1, 2, 3)`, mirrored | `BracketBudget 1v1/2v1` | `BracketBudget 1v1/2v1` |
| a hundred units out | `Budget(Pairs) 1v1/2v1` | `BandGap 1v1/2v1` |

So a share-nothing pair in the band a hundred units out at `f = 1.002`
still spends the pair budget rather than refusing typed. Not traced
further here.

**The row no longer reads these** (2026-12-22, PR 9814): PR 8408's part
ask refuses `1v1`/`3v1` before the walk reads the caps, so the test's
whole-body verdicts name that pair. Asked alone at `f64` the caps still
refuse as above but for the slab's lean, now `0.9ε`: `BracketBudget`
turned and mirrored at `f = 1.002`, `Budget(Pairs)` at `f = 1.002` and
`BandGap` at `f = 1.1` a hundred units out (the review's probe).
