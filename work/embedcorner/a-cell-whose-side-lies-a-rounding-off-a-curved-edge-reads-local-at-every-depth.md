---
id: a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth
kind: issue
title: A cell whose side lies a rounding off a curved edge it does not hold is read by no presentation at any depth, so the collinear-cap drum's own body runs out of depth at f64
status: closed
opened: 2026-11-17
priority: P0
cost: M
refs: [the-sliver-concession-reads-inside-the-band-against-the-finished-body-clause]
pr: 8032
branch: embedcorner/drum-rounding
closed: 2026-12-02
---


## Finding

Found by EMBED's lane `embed/conic-arcs` (2026-11-17) while pinning the
drum of `common::latitude_seam::collinear_cap_drum` (`crates/sweep/tests/common/latitude_seam.rs`).
Measured with `injective` (the helper in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`) at f64,
the default depth and 65,536 pairs; the same on main and on the lane's
branch, whose corner reading this shape never reaches.

- **The body.** The drum itself, not its cavity, refuses
  `Budget(Depth { max_cell_depth: 40 })` with 282 cells refused
  (`CellReceipt { candidates: 18, discharged: 2816, refused: 282,
  splits: 3080, .. }`). Its cavity holds
  (`a_drum_cavitys_cap_disc_on_two_half_circles_holds`).
- **The pair.** The cap's disc `1v3` against the half-annulus `2v1`
  across their half-circle `6v3`, at every depth: the disc presented
  (`Zero::Curve`), the half-annulus `Unpresented::Local`. 1,060 such
  splits, at cell widths from 6.2e-2 down to 9.8e-4.
- **The cell.** For example `u ∈ (−1.1e-16, 0.015625)`,
  `v ∈ (−0.515625, −0.5000000000000001)`: just outside the circle at its
  lowest point, the half-circle at `v = −0.5`, a rounding above the
  cell's top side. The half-annulus's only local edge is `6v3`: the
  ball is not decided clear of the arc's enclosure.
- **The raising site.** `graph_read` (`crates/topo/src/injective.rs`)
  refuses in both columns at step 1's choice of run
  (`reaches.iter().enumerate().find(|(_, g)| inside(g))?`): no run of
  the curve over the columns meets the cell's range on the other axis,
  so `present_curved` returns `Local`, and every smaller cell along that
  side is the same.

This is the curved sibling of the line case `present_plane_corner`
reads (`chute`'s annulus cells touching their line from its far side
within rounding). That case is no longer conceded: the sliver is
retired (`embed/remeter`, PR 7329), and such a cell is presented as a
rectangle with no width, or rounding's, and read at the faces' reach
(`the-sliver-concession-reads-inside-the-band-against-the-finished-body-clause`,
"Landed"). What a fix needs: a reading of a cell
that the curve passes outside of, by an amount the band decides, as a
cell the curve does not bound (its face's part of the cell is all on one
side, or none of it), which is the sliver row's question for a curve.

The at-rest gate asks every finished body, so it would refuse this
drum at its door. Pinned by
`the_collinear_cap_drum_itself_runs_out_of_depth_off_its_half_circle`
(282 refused; 210 since PR 7131's frames), which goes red when the drum
holds, and by `a_drum_of_radius_0_7_runs_out_of_depth_off_its_half_circle`,
the same drum at radius 0.7 (below).

The sliver fork's recommendation (PR 7095: a thin rectangle read rather
than conceded, the departure margin metered at the faces' reach) would
not reach this cell as it stands: `graph_read` refuses at step 1's
choice of run, before any rectangle is built or any margin taken, so
the reading needs a rectangle for a cell the curve passes outside of
first.

## Re-banded P0 (EMBED orchestrator, 2026-11-17)

The at-rest gate (P0) would refuse this drum at its door, and a blocker
takes the band of what waits on it. It is the curved twin of the
question the sliver fork put to Ev (PR 7095), and by this row's own
note that fork's reading does not reach the cell: `graph_read` refuses
at its choice of run, before any rectangle or margin exists.

## Instance: a sphere's cell beside a cap's circle, in the circle's pose (EMBED, lane lune, 2026-11-18)

The two-arc lune's hollow (`two_arc_lune` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`), turned
about `x` by 0.3, about `(1, 1, 1)` by 1.0 or about `z` by 1.2, refused
`Uncertified` at the lane's first head (`f35afe01`). The cells were the
cavity's sphere halves beside a cap's circle, read in the circle's pose
(`present_posed`, `crates/topo/src/injective.rs`), where the circle is
a parallel. A cell outside the face, its side a rounding off that
parallel's enclosure, was read `Local` at every depth: no line put it
on the parallel's non-face side, and with no extent in the pose no sheet
said it missed the face. That is this row's class, on a line of a pose
rather than a curve of the stored chart.

