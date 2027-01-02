---
id: a-sliver-asked-first-refuses-a-leaf-that-the-reading-behind-it-would-settle
kind: issue
title: A test that is a sliver refuses a leaf whole, though the reading behind it is one that a smaller box may settle
status: open
opened: 2026-12-27
priority: P2
cost: M
---

A test that shows nothing leaves a reading behind it to answer. The two are two ways to one answer, so what
they leave open is final only where both are. The record does not say so. The test's opening stands first, and
the drive goes by the first opening of a node (`editor_core::drive`): where that is a sliver, the leaf is
refused whole, though a smaller box may settle the reading behind it. The test then leaves nothing there.

**Drawn, for the clearance of `geom_brep::curve_face`** (`pose::past_a_clearance`; PR 11656 put it ahead of the
arm). Of 60,000 conics against a sphere, a wall, a cone and a torus over a box of a plain `Interval`, 1,150
boxes have a sliver of `EdgeFacePose::Clearance` first, which was also asked first. Bisected past it to depth 5,
33 certify in part, each piece with the answer and the verdicts of three of its `f64` members. In 32 of the 33 a
reading that a smaller box may decide stands behind the clearance. The slivers of other kinds that were asked
first are about 4,800 boxes, and none certifies any part.

The order before PR 11656 had the opposite fault: a clearance that a split settles stood behind the arm's
sliver. So neither order is the rule.

**By reading only:** `geom_core::k_stats::read_behind`, through which the Boolean's separating test keeps its
place (`topo::separating::NotShownApart::read`). No scene is known. It is no worse than before PR 11247, where the
test always stood first.

**What the rule buys and costs.** On the same 60,000 conics, each box bisected to depth 6 and refused only where
every opening is a sliver:

| the sliver first on the record | boxes | refused at once, as today | split, and some certifies | split, slivers before depth 6 | split to depth 6, nothing certifies |
|---|---|---|---|---|---|
| `EdgeFacePose::Clearance` | 1,150 | 824 | 33 | 91 | 202 |
| `WindowRead::Gap` | 213 | 10 | 70 | 7 | 126 |
| any other kind | 4,660 | 3,609 | 0 | 200 | 851 |

The clearance's 326 split boxes end in 8,239 leaves, and the gap's 203 in 8,999. So the rule belongs at the doors
that hold a test and the reading behind it, and not in the drive: for every other sliver it buys nothing. **It is
*not yet* built on that count**: 103 boxes gain, 328 spend the budget for nothing, and no document is known.

**The form, by reading.** The rule exists at the reader door: several attempts at one question leave one opening,
final only where every attempt is. `read_in_turn_with` does not fit: it runs each attempt in a frame of its own and
drops an ended one's record, and a pair read whole records in the open frame, so that a reading that two pairs share
is left once. `Wanting` does: `read_behind` would leave the test's opening where it stands, final only where the test
and all that the run left open are, and `past_a_clearance` would call it. No rule about positions stands beside that.

**`cross`'s windows need a step more.** Their gaps to the span are read by `finish`, after what the walk went
without and apart from it, so the two are in no one door's hands. How they come to be is not worked out.

**Closes when** a leaf is refused for a test and the reading behind it only where both are final, at each such
site, with a row.
