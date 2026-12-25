---
id: an-island-windings-ladder-panics-at-f64-where-a-rung-reads-over-a-box
kind: issue
title: A rod drilled across by a round pin panics at f64: the island winding's agreeing ladder holds a rung that reads over a box, which its debug assertion refuses
status: open
opened: 2026-12-25
priority: P1
cost: M
---

`topo::subtract` of a round pin from a rod, both turned bodies, the pin of radius
0.3 square across the rod of radius 1, its top `10⁻⁶` to `0.1` under the rod's
cap. In a build with debug assertions it panics at `f64`:

    crates/geom-core/src/ladder.rs:957
    a point ladder's rung left a reading over a box (climb_agreeing says what T owes)

**Since PR 11053.** Main `6c9c520db83` panics on all four poses; main
`9604c3f0a56`, before it, builds them. They are the `drill` poses of
`probes/review-half-ball/half_ball_probe.rs` on `review/half-ball` (f32cb91c781):
`CASE=drill OUT=/tmp/o.txt half_ball_probe six_ops --nocapture`, with `LOUD=1` for
the message.

**The way there**, from a backtrace: `bool_connect`, `RoleLane::resolve`,
`ring_run_turn`, `path_island_winding_closed_by`, `IslandReading::read_paths_from`
(`crates/topo/src/chord_join.rs`), `climb_agreeing::<f64, …>`.

`climb_agreeing` answers past a kept rung at a point, since a point has no other
members, and its doc says that no agreeing ladder reads a search which decides over
boxes of its own in a point run. A path of this ladder does: the pin's cut of the
rod's wall is a spline, whose searches do. Which rung, and which search, was not
traced, nor what a build without debug assertions answers.

**Closes when** the four poses build in a build with debug assertions, with what a
rung read over a box owes at a point said at the ladder, and a row holds a rod
drilled by a turned pin.
