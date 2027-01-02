---
id: a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe
kind: issue
title: A shallow corner known to a box refuses where its own root is not decided near it, though the lobe between is within the zero
status: open
opened: 2026-12-26
priority: P2
cost: H
---

Over a box, the plane reader reads a root beside a corner that two spans share by its
distance from the corner. Where that is neither within the escalation at every member nor
past it at every member, the pair refuses at `MeetRead::PairGap`
(`crates/geom-brep/src/curve_pair/pose.rs`, "A root at a found meeting"). What still
refuses so is shallow: legs near a tangent, or a corner drawn off its arc. With boxes of
1e-3 ε and less, no corner at an ordinary angle is among them.

**The depth argument.** Where the corner is within ε of both curves, and nearer to one
root than to the other, the distance between the curves only falls from the corner to that
root. So the lobe between is no deeper than the corner is off the curves, at every member,
however far along the root is. `seg` settles a corner so in `end_in_stretch`, and its doc
has the proof (`crates/profile/src/seg.rs`).

Two forms were measured, and neither is built: 3,000 corners drawn a tolerance, each over
17 boxes (none; 2 ulp, 1e-3 ε, 0.1 ε and ε, on every coordinate, or on the corner, the
centre or the far end alone). They were measured with a line's root read from the corner
too, a reading that has since been taken out, and forms 1 and 2 with two circles' as well.
Without it row 0 is higher where every coordinate is boxed: 151, 231 and 295 by 1e-3 ε,
and 0, 7 and 188 by 2 ulp, before the spans of a refused pair are read.

| | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| **left at `PairGap`, `seg` clear, every coordinate boxed by 1e-3 ε** | | | |
| 0. neither form | 83 of 1,695 | 151 of 1,646 | 225 of 1,596 |
| 1. the corner's own root dropped at any distance | 43 | 38 | 40 |
| 2. dropped only where its distance is undecided | 49 | 47 | 53 |
| **the same, by 2 ulp** | | | |
| 0. | 0 of 1,859 | 5 of 1,819 | 156 of 1,641 |
| 1. | 0 | 0 | 16 |
| 2. | 0 | 0 | 16 |
| **newly excused, over all the boxes, that `seg` rejects** | | | |
| 1. | 218 | 355 | 592 |
| 2. | 5 | 4 | 87 |
| **newly excused with a member that crosses past 10 ε from the corner** | | | |
| 1. | 576 | 1,026 | 1,707 |
| 2. | 219 | 472 | 986 |

"Newly" is against the reader that reads no root from the corner, as it does now. The deepest
lobe, over 384 members of each, is 1.12 ε under form 1 and 0.97 ε under form 2. Two spans
that share both ends were not drawn. At `f64` neither form matters: no root is left open.

**Form 1 is out.** It drops roots that are decided apart from the corner, which `seg`
names as crossings.

## The choice

**May a corner over a box be excused where some member crosses past the escalation from
it, if the lobe between is within the zero at every member?** Form 2 needs a yes.

- C5 (`crates/geom-brep/README.md`) says what cannot be told from a meeting: a place
  within the band of its point, a touch, and a crossing of two curves that pass each other
  by no more than they are stored to. A shallow crossing farther off is not among them.
- DESIGN's `[topology.census]` says that near what two cells share "every pair is within
  the band whatever its angle; that neighbourhood is no coincidence, and the census does
  not measure its extent". It does not name a crossing inside that neighbourhood. Read
  that way, form 2 brings C5 into line with it, and is no new decision. That reading is an
  argument and not the clause's words, so whoever takes this up settles it first.

- Profile's pass already takes it so for a crossing that the reader names and certifies
  within the zero of the other curve all the way (`crates/profile/src/meeting.rs`, `read`).

With a yes these change: C5's sentence, the module docs above, the judge
`a_joint_that_the_instance_excuses_has_no_crossing_but_its_own`
(`crates/profile/src/plane_differential.rs`), and the rows of boxed corners off their arc
in `in_one_plane_rows.rs`. The 87 at 1.37e-12 that `seg` rejects want a judgement each.

**Comes forward when** a real profile over a box refuses here.
