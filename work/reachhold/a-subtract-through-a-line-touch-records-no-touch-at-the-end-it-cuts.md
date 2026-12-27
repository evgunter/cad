---
id: a-subtract-through-a-line-touch-records-no-touch-at-the-end-it-cuts
kind: issue
title: A subtract that cuts through a line touch records no touch at the end it makes, and the gate finishes the body
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: M
---

Found by `reachhold/line-touch-end-confirm`, outside its fence.

## What

`crates/topo/README.md` C3: "A record of the touch at each end bounds it,
unless it closes. An end with none is `UnrecordedContact`." A subtract
whose tool cuts through a recorded line touch makes a new end, where a
rim edge of one solid touches a rim edge of the other. In these poses it
writes no record there, and the result finishes at `Bar::Tier3Prime`.

- **Two unit discs about `(0, 0)` and `(2, 0)`, `z ∈ [0, 1]`, their
  seams at `y = ±1`.** They kiss along the ruling through `(1, 0)`, and
  their union holds the face–face record and an edge–edge record at each
  end, `z = 0` and `z = 1`. Less the block `[−3, 3]² × [0.6, 1.6]`, the
  result holds the face–face record and the edge–edge record at `z = 0`.
  Nothing records the end at `(1, 0, 0.6)`. Less the slab
  `z ∈ [0.45, 0.55]`, it has the two at `0` and `1` and none at the
  slab's two walls. Both are so on main at `cc226939dcd` (`probe.yml` run
  51538874754).
- **The boss of
  `sweep/tests/a_touch_beside_its_face_record_is_confirmed_on_the_line.rs`**
  (flat cap tangent to a disc's wall along `z ∈ [0.2, 0.8]`). Less the
  same block it has the record at `z = 0.2` and none at `z = 0.6`. Less
  the slab `z ∈ [0.45, 0.55]` it has the two at `0.2` and `0.8` and none
  at the slab's two walls.

The boss does the same with its rim's vertices on the ruling or off it,
in both orders of the union, and so does an intersection with the same
blocks: `∩ [0.45, 0.55]` holds the face–face record alone, with neither
end recorded. The square-ended rod beside the disc does it too.

**The boss's cuts are new with `reachhold/line-touch-end-confirm`.**
Without it, no such body came out:

| Pose, both union orders | Without it | With it |
|---|---|---|
| Rim vertices on the ruling: less `z ≥ 0.6`, `[0.45, 0.55]`, `[0.25, 0.75]` or `z ≤ 0.4` | the union builds, each cut refuses `CarryRefused { Unread }` | builds, with no record at the cut |
| The same body `∩` the top or the bottom block | refuses the same way | the same |
| Rim vertices off the ruling | the union refuses `Census(Touch)` | the union, the cuts and the `∩`s build, with no record at the cut |

The discs do it on main, and the rod does with the new reading switched
off.

Two other cuts do write the record, an edge–edge one:

- a split of any of these bodies at `z = 0.6`, on each side;
- from the two discs, the block `[0.9, 1.1] × [−0.1, 0.12] × [0.7, 1.6]`,
  which leaves both walls standing beside it. It writes one at `z = 0.7`
  (the same run on main).

## Owed

The record at each end that a subtract cuts into a line touch. The gate
does not see the gap, since it confirms a face–face record without asking
for its ends
(`work/censusread/a-two-carrier-curve-touch-has-no-bounded-locus.md`), so
that row waits on this one or turns these results into refusals.

## Closed: 2026-12-24 (`reachhold/subtract-cuts-a-line-touch`)

**The cause.** The carry reads a cut's new end as two edges that the cut
minted, one on each wall, and needs both walls' divisions to name theirs.
A division names a section edge only where every twin of it, a cell at the
same place, bounds that face's pieces alone (`boolean::ops`
`Incidence::chords`). Twins were found by their two end points. A cut all
round a disc makes two half circles between the same two points, so the
half on one wall counted as the twin of the half on the other wall, and
the edge was dropped. A block that cuts only part of the way round makes
no such pair, which is why that one recorded its end.

**The change.** An edge's twin now runs the same path between the points
(`census::edges_are_one_path`), read where a record asks for the division
of a face, and a record whose answer turns on a pair that does not read
refuses `CarryRefusal::DivisionUnread`. Every pose of the tables above records
each end that it cuts, for the subtract and the intersection, in both
orders of the union.

**A cut through the touch's end.** Two more changes let a split through
the end build: an edge that meets the line at its own end alone is read as
not touching inside itself, and a split names the cut's vertex on a piece
that a join has since taken into its neighbour. Without the second, one
side of such a split lost its record in silence. The square-ended rod did
that before.

**Still open.** `work/reachhold/a-cut-at-the-level-of-a-line-touchs-end-refuses-unread.md`
(loud), `work/reachhold/a-split-that-merges-a-seam-away-loses-the-touch-at-its-cut.md`
(silent, splits only), and the gate, which does not ask for a line
touch's ends: `work/censusread/a-two-carrier-curve-touch-has-no-bounded-locus.md`.

Rows: `sweep/tests/a_touch_beside_its_face_record_is_confirmed_on_the_line.rs`,
`a_cut_across_a_touch_records_the_ends_it_makes` and
`a_cut_through_a_touchs_end_keeps_it_or_refuses`.
