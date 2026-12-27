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

**The rule exists already** at the reader door: several attempts at one question leave one opening, final only
where every attempt is (`read_in_turn_with`, `Wanting::rests`). To see first is whether the two callers can hand
that door their two attempts, so that no rule about positions stands beside it.

**To count before a cure:** how often the reading behind may be decided by a smaller box and yet settles
nothing. Such a leaf is refused at once today, and would be split to the budget.

**Closes when** a leaf is refused for a test and the reading behind it only where both are final, at each such
site, with a row.
