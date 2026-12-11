---
id: a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget
kind: issue
title: A thin tube whose halves share both seams still refuses Budget(Pairs) turned off its stored pose, or with its seams not a half turn apart: the torus at minor radius 1e-6 turned about (1,2,3) by 0.7, and the rod at 1e-6 turned so
status: closed
opened: 2026-12-06
priority: P0
branch: embedwalk/thin-torus-2
pr: 8769
closed: 2026-12-10
---

## What remains

#8722 makes the stored-pose case hold. A cell turning at least a tenth
short of a quarter turn along one axis only is halved there first
(`clearance.rs` `TURN_FLOOR`), so a half tube is cut between its seams.
Two parallel shared lines get a plane through them (`injective.rs`
`planes_through`). The torus `tube_along_arc(2, 1e-6)`, the rod of
radius `1e-6`, and the shelled torus's cavity at `t = 0.499_999` are
`Embedded` in their stored pose.

What still refuses, measured by the #8722 review (Fable). Head run
47869568642, base run 47868049725:

- **The torus turned.** Minor radius `1e-6`, turned about `(1, 2, 3)` by
  `0.7`: `Budget(Pairs)`, 26,967 discharged / 65,533 splits, at `f64`
  and at `Interval`. It still refuses with the turn floor lowered (run
  47871592093), so the floor is not what stops it.
- **The rod turned.** Radius `1e-6`, turned the same way:
  `Budget(Pairs)`, 27,252 / 65,527. That is exactly the receipt with the
  parallel-line plane removed. `planes_through`'s two-line arm asks
  `one_line(d, e)`, and `one_value` holds only where every component of
  both stored directions is one point value. Traced on the #8722 probe
  (run 47940784901): the turned rod's two seam lines carry the same
  direction enclosure, `x ∈ [0.3947397981737997, 0.39473979817379984]`
  and likewise in `y` and `z`, each an ulp wide and not a point. So
  `one_line` refuses, the arm offers no plane, and a rigid motion
  decides whether the rod certifies. Two brackets alike are not one
  value (`one_plane`'s doc): what would part these is an argument that
  the two lines are parallel in every member, and that is not this
  arm's reading.
- **Seams not a half turn apart**
  (`a-narrow-sector-of-a-thin-tube-holding-both-shared-seams-is-halved-along-its-length`
  has the receipts): 170°/190° at `1e-3` cost 11,958 splits; 100°/260°
  at `1e-6` refuse `Budget(Pairs)`.

The cause common to the first and third: a cell holding two shared
sides opposite each other is not presented (`injective`'s `zero_of`).
Only the turn floor cuts it between them, and only where that axis
alone turns enough in the cell's own chart.

## Before #8722

Measured 2026-12-06 for EMBEDGATE (lane f64-cavity, on main
`136648b158`), with the shell's cavity gate asked at f64.
`shell7_r2_probes::p2_the_torus_at_a_thickness_approaching_its_minor_radius`
refused `Budget(Pairs { max_cell_pairs: 65536 })` on the cavity's
`3v1 × 4v1`: receipt 27,300 discharged / 65,533 splits / 38,235
abandoned, 0 certified.

## Evidence from EMBEDCONE (2026-12-10, PR 8901)

On the common cause: `zero_of`'s last arm now names the axis between two
opposite zero sides, and `clearance::split_by` halves it before
`TURN_FLOOR`. The axis rides only where one face of the pair is unread.
Where both halves of a tube are unread, as on the half torus's two-edge
pairs, no axis is carried, and `TURN_FLOOR` still cuts them.

The narrow sector moved in its stored poses (the sector row's evidence). The
20° sector rod turned about a generic axis, or mirrored, at 1e-4, still
refuses `Budget(Pairs)` at 65,527 splits. This is consistent with this row's
turned-rod cause (`planes_through`'s two-line arm offers no plane through
seam directions that are enclosures), but it was not traced.

`a_thin_tube_whose_halves_share_both_seams_is_embedded` is unchanged at 589
splits. The turned torus was not measured.

## Closed (2026-12-10, PR 8769)

The turned torus and the turned rod are `Embedded` at `f64` and at
`Interval`, at the default ε and at `1e-6`
(`self_intersection_proves_injectivity::a_thin_tube_turned_off_its_stored_pose_is_embedded`,
slow set; hosted `probe.yml`, before on main 48634739370 /
48634755046, after 48639995206 / 48640017883). At the default ε main
refuses both `Budget(Pairs)` (torus 31,372 discharged, rod 27,252 /
65,527 splits); the head reads the rod at 16 / 7, and the whole row
runs in 16 s on the review-fix head (run 48667049099; 0.57 s before the fix pass dropped the conic plane arm and the banded past-side reading, which the row does not need to certify).

- **The torus**: two cells, one on each half, part only along the
  torus's axis and only by the profile. Each cell's support is read off
  its carrier's cover in the carrier's frame (EMBED's
  `Surface::cover_over`, PR 8643), and `support_separation` also reads
  the gap along each carrier's axis. Without the axis direction the
  turned torus still refuses `Budget(Pairs)` (run 48634897333).
- **The rod**: two seam lines get a plane where their stated
  directions are equal bit for bit (`injective.rs` `stated_parallel`),
  or, lifted, where the plane through one holds the other only to the
  band (`Banded`), that side then read by value.

Residue, filed: below ε `1e-9` the turned rod still refuses, and the
torus does not finish once turned
(`a-turned-narrow-sector-of-a-thin-rod-spends-the-pair-budget-at-interval-below-1e-9`).
The seams not a half turn apart are a different cause and live on
`a-narrow-sector-of-a-thin-tube-holding-both-shared-seams-is-halved-along-its-length`.
