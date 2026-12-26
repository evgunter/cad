---
id: a-wide-loops-chart-read-can-jump-a-period
kind: issue
title: A wide loop's points can be read a whole turn apart when two boundaries are ordered
status: open
opened: 2026-12-26
---

`chart_read` (`crates/topo/src/shell.rs`) unwraps a loop's angle by taking each
point a short step from the one before it, which needs neighbouring points to be
close. `half_edge_points` samples each edge from its own start to its own end,
and not the way that the loop walks it. Where a loop walks an arc backwards, the
run jumps the arc's whole width at both its ends. An arc more than half a turn
wide is then taken the short way round, and the points after it are read a whole
turn off.

The mean radii that `is_inner_of_concentric_pair` compares are wrong then. Asked
which outline of a round wall is round the other, on a bar whose section is a
disc with a flat, it answered wrongly at 17 of 18 openings with a wall of 200 to 340
degrees, and rightly at 180 and below. No opening asks it that question
(`a_round_wall_past_half_way_round_opens`,
`crates/sweep/tests/shell_openings_beside_risen_walls.rs`).

It is still asked which side of a chart's slit encloses the other
(`canonicalize_chart`, a slit loop). A round wall more than half a turn wide with
a hole and a slit to it would reach that. No body that does has been tried.

**The fix**: sample each edge the way that the half-edge walks it. The other
weakness stays: the mean is over samples, eight to an edge, so an outline cut
into more edges on one side is read off its middle.
