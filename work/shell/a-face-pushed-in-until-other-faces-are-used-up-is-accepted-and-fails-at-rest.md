---
id: a-face-pushed-in-until-other-faces-are-used-up-is-accepted-and-fails-at-rest
kind: issue
title: A face pushed in until other faces are used up is accepted, and the body then fails at rest
status: open
opened: 2026-12-29
priority: P2
---

Found by a random search for PR 12060 (`f64`, ε = 1e-9): two of some 170 moves
of the walls of a notch in a joint of two rods.

The joint is `sweep::test_support::rod_joint::RodJoint { radius: 0.3, tilt: 1.0,
lift: 0.45 }`, less all of it both over `y = 0.836923142708838` and under
`z = -0.47035850770771503` (`cut_notch`): 12 faces. Its `y` wall is moved by
-0.8102902851998806 (or -0.8215515922755003) with `topo::replace_faces_offset`.

- The move is accepted.
- The body then fails the at-rest check with one finding,
  `CycleOffFaceSide { face, at, other }`, so no wrong body passes as finished.
- The same notch cut at the new height has 9 faces: the move uses three up,
  which the door does not take out.

A caller is told of a cycle on the wrong side of a face, and not that the push
is too long. The other pushes of the search that used an edge up refused by
name, `ReanchorCollapse` or `MovedEdgesMeet`.

**Not looked into**: whether main accepts it too, which way the cycle leaves its
face, and whether any body so made passes the at-rest check.
