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

## The pair walk's feet: the argument and the draw (2026-12-29)

Read on main at 831cb8dc2bc, and nothing of it built. `near_runs` (`curve_pair/walk.rs`) halves a span's pieces
about a point until each is shown clear (`FootClear` positive) or is short enough to stop (`FootPiece` not
past), and hands on the runs of kept pieces. A piece that is not decided is halved or kept, and never dropped. It
has three users, which rest on different things.

1. **The seeds of feet** (`feet`, `polished_feet`), which is the lofts' path, rest on nothing undecided. No
   seed: every piece was decided clear, so at every member. On: read at the foot by its own gap and its place on
   the span, whichever seed led there. Off: shown by the carrier's own walk over all of it (`on_carrier`),
   whatever the seed. Which of several feet is taken, a member may do otherwise, and the pair walk that comes after
   settles every pair of pieces by itself. **This last step is the one to doubt**: show at the site that no
   foot's answer returns before that walk (an end that is a meeting, a budget spent).
2. **Whether a part leaves its cut** (`leaves`): "leaves" rests on a piece decided clear, "stays" on every
   ceiling being short, and the rest escalates by names of its own.
3. **Where a part comes back to its cut** (`returns`): a member may decide here. Each run gives one answer,
   and the run at the cut is left out. A kept piece that a member shows clear parts one run in two. A straddling
   `FootPiece` does the reverse, since a member may stop where the box cuts on.

**The form** that was agreed: `near_runs` records neither, and hands on beside its runs the first reading that a member may
decide. `returns` puts it on the record, and the other two pass it by, each saying why at its site. The rule is that of
`Answering::first_over` (PR 12218): over the whole run, a reading that some member may decide is what
stays, wherever it came, and one that is terminal at every member goes. Take it from there.

**The ring reader first.** `ring_path::meet_refused` turns a `Touch` and an `Unread` into "this path says
nothing", and an `Unread` need leave no escalation (the walk's budget, a foot that nothing admits). Lost to the
width of a box, such a refusal has to leave a name (as `Unsettled::lost_over_a_box` does in PR 12205), and one that
every member shares leaves nothing. It was a guess that this is why the two boxes of
`a-rod-crossed-by-a-pin-certifies-over-no-box-for-the-pair-walks-foot-readings` said what no member does. They no longer
show, so it is not tested.

**The draw.**

- *Pairs*: a spline with a line, a circle and a spline, a few with a spiric, set where the answer turns: an end 0
  to 12 ε off the other curve; a hairpin that passes the point twice, 8 to 12 ε apart above all; a cut spline
  that comes back to its cut. Boxes of ±1e-3 ε to ±1e3 ε, 25 members each, at three ε. Of the boxes with nothing
  open, none may have a member that differs. A member that refuses differs, the walk's budget included, and so
  does a box that refuses where its members answer. **What goes out is compared too**: the number of
  meetings, and each member's place inside the box's `Members` (PR 12166).
- *The rod and pin*: that row's 500 boxes. The harness is `chord_join/agreeing_paths_rows.rs` at 2b2a5cb05e3;
  `IslandReading`'s two fields are one now, `wall: RingWall::of(&surface).unwrap().into_owned()`.
- *The lofts*: the four documents above. The two names have to be gone and `Carrier` unchanged. The lofts certify
  nothing until `Carrier` is gone too.
- *Mutants*: `returns` leaves nothing; the seeds leave everything; the name in `meet_refused` is out.

**Beside it**: PR 12220 takes the readings that `meet` decided off its record and leaves each undecided one. It
edits `return_in`, `return_steps` and `return_records`, next to `returns`, and none of the three users above.
Merge it in when it lands.