**What answers it for a pose:** the posed extent (`posed_extent`,
granted only where every row of the outer loop has an enclosure in the
pose, the lift closes on one sheet without wrapping the azimuth, and its
orientation is certified to make the face the bounded side), read by
`sheets` as a stored extent is. Those cells now read `Missed`
(`Vacuous`): 6 on the plain hollow, 86 over it and the six turns, and
every turn holds (`a_two_arc_lunes_hollow_holds_turned_six_ways`, and a
pinned sweep of 24 rigid motions). It does not answer this row's drum:
the drum's cell is the stored chart's, beside a curve, not a line of a
pose, and its face's extent already exists there.

## 2026-11-18 — the drum family, and the radius-1 drum's holding by alignment that PR 7131 then moved (EMBED, lane rational-window)

Measured with `injective` at f64, the default depth and 65,536 pairs,
main `c5bc653ae` against `embed/rational-window`, where `boundary_of`
reads each edge's box corners off its cover over its span
(`cover::arc_cover`, `Cover::box_in`) instead of one interval
evaluation. Windows printed with an uncommitted print in `window_of`.

- **What moved on the radius-1 drum.** One window: the half-annulus
  `2v1`'s, whose low `u` and `v` ends were `−1.0000000000000004` (the
  outer circle's interval evaluation over its span) and are
  `−1.0000000000000002` (its arc's closed-form extremum, one ulp
  tighter). Halving from that end lands the cells' sides on `−0.5`
  exactly, the half-circle's own bound, where main's window landed them
  on `−0.5000000000000001`, a rounding off it. The drum then holds:
  `Holds`, 18 candidates, 1,030 discharged, 0 refused, 1,012 splits.
  The holding is the engine's own discharge of every pair; nothing about
  this row's cell was read differently.
- **Other radii still meet it.** The same drum built at radius `r`,
  height `h`, ring at `r/2`:

  | `r`, `h` | main | branch | branch, crest exact (M6) |
  |---|---|---|---|
  | 1, 2 | `Budget(Depth)`, 282 refused | holds | holds |
  | 1, 1.3 | 282 | holds | holds |
  | 2, 3 | 282 | holds | holds |
  | 0.7, 2 | 282 | 280 | 282 |
  | 0.3, 0.9 | 234 | 448 | 234 |
  | 1.1, 2.3 | 152 | 436 | 210 |
  | 0.9, 1.7 | 148 | 282 | 140 |
  | 1.3, 2 | 140 | 284 | 140 |

  The last column is PR 7120's review's mutant M6 (on
  `embed/rational-window-review`): the arc cover's crest read as
  `√(p² + q²).min(|p| + |q|)`, exact on the world axes
  (`work/onecopy/an-arcs-cover-reads-its-crest-a-rounding-out-where-the-radius-squared-rounds.md`).
  This row stands without the crest's rounding.

  So the drums whose windows halve onto the half-circle hold, and the
  others refuse as before: the cell this row names is still read by no
  presentation, and a window reaches it whenever its halvings miss the
  curve's bound by a rounding.

