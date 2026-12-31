---
id: a-spline-carriers-walk-ends-on-a-reading-of-a-cell-it-quartered
kind: issue
title: A walk over a spline face's carrier ends on the first reading left undecided, though the cell it was read on was quartered since, so a box beside the trim stays open at every width
status: open
priority: P1
cost: M
opened: 2026-12-25
---

Found by the review of PR 11053 (its M3), and traced on that PR's branch
(2026-12-25).

`spline_region`'s `carrier_walk` keeps the first reading that it leaves
undecided (`keep`), whichever cell it was read on. A cell so read is quartered,
and the outcome rests on the cells at the floor. An agreeing ladder answers
past a rung over a box only where every reading left there is a terminal
sliver (`geom_core::ladder::climb_agreeing`), so one early cell's reading holds
the whole ladder open.

**Witness**: `topo`
`validate::open_ladder_rows::a_box_by_a_spline_tops_trim_is_open_though_every_member_passes`.
A cavity's corner stands 20 ε past the trim of a flat biquadratic top. The
chart's least speed meters its way to the trim as 1.09999999e-8, against an
escalation of 1.1e-8, on a cell one step below the whole chart. The box is open
at each half width from 0.05 ε to 1e-5 ε at ε 1e-9, open at 1e-6 too, and
certified at 1.37e-12. Every member passes, so a drive would split such a leaf
to its budget. Main certified it, by the
rule that also certified falsely.

Two things are needed:

- the walk records what it rests on: the floor cells' readings, and not those
  of a cell that it quartered (`k_stats::Wanting` is that for a one-sided test);
- `SplineTrimRead::Side`, which is read on `f64` values of the trim, comes as
  an enclosure over the box. An `f64` value says nothing of the members, so the
  ladder never passes it over a box, and the floor cells' own readings here are
  such values (2.46e-9, between 2e-9 and 1.1e-8).

`attempts/loft-prunes` (PR 11030) does not touch it: tried on a merge.

**The same loss, wider than this walk** (the second review of PR 11053, by
reading): a rung kept on a limit at every scalar beside one that answers keeps
the box open at every width too. `boolean/join.rs`'s `seam_germ_side` has it
where a chord bounds a region on a spline sheet (`HoldingUnread::Spline`, always
a limit), which
`work/cleavetail/a-section-chord-on-a-spline-region-reads-no-region-normal.md`
is to cure.

- 2026-12-25 — Both changes are in `spline_region` and `spline_trim`, where
  `attempts/loft-wall-cell` works next (a wall's extent as an enclosure, and a
  cell that stops once it is no more than twice its widest enclosure): the row
  is that lane's. (ATTEMPTS)

## Read 2026-12-26 (nothing run)

Still so in this checkout. `carrier_walk` (`crates/topo/src/spline_region.rs`)
calls `keep` at four places: the cell's floor distance, the cell's placement in
the trim, the foot's distance, and the foot's placement. All four come before the
cell is quartered, and nothing clears `pending` when it is. `leaf` and `open` are
set at the floor only, so the place where a floor cell's reading would be kept
alone is the `depth == CELL_DEPTH || ..` branch.

## The way to the trim, read on `f64` over a box (PR 11172's review, 2026-12-26)

The second point above parts members too, and a wall read over a box makes it
reachable. Points at quarter centres of a wall, 120 poses at ε 1e-9, on that PR's
first size: 22 In or Out boxes and 35 balls shown clear left nothing open. In 1 of the
22 and 4 of the 35 a member leaves an escalation that the box lacks, of
`SplineTrimRead::Side`, its margin just under 10 ε. With the greatest size a member's
cell can have, and no radius over a box, 8 and 20 boxes close. Over three ε, 174 such
boxes: no member answered otherwise and none refused. So a leaf can part there on its
record, and none was seen to part on its answer.

## The first point is built (2026-12-29)

A reading of a spline face is one question (`SplineRegionRead::Face`), and its
record holds the answer and what that rests on (`spline_region`'s module docs, "What
the reading leaves on the record"). A cell that was quartered leaves nothing beside
an answer, by its floor or by its place in the trim. A middle in band at every member
leaves nothing either, and every member comes to the foot that the box hands on. A
reading that is unsettled leaves one escalation, and is split by it.

**The second point is open**, and the witness above with it: by reading, its corner is
unsettled over the box by `SplineTrimRead::Side`, which is read on `f64` values.
