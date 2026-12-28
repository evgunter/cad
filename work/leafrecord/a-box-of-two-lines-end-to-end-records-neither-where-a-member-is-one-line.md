---
id: a-box-of-two-lines-end-to-end-records-neither-where-a-member-is-one-line
kind: issue
title: Two lines that meet end to end over a box are recorded as neither a run nor one line where some members are one line
status: open
opened: 2026-12-27
priority: P2
---

Two lines that meet end to end, their gap on each line zero, are asked
whether they are one line over both whole spans, and where that is not shown
they are `Stand::Ends`: the ends are the only candidates (`Laid::stand` in
`crates/geom-brep/src/curve_pair/pose.rs`). A box that holds a member of each
kind leaves the question open, and answers `Ends`, `LinesLie` Negative on its
record. Its members that are one line record `LinesLie` Zero and a `Sense`.
The meetings are the same ones, and no member shares a run, so no answer is
false. But a caller that logs `meet` at a node and compares the records
(`RefusalReason::Parted` in `crates/geom-core/src/ladder.rs`) refuses such a
leaf, and never splits it.

**The least pair** (measured, `Interval`, ε 1e-9, K 10): from (−1, 0) to the
origin, and from the origin to (1, y), y over the box from 0 to 1.5 ε. The box
and the member at 1.5 ε record Negative, and the members at 0 and 0.75 ε record
Zero and `Sense` Positive. With y to 0.9 ε all agree.

**How often.** The hunt of PR 11827's review
(`probe/briefs/11827/rv_hunt.rs.txt` on `boxfinish/an-on-carrier-gap-over-a-box`),
two seeds, six settings of ε and K, closed boxes of no run against nine members
each, with main of 2026-12-27 merged: 596 of 58,410 readings at `Interval` and
286 of 88,103 at `Sym<Interval>`, all of this kind. Main had 3,275 of 57,799
and 2,236 of 87,225, of six kinds.

Six more at `Sym<Interval>`, all of one drawn pair, go the other way: the box
records one line and three members at `f64` record Negative. Main has the same
six, as meetings that differ. It is the
members' rounding, and no false box. The far end of the 4 mm edge is read off the
line of an edge of about 6e-9 m, so an ulp of the shared corner, 3.6e-15 m at
20 m out, moves it by up to 2.7 ε. In exact arithmetic the three members stand
0.72, 0.78 and 0.74 ε off, one line as the box says; at the corner as `f64`
stores it, 1.34, 1.60 and 1.14 ε.

The box that answers `Ends` is true of every member as a claim (nothing but the
ends can be a meeting), so refusing it where the question is open would give up
answers. The record is what has to say one thing: that the two are one line, end
to end, is of use only to a reader of the pose, and could be left off the record
where no run is at stake, or be asked by a question of its own.

## No document found that meets it (2026-12-27)

Driven on dbc66e7f8f7 and 1737161dc4e at ε 1e-9, 8 or 16 leaves. None refuses a leaf as parted.

- Two blocks end to end, unioned, and the union cut across: the joint moving along the line by ±1e-8, 1e-6 and 1e-3
  certifies in one leaf.
- The second block's side tilting or stepping off the first's line by the same amounts, this row's own pose: out of
  leaves, a sliver (`PlaneEqRead::Parallel`, `PlaneEqRead::Offset`) or a flip at `bool_glue_pairs`. The boolean
  compares the two faces' planes before the edges.
- A slab sliding past another's corner, from 0.5, 1e-3 and 1e-6 m short of it, and cut across: certifies short of the
  touch, and is out of leaves or flips across it.
- A sketch with a vertex on a straight side is refused by the profile (`JunctionTurnWithinTolerance`).

By reading, `topo`'s census and its check 9 ask `curve_pair::meet` off the log. The callers that log it are
`splitting/section_loops.rs` `edges_clear`, `boolean/overlap.rs` `touches`, `face_boundary.rs`, `sweep`'s
`loft/stacking.rs` and the profile's `meeting.rs`. No document was aimed at each.

## Done when

The box of the least pair records what its members do or is left to a split, by
a row, and no box that answers today is refused for it.
