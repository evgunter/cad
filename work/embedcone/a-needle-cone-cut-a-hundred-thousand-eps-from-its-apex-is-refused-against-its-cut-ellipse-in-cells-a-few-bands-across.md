---
id: a-needle-cone-cut-a-hundred-thousand-eps-from-its-apex-is-refused-against-its-cut-ellipse-in-cells-a-few-bands-across
kind: issue
title: A needle cone cut 10⁵ε from its apex is refused between its wall and its cut ellipse in cells one to ten bands across, both faces presented
status: open
opened: 2026-12-15
priority: P2
cost: M
refs: [a-cell-holding-its-faces-whole-closed-boundary-is-never-halved-past-the-lean-bound, a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget]
---


## Finding

Filed by EMBEDWALK (lane `embedwalk/funnel-rest`, 2026-12-15), from the
remainder of
`work/embedwalk/a-cell-holding-its-faces-whole-closed-boundary-is-never-halved-past-the-lean-bound.md`.
Measured with the gate-log harness (EMBEDWALK's
`embedwalk/budget-remeasure-instrument`, cherry-picked onto main
`2bc8597ba0`) and a cell-pair census of every touching split (faces,
arm, `Refine`, both sides' readings, each cell's size against the band).
The census ran on probe branches only and was not committed.

**The witness** is `sweep`
`a_plane_near_a_needle_cones_apex::a_needle_cone_cut_off_its_apex_lands_its_closed_forms`.
It cuts the 1° and 3° needles by a plane through the point `10⁵ ε` down
the seam ruling from the apex. The part above the cut is the tip: the
cone face `1v3` and the cut ellipse `5v1`. The gate's ask on the tip
refuses `Budget(Pairs)` between those two faces:

| ε | tips refused | run |
|---|---|---|
| default | 1 of 8: 3°, tilt 1.5, spin 0 | 49696768737 |
| `1e-6` | the same 1 of 8 | 49708944118 |
| `1e-12` | 7 of 8: every pose but 3°, tilt 1.5, spin 2 | 49694642374 |

Halving long cone cells by reach rather than window fraction (a probe;
see EMBEDWALK's
`a-cone-cell-whose-speed-varies-eightfold-is-halved-by-window-fraction-so-a-long-cell-beside-a-cut-near-the-apex-is-halved-round-the-cone`)
leaves these as they are (runs 49703046433, 49708955153 and
49703053743).

**What the walk splits.** Every split of these asks is a `Departure`
split at the shared ellipse with `refine` `None`. Both faces' readings
are presented and neither needs a smaller cell. The two cells are
within a factor of ten of each other, and most splits come once both
cells are one to ten bands across:
- at the default ε and `1e-6` (the census is the same split for split,
  since the pose is set in ε), each piece is presented with no zero;
- at `1e-12`, each piece is presented with a zero.

The walk halves both faces evenly, so it does not starve either face.
No choice of which cell to halve, or where, changes a pair whose two
cells are already at the band's scale. The departure does not part the
two faces there, so this is a reading the departure lacks, not a choice
of where the walk splits.

**The pose.** At tilt 1.5 the plane makes about 1.1° (3°) and 3.1° (1°)
with the wall. Within the band it lies `1/sin` of that from the shared
ellipse, about 52 and 18 bands. At spin 0 the ellipse's vertex is on the
cone's one seam, and tier 3′ already refuses that pose there
(`work/splitdoor/tier-3-prime-cannot-settle-a-ruling-against-an-ellipse-it-ends-at-on-a-needle-cone.md`).
At `1e-12` the tip's dimensions in bands are the same as at the default
ε, so what changes there is the precision of the reading, not the
geometry.

**Asked first:** whether the departure can part a cone and a plane that
meet at a crease of a degree or two, in cells a few bands from the
crease, by reading the crease's angle levered from the shared edge;
otherwise, whether the pair is typed (stuck, or in band) before the
pair budget, as `a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget`
asks for its own pairs.

**The part below the cut at `1e-12`.** On main, the cone `2v1` against
the cut ellipse `4v3` refuses `Budget(Pairs)` on all 8 poses. Its long
cone cells are halved round the cone by window fraction (EMBEDWALK's
`a-cone-cell-whose-speed-varies-eightfold-…`). Halved by reach instead,
3°, tilt 1.5, spin 2 embeds. The other 7 refuse `Uncertified { Departure }` at the depth
floor in cells about ten bands across, both presented (run 49703053743).
That is this row's class.

Moving the halving to the partner once a cell is at its floor (a probe,
run 49710582244) turns those 7 back into `Budget(Pairs)` at about 310 s
each.

## At the least ε since PR 9580 (GREEN, lane B, 2026-12-26)

PR 9580 (ONEROUND) moved the least ε the gate runs from 1e-12 to 1.37e-12. There, spin `0` of `the_walk_cuts_where_its_cells_read::a_needle_cone_cut_near_its_apex_is_embedded_below_the_cut` is `Embedded` (2719 discharged, 2714 splits, on main `178d7d13a30` locally), so its refusal pin, keyed on the least ε, went red in the 12-25 nightly. The pin is now keyed on 1e-12, where the cut still refuses at the departure. The gate no longer runs 1e-12, so this row's refusal is seen only by a run at that ε.
