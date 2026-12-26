---
id: a-cut-that-goes-round-a-seamless-wall-and-crosses-no-hole-refuses-off-its-side
kind: issue
title: A plane that goes right round a wall with no seam and crosses none of its holes refuses, as a cell off its side or an unplaced hole
status: open
opened: 2026-12-25
priority: P3
cost: M
---


Found by the review of PR 10682 (its draws `drum5.8apex`, `drum6.8apex` and
`drum7.8apex`, `probe/reviews/10682/draws.rs` on `review/second-cut-ties`,
never merge), at eps 1e-9 and `f64`, on main alike.

**Pose.** `topo::test_support::seamless_drum` of radius 1 and height 2, no
pocket, cut level at z = 1. Its wall is one face with no seam, the two rims
its loops, so the section on it is a circle that crosses no edge.

**What happens.** No null edge stands on the wall, so nothing divides it, and
the split refuses `Finish(CellOffItsSide)`: the half-space check finds the
wall's far rim on the wrong side. With pockets, a plane that crosses none of
their mouths but cuts their inner walls refuses the same, or
`Finish(UnplacedHole)`, the pocket's own section left with no outline round it
(the three draws, whose planes were worked out again from the generator and
miss every mouth on the wall). No pose tried answers wrongly.

A cut that crosses a rim answers: z = 0.4 at normal (0, 0.6, 1).

**Reach.** No door is known to make such a wall: the sweeps write a seam, the
face merge skips a full turn, and STEP import re-seams a band. Not every
Boolean result was looked at.

**What it needs.** A section loop on which no crossing stands, minted whole, or
a refusal that says so, as a spline wall's does
(`crates/topo/src/splitting/wall_runs.rs`, *Loops no crossing stands on*).

**Done** when the drum cut level at z = 1 answers, or refuses by that name.
