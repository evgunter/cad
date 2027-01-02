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
| 10 | shelled (2) | Shell | refuses: a spline face's offset is not fitted at the symbolic scalar | refuses too | SHELL's `a-shelled-loft-stops-at-a-section-of-its-fitted-walls` |

- **Placing, turning and copying a loft certify.** Cutting and uniting never do.
- **1, 4, 5, 6 and 8 have two causes each**, and curing one alone certifies nothing. The `f64` run
  leaves readings open though its operation succeeds, so no leaf certifies at any width. Behind that,
  the box refuses.

**Done** when each group's row is closed, or says why its documents stay refused.

## Run again (2026-12-27, main `86874631adc`)

**With PR 11208, 30 of the 52 certify at every width tried, and 22 at none.** The table is from just before it.

The 28, at ±1e-3 and ±1e-7 with 16 leaves, and what each needs. The other 24 certify at ±1e-3. The causes are the same at both widths but
where it says so. "11433" is SECTARMS' PR 11433, a loft's flat wall stored as a plane, merged into that main in a throwaway tree.

| | document | main | with 11433 | what is left |
|---|---|---|---|---|
| 2 | top width in line with the section below (1) | certifies | certifies | |
| 7 | the L (2) | certifies (PR 11024) | certifies | |
| 2 | a corner square at the nominal alone (2), a spin about zero (1) | `CensusRead::EdgesParallel` open | the same | **that alone: closed by a trial, the three certify in one leaf on main.** Closed by PR 11208: the three certify in one leaf at ±0.05, ±1e-3 and ±1e-7. With 11433 they then part: see below |
| 3, 9 | an arc in a section (7), five sections (1) | a weight or a knot wider than a point | not run | INLANE's |
| 1, 6 | the frustum: a block flush under, through the side, cut out (3) | `NoMarch`; `SplineFaceRead::RootOn` | certify, one leaf | 11433 |
| 8 | the frustum on a slant (1) | `CompositeRead::RootOn` | certifies, one leaf | 11433 |
| 4 | the frustum upright (1) | `NoMarch` | certifies at ±1e-7; refused for good from ±6e-4 to ±1e-3 | 11433, and the merge's own fix: PR 11794 (a divider placed off the middles) gave one leaf from ±1e-7 to ±2e-3, and is closed because its question goes, with no cuts in a corner at all (step 3 of what a point holds, the lane of PR 11855). Run this one again when that lane's PR A is up |
| 5 | the frustum level (1) | `NoMarch` | certifies at ±1e-7; at ±1e-3 `CertifyRead::EndpointEnd` is open by the square of the leaf | 11433 and narrower leaves: ±5e-6 certifies and ±6e-6 does not, so 256 of them at ±1e-3. One takes 36 s in a build with its assertions |
| 1, 4, 5 | the curved loft flush under, upright, on a slant, level (4) | `NoMarch` | the same, at the two twisted walls | `a-plane-does-not-march-against-a-curved-spline-wall-over-a-box` |
| 6 | the curved loft, a block through its side or cut out (2) | `SplineFaceRead::RootOn`; at `f64` about 1,000 `SplineRegionRead::Carrier` and 900 `PairWalkRead` open | the same | three: `a-spline-edges-crossing-that-moves-with-the-box-is-read-off-the-face`, ATTEMPTS', and what comes behind |
| 10 | the frustum shelled (1) | refuses at `f64` | builds; over the box it parts from the nominal, by 889 steps from `SessionBoxRead::Reach` on | not traced |
| 10 | the curved loft shelled (1) | refuses at `f64` | the same | SHELL's |

- **Groups 1, 4, 5 and 8 leave nothing open at `f64` any more** (PR 11030), so each is down to the box's cause.
- **What PR 11433 takes away.** `three, slabs, middle corner drawn out` certifies on main and parted with it, by one foot of a wall's image
  (`WallFoot::Image`) and three critical values read at an edge's end (`NurbsSectionRead::CriticalValue`), zero at `f64` and past the band over
  the box. **Both are closed**: the feet leave with their image's certificate (PR 11845), and the critical value is asked only where a node can
  stand at the end (`NurbsSectionRead::NodeApart`). With PR 11433 merged it certifies in one leaf at ±1e-3 and ±1e-7 (2026-12-27), 3,331
  steps in both records.
- A wall flat at the nominal alone is a plane there and a net over the box, so the two records part (`LoftRead::WallKind`). Seen with PR 11433
  on two of group 2: `three, smooth, middle corner moves, square` and the spin about zero.
