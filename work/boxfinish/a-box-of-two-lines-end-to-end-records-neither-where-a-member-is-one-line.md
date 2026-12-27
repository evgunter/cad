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
each: 354 of 47,781 readings at `Interval` and 272 of 80,613 at `Sym<Interval>`,
all of this kind. Main before that PR had 1,384 and 2,113, of six kinds.

The box that answers `Ends` is true of every member as a claim (nothing but the
ends can be a meeting), so refusing it where the question is open would give up
answers. The record is what has to say one thing: that the two are one line, end
to end, is of use only to a reader of the pose, and could be left off the record
where no run is at stake, or be asked by a question of its own.

## Done when

The box of the least pair records what its members do or is left to a split, by
a row, and no box that answers today is refused for it.
