---
id: a-drafted-bars-corner-on-a-ball-is-undecided-at-interval
kind: issue
title: At the interval scalar a drafted bar whose end is a dome is refused as undecided
status: closed
opened: 2026-12-26
closed: 2026-12-27
priority: P3
cost: M
---

A round bar with a shallow dome on its end, a part of a ball about the
bar's axis, drafts to its closed form at `f64` and is refused as
undecided at `Interval` at 1e-9
(`crates/sweep/tests/draft_round_walls.rs`,
`a_bar_meets_a_dome_or_is_undecided_at_interval`, since replaced).

The reading is `OffsetDeriveRead::CornerOnSurface`, whose enclosure is
3.1e-7 wide. The corner is where the bar's seam and the ball's seam meet
the rim. The likely source, not measured, is the root of the new cone
along the ball's seam, a circle: `analytic_root`
(`crates/topo/src/offset_derive.rs`) has a closed form for a plane along
a conic and for a cylinder or a ball along a line, and none for a cone
along a circle. The cone's own ruling and the ball give the same corner
in closed form.

`shell/offset-corner-on-surface-escalates-at-interval-on-an-arc-necked-extrude`
is the same reading in the shell.

**Closed.** The root of a cone along a curve in a plane through its axis is
read in closed form (`meridian_root`, `crates/topo/src/offset_derive.rs`), and
the dome drafts at `Interval`
(`draft_round_walls::a_bar_meets_a_dome_that_holds_at_interval`).
