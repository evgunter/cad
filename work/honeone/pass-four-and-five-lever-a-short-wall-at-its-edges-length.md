---
id: pass-four-and-five-lever-a-short-wall-at-its-edges-length
kind: issue
title: Pass 4 and pass 5 lever a planar wall at its edge's length, and decide a short wall's in-band touch inside one solid
status: closed
branch: honeone/wedge-lever
opened: 2026-12-22
closed: 2026-12-29
priority: P1
cost: M
refs: [arm-twos-line-touches-are-read-by-the-touch-analysis-where-pass-five-reads-the-wedges, unsourced-levers-await-a-source]
---


Found by the review of PR 9748 (branch `honeone/arm-two-reads-the-wedges`),
in its class check of the false interference that branch's arm 2
reading showed on a short wall.

## What

Tier 3′'s own-solid line readings take every sheet's side at the edge's
length: pass 4 (`census.rs` `edge_in_own_face` → `edge_in_face_sides`,
its wall sides on `pm_census_ef_wall_side` levered at `Wedge::arm`, and
`strictly_inside`) and pass 5 (`ee_overlap_sides` → `ee_wedges` →
`line_wedges`, `strictly_inside` levered at `Wedge::length`). A planar
wall that runs shorter than its edge is read past its own end, where it
may already have met the other material, so a touch the geometry leaves
in band can decide. PR 9748 guards arm 2 against this
(`census::wedges_answer_alone`: the wedge reading answers only where no
sheet runs shorter than the edge); passes 4 and 5 are unguarded.

Probed on PR 9748's head, the bodies merged into one solid
(`Body::merge_all_solids`) and each site read directly at its cell's
middle (ε = 1e-9, K = 10, `Tol::witness()`; fixtures in
`census::edge_in_face_agreement`):

- Pass 4, `plate_on_floor(strip, −12ε)` (a 2 cm strip plate resting
  exactly on its `y = 0` edge, its bottom lifted 12ε per metre, its far
  edge 0.24ε off the floor): `FaceThroughEdgeWedge { edge: 15v1, face:
  1v1, witness: (0.5, 0.02, 2.4e-10) }`, an exact rest read as a decided
  interference. Same with the bottom dipped (`+12ε`):
  `FaceThroughEdgeWedge` at the resting edge `(0.5, 0.0, 0.0)`, for a
  true dip of 0.24ε; on the spike `slab_and_spike_apart((2,1),
  (2.02, 1+0.12ε), (2,2))` at `(2.0, 2.02, 1.00000000012)`; and on
  `slab_and_spike_apart((4,1), (4+0.12ε, 0.98), (4.5,1.2))` at
  `(2.0, 4.00000000012, 0.98)`.
- Pass 5, `slab_and_spike_apart((4,1), (4−0.12ε, 0.98), (4.5,1.2))`
  (a spike on the slab's corner edge whose 2 cm wall's far end stands
  0.12ε inside the slab's side): `CoincidentWedgesOverlap { edges: [7v1,
  16v1], witness: (2.0, 4.0, 1.0) }`, a decided overlap for a 0.12ε dip.

Through the census these readings run only on a backed cell or a
certified overlap, so a body reaches them with its contacts recorded.

## Owed

The same question as arm 2's fallback: at what lever a planar wall's
side is read near tangency. RESTFRONT's open `[ev]` PR 9727 asks Ev how
planes part there (a measure over the narrower face's run). Until it is
answered, the conservative course is arm 2's: read a wall by the wedge
reading only where it runs at least the edge's length, and otherwise
fall to the touch analysis (`touch_reading`) or refuse in band. Pin the
bodies above.

## Read 2026-12-26 (nothing run)

Are the two passes still unguarded? Yes. `edge_in_face_sides` reads each wall at `Lever::unsourced(w.arm)`, the edge's length, and asks `strictly_inside`, with no question about how far the wall runs. `ee_overlap_sides` goes to `line_wedges` the same way. `wedges_answer_alone` is asked in arm 2's touch reading only.

How far each could take arm 2's course:
- **Pass 4 can.** `edge_in_face_sides` has `body` and `geo`, already ends in `touch_reading` where the sides do not decide, and pass 4 reaches it only for edges whose walls are not curved. Its other caller is arm 2's, behind the guard. Asking `wedges_answer_alone` in `edge_in_face_finding`, before that call, is a local change.
- **Pass 5 needs more.** `ee_overlap_sides` and `ee_wedges` take no `Geo`, are bounded by `T: Decide` alone where `wedges_answer_alone` needs `ScalarLanes`, and have no touch analysis to fall to: their readings end as an overlap, disjoint, or `CoincidentWedgesOverlapUndecided`. So its conservative course is the undecided finding, unless arm 2's coincident-edge reading is brought in.

Passes over a curved face no longer go through this lever for the walls: `wall_beside` levers at the lesser run of the wall and the face. `strictly_inside` is still asked before it there.

## 2026-12-29: no longer waiting on an answer

Ev answered PR 9727 on 2026-12-22 (yes to both), so the measure over the
narrower face's run is settled, and the conservative course under "Owed" is not
needed. One unit takes this row with
`line-wedges-lever-their-signs-by-the-edges-length`.

## Closed

Both passes read a planar sheet at its own run. The bodies above are pinned in
`census::edge_in_face_agreement::passes_four_and_five_find_no_overlap_past_a_short_sheets_end`:
none is read as an overlap, and a block whose sheet is as long as its edge and
dips 12 ε still is.
