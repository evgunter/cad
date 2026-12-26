---
id: a-cut-level-with-a-pockets-floor-takes-the-mouths-arc-for-the-section-the-other-way-round
kind: issue
title: A round wall with no seam, cut level with its one pocket's floor or roof, refuses: the mouth's own arc stands in for a section that runs the other way round the wall
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-25
pr: 10929
branch: boxfinish/a-second-cuts-ties-are-ties
---


Found by the review of PR 10682 (M1), at eps 1e-9 and `f64`, on its head
e0c292b897 and on main alike.

**Pose.** `topo::test_support::seamless_drum` of radius 1 and height 2, less
one box pocket through its wall, cut by the level plane of the pocket's floor
or of its roof, either way up. All 12 of the review's draws refuse:
`Finish/UnplacedHole` at the floor, `Join/Euler/FaceHasRings` or
`Finish/Euler/DescriptionUncertified` at the roof
(`probe/reviews/10682/` on `review/second-cut-ties`, never merge: `mouth` 3, 4
and 6, `floor` and `roof`). With two pockets, or a wall with a seam, the same
cuts answer.

**What happens.** The pocket's mouth has an arc lying in the cut. Its two ends
are the wall's only crossings, so the join mints one chord and lets the arc
stand in for the other. `between_edge_is_section`
(`crates/topo/src/chord_join.rs`) lets it, because it asks whether the edge
lies in the plane and not whether it is the arc being joined. The section on the
wall runs the other way round, from one end of the mouth's arc to the other.

**What does not cure it:** reading which piece holds the outer loop where one
chord is minted. **What does**, tried by the review on those 12 and not against
the suites: never letting an arc in the plane stand in. Both halves then
stand at rest.

**The question a stand-in owes:** is this edge the arc that the pairing named?

**Maybe the same, not looked at:** three combs cut at their base, and drum 4 at
a pocket's floor.

**Done** when the 12 answer, both halves at rest and summing to the whole.

## Closed by PR 10929

The join asks the row's question: an arc in the plane stands in for the chord
only where it leaves its crossing the way the pairing's section does
(`edge_is_paired_section`, `crates/topo/src/chord_join.rs`). The 12 answer, and so do
the three combs and drum 4, each both ways up. An arc cannot simply never stand
in: a plane through the edge two walls meet in has that edge for its section.
