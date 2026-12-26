---
id: a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does
kind: issue
title: A loft certifies over a box as it stands, and nothing cut from it or joined to it does
status: open
opened: 2026-12-25
priority: P1
cost: H
---

The parent of the rows that it links. Measured 2026-12-24 with `probe/loft-drives` on `boxfinish/probe-loft-drives` at `440ccaf18e` (never merge), whose `results/` holds every
line. The tree was main `ec420e9227` with PR 10738.

**52 loft documents, each with one variable**, driven at ±0.05, ±1e-3, ±1e-7 and 6e-11 with at most 16
leaves. 23 certify at every width. A cubic through four sections does too but at ±0.05, where it ran
out of a 5 GB limit. The other 28:

| | document | node | over the box | at `f64` | row |
|---|---|---|---|---|---|
| 1 | united with a block flush under it (2) | Union | refuses `NoMarch`: a plane against a spline wall | succeeds, with 152 `CompositeRead::PastTheBand` and 16 `CellRead::Excluded` open | `a-lofts-flat-wall-is-a-spline-so-no-plane-cuts-it-over-a-box`, and ATTEMPTS' `a-cut-or-united-lofts-searches-leave-their-prunes-open-at-f64` |
| 2 | a side or corner in line with the section below at the nominal alone (3), a spin about zero (1) | Loft | `CensusRead::EdgesSpan`, `CensusRead::EdgesParallel` | closed | `two-edges-parallel-at-the-nominal-alone-leave-the-leaf-open-in-the-census` |
| 3 | an arc or a circle in a section (7) | Loft | refuses: weight 1 is wider than a point, even where only the height moves | closed | INLANE's `an-enclosure-carrier-holds-point-weights-and-knots` |
| 4 | cut upright (2), and the curved one on a slant (1) | Split | refuses `NoMarch` | `CellRead::Excluded` open | the two of 1 |
| 5 | cut level (2) | Split | out of memory | 4 `PastTheBand` and 4 `Excluded` open | `a-loft-cut-level-over-a-box-runs-out-of-memory`, and ATTEMPTS' |
| 6 | a block through its side, united or cut out (4) | Boolean | refuses in `Crossing(OnEdge)`, `[0, 1.8e-5]` at a leaf of 1.25e-4 | about 2,500 `SplineRegionRead::Carrier`, 900 `PairWalkRead`, 8 `Excluded` open | ATTEMPTS'; the refusal has none |
| 7 | an L whose inner wall moves (2), from ±1e-3 up | Profile | `profile::Gate::SegmentGap` | closed | `an-l-whose-inner-wall-moves-leaves-two-segments-gap-open` |
| 8 | the frustum, cut on a slant (1) | Split | refuses: whether the plane cuts an edge or grazes it, `±7e-6` | 2 `PastTheBand` and 4 `Excluded` open | ATTEMPTS'; the refusal has none |
| 9 | five sections, cubic (1) | Loft | refuses: a breakpoint is wider than a point | closed | as 3 |
| 10 | shelled (2) | Shell | refuses: a spline face's offset is not fitted at the symbolic scalar | refuses too | not looked for |

- **Placing, turning and copying a loft certify.** Cutting and uniting never do.
- **1, 4, 5, 6 and 8 have two causes each**, and curing one alone certifies nothing. The `f64` run
  leaves readings open though its operation succeeds, so no leaf certifies at any width. Behind that,
  the box refuses.

**Done** when each group's row is closed, or says why its documents stay refused.
