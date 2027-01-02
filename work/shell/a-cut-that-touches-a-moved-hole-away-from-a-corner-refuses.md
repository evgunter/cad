---
id: a-cut-that-touches-a-moved-hole-away-from-a-corner-refuses
kind: issue
title: a round wall's seam that only touches a moved hole, crossing it nowhere, refuses to shell
status: open
opened: 2026-12-25
priority: P3
cost: M
---

An offset takes a round wall's straight cuts off and lays them again where it
changes what they meet (`crates/topo/src/cuts.rs`). A cut that runs exactly
tangent to a loop of the moved wall is not laid: it refuses `CutNotLaid`
(`CutTrouble::Touches`), and one that the band cannot tell from a touch refuses
`Escalated`. Pinned by
`shell_pipe_tee::a_seam_that_grazes_the_hole_refuses_with_a_way_out`: a rod of
radius 10 mm less a hole of 6 mm, shelled by 1 mm, its seam at `asin(7/9)` from
the hole's axis.

The solid is an ordinary one, and it has a valid body: the loop gets a corner at
the touch, the cut ends there and starts there again, and the wall still has one
face, or two where the author's cuts part it. Either turn of the seam by more
than the band shells, so the poses that refuse are a set of no width. That is why
it is not P1.

A fix writes the touch as one landing with the line on the face on both sides,
which `landings` can say already, and splits the loop there. What it has to
settle is whether tier 3 reads two edges that touch at a shared corner, their
wedge there of no angle, as apart.
