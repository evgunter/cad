---
id: a-cone-cell-whose-speed-varies-eightfold-is-halved-by-window-fraction-so-a-long-cell-beside-a-cut-near-the-apex-is-halved-round-the-cone
kind: issue
title: A cone cell whose speed varies eightfold is halved by window fraction, so a long cell beside a cut near the apex is halved round the cone while its length down the ruling stays thousands of bands
status: open
opened: 2026-12-15
priority: P1
cost: H
design: true
refs: [a-cell-holding-its-faces-whole-closed-boundary-is-never-halved-past-the-lean-bound, a-needle-cone-cut-a-hundred-thousand-eps-from-its-apex-is-refused-against-its-cut-ellipse-in-cells-a-few-bands-across]
---


## Finding

Filed by lane `embedwalk/funnel-rest` (2026-12-15), from the remainder
of `a-cell-holding-its-faces-whole-closed-boundary-is-never-halved-past-the-lean-bound`.
It is a choice of where the walk splits, and it decides no verdict.

**Measured** on main `2bc8597ba0` with the gate-log harness plus a
census of every touching split. The census records the faces, `Refine`,
both readings, each cell's size against the band, and the halved cell's
reach along each axis and the axis `split_axis` picks. It ran on probe
branches only.

**The witness.** `sweep`
`a_plane_near_a_needle_cones_apex::a_needle_cone_cut_off_its_apex_lands_its_closed_forms`
cuts the needle `10⁵ ε` down its seam. Its part below the cut (cone
`2v1` against the cut ellipse `4v3`) refuses `Budget(Pairs)`:
- at the default ε, at 3°, tilt 1.5, spin 0, after 185 to 220 s (runs
  49696768737, 49699500964);
- at `1e-12`, on all 8 poses (49694642374).

Every split has `refine` `None`. The cone cell is 10² to 10⁸ times the
disc's: 10⁴ to 10⁶ bands down the ruling and 1 to 100 bands round the
cone. It is halved round the cone (`U`) about as often as down the
ruling. The cone's speed round the cell varies more than eightfold
along it, so `split_axis` (`Axes::Metric`) takes the window-fraction
rule. That rule keeps the cell similar in the chart, and beside a cut
`10⁻⁴` from the apex that makes it a sliver thousands of times longer
than it is wide.

**Halved by reach instead** (width times the most speed at the nine
stations, in place of the fraction):
- at the default ε, every part below the cut embeds; the refusing pose
  takes 7.4 s, and most other cut halves cost less, by up to 15 times
  (run 49703046433);
- at `1e-6`, the verdicts are unchanged (49708955153);
- at `1e-12`, 3°, tilt 1.5, spin 2 embeds; the other 7 refuse
  `Uncertified { Departure }` at the depth floor in 17 to 85 s, in cells
  about ten bands across. That is the class of
  `a-needle-cone-cut-a-hundred-thousand-eps-from-its-apex-is-refused-against-its-cut-ellipse-in-cells-a-few-bands-across`
  (run 49703053743).
- `mesh` passes its whole slow set at the default ε (49720879704,
  against 49720886550).

But the slow `sweep` set turns 8 rows red (49714413404, against
49714421135):
- five rows at a cone's apex or its shared rulings, in
  `self_intersection_proves_injectivity`: `a_cone_cut_a_thousandth_past_a_graze…`,
  `a_cone_cut_through_its_apex_past_a_graze…`,
  `a_cone_cut_through_its_axis_holds_at_its_apex…`,
  `a_cone_top_against_a_box_edge_across_its_apex…` and
  `a_cone_wedge_past_a_half_turn…`. They refuse
  `Uncertified { Departure }` at the apex vertex or a shared ruling;
- three more: `a_filleted_corners_ball_holds_against_a_face_at_its_pole`,
  `the_bracket_a_hair_short_of_its_bands_crossing…` and `band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted…`.

Keeping the fraction only where a station's speed is zero to
`1024·f64::EPSILON` of its most restores those last three. The needle is
still embedded below the cut at the default ε, and the pins and
`LEAN`'s guards stay green (49726624474, 49726631639). The five cone
rows stay red (49727400107). The cells beside the apex that do not hold
it also need the turn narrowed.

Halving by the speed at the centre instead of the most speed also
embeds the needle below the cut (49711912722). The witness separates
metres from window fraction, not one reading of metres from another.

**The question** (why `design`). A cone cell beside its apex or a
shared ruling needs its turn narrowed below `TURN_FLOOR`, which the
fraction rule does. A cone cell beside a section edge near the apex
needs its length down the ruling cut, which the fraction rule does not
do. Both are cells whose speed varies more than eightfold, and neither
`Refine` nor the collapse reading tells them apart. Candidates:
- read the axis off what the pair shares (a ruling or the apex, or a
  curved section edge);
- take the fraction rule only while the picked axis's reach is within
  some multiple of the other's;
- measure the window fraction against the cell's distance from the
  collapse rather than the root window.

None of these was built.

**Pin, ready to use.** The row used to measure this, at 3°, tilt 1.5,
spin 0 and spin 2 below the cut, is embedded at the default ε and
`1e-6`. At `1e-12` spin 0 refuses `Uncertified { Departure }`. It went
red on main at the default ε (49710720739). It was written into
`sweep/tests/the_walk_cuts_where_its_cells_read.rs` on probe branch
`embedwalk/funnel-rest-probe-headd`. That branch is deleted, but the
row is recoverable from PR 9447's commit `8d5f6e9d00`.