**Re-measured 2026-11-21**, main `45023f4e3`, and again on `0cae9969f` with every count the same (with PR 7131, which reads a
stored frame at `Interval` by its polar enclosure summed exactly)
against `embed/rational-window` merged onto it. Every drum of the
family refuses on both, and the radius-1 and radius-2 drums read the
same receipt on both: 210 refused, 3,250 and 3,222 discharged. The
frames moved the windows again, and the alignment the branch's windows
had given at `c5bc653ae` is gone. So the holding above was alignment
alone, and this row's cell is reached by every drum of the family now.

| `r`, `h` | main `45023f4e3` | branch merged onto it |
|---|---|---|
| 1, 2 | 210 refused | 210 |
| 1, 1.3 | 210 | 210 |
| 2, 3 | 210 | 210 |
| 0.7, 2 | 232 | 294 |
| 0.3, 0.9 | 234 | 448 |
| 1.1, 2.3 | 210 | 440 |
| 0.9, 1.7 | 140 | 294 |
| 1.3, 2 | 146 | 288 |

- 2026-11-25 (LATHE one-band lane, PR 7414): the collinear-cap drum
  (`self_intersection_proves_injectivity::the_collinear_cap_drum_itself_runs_out_of_depth_off_its_half_circle`)
  now holds: a full revolve's wall is one band and its caps whole discs,
  so the drum has no half-annulus cell beside a half-circle. That row
  pins `Holds` (its name kept, as the slow set lists it). The radius-0.7
  drum, whose half-circles are drawn by hand, is still this row's
  witness.
- 2026-11-30 (EMBED orchestrator): the lune unit (PR 7113) landed with
  EMBED's second landing (PR 7679, main `1c22480bae`, 24 Nov). It read
  the posed instance above (the lune's hollow, by the posed extent),
  not this row's drum. The collinear-cap drum holds since LATHE's PR
  7414 (note of 25 Nov). What is left is the radius-0.7 drum, whose
  half-circles are drawn by hand
  (`a_drum_of_radius_0_7_runs_out_of_depth_off_its_half_circle`). The
  row is open again and moved to EMBEDCORNER, `beside_curve`'s ground.

## Re-measured (2026-12-02): the drum still runs out of depth, at an exit neither tree traced

The radius-0.7 drum still runs out of depth on both trees (its pin
passes; the collinear-cap drum holds). On main `cff2be1fe6`
(`embedcorner/remeasure-main`): `Budget(Depth)` at depth 40 between the
disc `1v3` and the half-annulus `2v1`, whose cells sit either side of
`u = −0.35` (the half-annulus's side at `−0.35000000000000003`), raised
by the walk's distance split (`Bound::pair`, `clearance.rs`), not by
`departure`: the two cells' locals have no near shared cell. On
stuck-typing's head (`embedcorner/remeasure-stuck`): the disc is
`Of(Curve)` at the half-circle and the half-annulus `Local` in the cell
just outside it, at a site that is neither `beside_curve`'s last arm nor
`unread`; `graph_read`, the row's site, was not instrumented. Neither
says whether the half-annulus's local boundary lacks the edge.

## Closed (2026-12-02)

Built by PR 8032 (`embedcorner/drum-rounding`), single FULL review approving with fixes, fix pass read. The trace: the annulus's cell lies one rounding (5.55e-17) off the ring at the four points where the disc's window touches it, and `graph_read`'s step 1 took only a run meeting the cell, so no presentation read it at any depth; main's distance-split `Budget(Depth)` and stuck-typing's `Local` were two pairs of one walk. `graph_read` now reads the run nearest the cell; soundness rests on step 2 (`apart` over `R`'s range, `alone` over `R`'s ball) spanning the gap, and a side sweep of 5,432 cells around the rim is a row. The radius-0.7 drum and its ring family hold in every pose at both scalars. Filed on EMBEDWALK: the region test is ball-only and the distance split reads a cell's whole rectangle.
