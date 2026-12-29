---
id: a-cut-or-united-lofts-searches-leave-their-prunes-open-at-f64
kind: issue
title: A cut or united loft's searches leave their prunes open on the f64 record, so no leaf of a drive over it can certify
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Filed by BOXFINISH from its loft survey (`a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does`, which has the harness and
the documents).

**What happens.** Every cut and every union of a loft that was driven leaves escalations on its `f64`
node, though the operation succeeds. A leaf certifies only where it has none, so none can, at any width.

| document | open at `f64` |
|---|---|
| a frustum loft united with a block flush under it | 152 `CompositeRead::PastTheBand`, 16 `CellRead::Excluded` |
| cut level | 4 and 4 |
| cut on a slant | 2 and 4 |
| cut upright | 2 `CellRead::Excluded` |
| united with a block through its side, or that block cut out | 2,492 `SplineRegionRead::Carrier`, 900 `PairWalkRead::{FootClear,FootPiece}`, 8 `CellRead::Excluded` |

**Traced, by site** (2026-12-25, a print at each reading). The two in geom-brep are closed on
`attempts/loft-prunes`; the third is open.

- **`CompositeRead::PastTheBand`** was left by the walk's two halvings, and never by `clear`, as this row
  first said. A halving towards a crossing or an end within the band passes through the band's gap:
  `within_the_band`, which a crossing's lever is read over, in the level and slant cuts, and `near_run`, an
  end's run, in the blocks flush under. Both leave nothing now, decided or not, and neither does `clear`,
  whose middle coefficient can read in the gap. A piece's two ends stay on the record, since they choose the
  road.
- **`CellRead::Excluded`** was left by `spline_implicit/sweep.rs`, `side`: an undecided cell is halved or
  read regular. An undecided cell leaves nothing now, and a shown side stays. A floor cell's reading goes on
  the record only where the certified empty is refused for it.
- **`SplineRegionRead::Carrier`**, `topo`'s `spline_region.rs`, keeps an undecided cell and places its
  children, answering from a foot that a later cell holds (read, not run). Over a box a foot is passed that a
  member decides, so the two may answer by different feet, and callers use the foot's place.

`PairWalkRead`, with 180 `Clear` in the curved loft against a block through its side, is one walk,
`curve_pair/walk.rs`, and `attempts/meet-records-its-answer` has it.

**What was left in the composite, and why.** `Slope` and the bracket's `BracketSide` stay on the record
undecided. In a draw of boxes about where the `f64` answer turns (4,288 boxes, four seeds), 205 boxes answered
with one of those two open and no `PastTheBand`, and a member refused in 80 of them: near a tangency `f64`
closes a shallow crossing by the band, and may refuse, where an enclosure closes it steep. So a box with a
crossing is not certified by this walk yet:
`a-spline-spans-crossing-over-a-box-leaves-its-slope-and-bracket-open`.

**What a leaf over a moving loft does at the sweep**: nothing. The sweep reads an `f64` net alone, and over a
box a plane against a spline wall refuses `NoMarch` before it
(`a-lofts-flat-wall-is-a-spline-so-no-plane-cuts-it-over-a-box`). Its cells' shown sides are on the `f64`
record for the lane that comes.

**Beside** `a-caught-logged-undecided-reading-stays-on-the-node-where-its-question-was-answered`, which
counts the composite walk among the walks that still log theirs. The door is `k_stats::one_sided`.

**Done** when these documents leave nothing open at `f64`. Their boxes then refuse for reasons of their
own, which BOXFINISH holds.

## Measured on the region walk (2026-12-25)

`spline_region::carrier_walk`, over a box since
`a-spline-walls-cells-have-no-size-over-a-box`, at ε 1e-9:

- **A point read in or out carries the walk's prunes**: at `f64`, on two
  walls, 189 and 521 escalations beside `In`, and 114 and 128 beside `Out`.
  Beside `Off` there are at most 5. So a leaf can rest on `Off` alone.
- **The record counts the cells**: of 286 boxes that answered with nothing
  open, 15 had a member with other verdicts, all on a curved rational wall,
  and 2 a member with an escalation. Every member answered as its box.

## The table again (2026-12-29)

At `f64`, ε 1e-9, on main at b43df9b5f53 with PR 11172. The probe is `probe/loft-drives` on the branch
`attempts/probe-loft-table` (e877923dbc7, never to be merged), and its README has the commands.

| document | open at `f64` |
|---|---|
| cut level, upright or on a slant; a block flush under; two copies apart | nothing |
| a frustum loft and a block through its side, united or cut out | 1,136 `SplineRegionRead::Carrier`, 575 `PairWalkRead::FootClear`, 420 `PairWalkRead::FootPiece` |
| a curved loft and the same block, united or cut out | 1,006, 575 and 420 of the same |
| a shelled loft | not measured: it is refused at `f64` |

So `CompositeRead` and `CellRead` leave nothing any more, and **only a block through the side is left**.
No reading is terminal, and each margin is between ε and K·ε.

- **`Carrier` has one asker**, `reduce::spline_ends`, by `contain::curved_interior_placement`,
  `spline_face_placement` and `carrier_walk`. Every one stands beside an `In`: the walks that answer
  `OffCarrier` leave nothing, and none answers `Out`. They are two readings under one name, the floor of a
  cell (668 on the frustum, 590 on the curved loft) and the distance of a cell's middle (468 and 416).
  Leaving out the floors alone would clear none of these nodes.
- **`FootClear` and `FootPiece` have one asker too**, `ring_path::spline_crossings`, by `curve_pair::meet`
  and `walked`, whose `near_runs` reads the feet in `point_walk_within`. It asks for a ring's parity at a
  point, while a ring's run is joined (`join::ring_run_turn`).

Each of the four nodes needs both cured before a leaf over it can certify.
