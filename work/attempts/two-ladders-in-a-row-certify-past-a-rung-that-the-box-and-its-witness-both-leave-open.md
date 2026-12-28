---
id: two-ladders-in-a-row-certify-past-a-rung-that-the-box-and-its-witness-both-leave-open
kind: issue
title: A reader that climbs a second agreeing ladder where the first is undecided certifies a box over a member that decides the first, where the box and its witness leave the same rung open
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-27
---



Found by the second review of PR 11053 (2026-12-25).

`geom_core::ladder::climb_agreeing` leaves itself undecided over a box where a
rung it kept may be decided at some member, and names a rung open on no margin
on the record. Where the witness, a point, leaves the same rung open with no
rung answering, it leaves the same name. The two records agree, so nothing
splits the leaf. A caller that then goes on to another ladder answers by that
one, and the leaf certifies over a member that decides the first ladder
otherwise.

**Witness**, at the ladder's own door:
`geom-core` `agreeing_ladder_members_fuzz::a_ladder_open_in_the_box_and_its_witness_is_certified_past`,
which asserts that it certifies. Of 100,000 drawn rows of two or three ladders,
30,385 boxes certified and 28 of them held a member read otherwise. Main has the
same shape, far more often. **It was not seen on a body.**

The callers of `climb_agreeing` that go on past an undecided one, by reading:

- `topo` `stands::ladder_agreeing` climbs up to three, one for each kind of
  cell. Check 10 reads it through `witness_insides_everywhere`.
- check 10 itself goes on to the next shell past `EveryInside::Unread`.
- `boolean/join.rs`'s `seam_germ_side` answers `None` where its ladder is
  undecided, and the loop is left to the witness ladder.
- `boolean/sectors.rs`'s `leaves_a_rim` does the same, and the bound reads its
  departure.
- `boolean/reduce.rs`'s `off_the_rim` does the same, and the edge is left to
  its caller's next reading.

**Why the name is not simply left out at the witness.** The leaf would then
differ from it at every width, also where the rung is on a limit at every
member, and no box beside such a rung would certify.

What it needs is that a member's reading of the first ladder is shown to be the
witness's: the caller asks one question over all its ladders and refuses where
an earlier one is open, or the ladder tells a limit that holds at every member
from one that a member may leave.

## Closed 2026-12-27

The drive splits a leaf that leaves a candidate unread whatever its witness
leaves (`editor_core::drive::open_question`), so the name that the ladder leaves
is the cue. The fuzz holds a copy of the driver's rule: `in_a_row` counts no box
certified falsely, and `a_ladder_open_in_the_box_and_its_witness_splits_the_leaf`
holds the pose above. The cost is the one that this row foresaw: beside a rung on
a limit at every member no box certifies, and the witness refuses the drive
(`work/boxfinish/a-search-that-runs-out-costs-the-certificate-of-every-leaf-that-asks-it.md`).

## Read 2026-12-26 (nothing run)

Three callers of `climb_agreeing` that the list does not name do not answer past
an undecided ladder in their own body: `loop_side.rs`'s
`inside_at_every_vertex` hands on `EveryVertex::Undecided`,
`link/second_order.rs`'s polygon side returns its `unread` error, and
`chord_join.rs`'s `read_paths_from` turns the reading into an escalation through
`settle_frames`. What their own callers do next was not read.
`seam_germ_side` and `leaves_a_rim` still answer `Ok(None)` on
`Climb::Undecided`, as the row says.

**`off_the_rim`, looked at (2026-12-25, BOXFINISH).** It keeps the shape. Its two
rungs are an edge's two faces, each glued to meet the other body's face at its rim
alone, and each says which ends of the edge are on that rim. Exactly they say one
thing. With ε they need not, since beside a rim the two carriers part to second
order: a legal vertex can be on one rim and `√ε` off the other. So one face that
decides does not speak for one left open, and `climb_agreeing`'s rule is the right
one there. Counted at every edge that it reads in two corpora at `f64` (3,064
operations) and in 28 unions over boxes: 1,338 reads had two rims, all decided and
none two that differ. Most of them were seams, whose one face was asked twice, so
they show nothing of two faces. Over cut elbows 738 reads were of two different
faces, and none differed; no finished body was among them. So a pair of faces that
differ is not ruled out by a count, only allowed for by the rule.
