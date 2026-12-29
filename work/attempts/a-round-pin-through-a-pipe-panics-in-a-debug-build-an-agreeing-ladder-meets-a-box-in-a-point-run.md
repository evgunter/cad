---
id: a-round-pin-through-a-pipe-panics-in-a-debug-build-an-agreeing-ladder-meets-a-box-in-a-point-run
kind: issue
title: A round pin through a pipe panics in a debug build: an agreeing ladder's point run holds a reading over a box
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: M
---


## Measured

On main `9e4c0fc6a0e`, the ci profile (debug assertions on), `f64`, the default
ε: a pipe made as one full revolve (radius 1, height 2, bore 0.55) less a round
pin of radius 0.05 or 0.2 through both its sides, the revolve's seam 60 degrees
from the hole. The subtract panics at `crates/geom-core/src/ladder.rs:957`:

> a point ladder's rung left a reading over a box (climb_agreeing says what T
> owes)

It is not PR 11206's: main was built with nothing but the test file added. The
same cuts ran before the assertion was there.

## Where

`boolean::join::ring_run_turn` → `path_island_winding_closed_by` →
`IslandReading::winding` → `read_paths_from` (`crates/topo/src/chord_join.rs`),
which climbs the paths from every outer-loop point with `climb_agreeing::<f64>`.
The pin's edges on the wall are splines, and a path is read across a spline by
`geom_brep::curve_pair::meet`, which by its reading decides over boxes of its own
in a point run (that it is this reader was read off the code, not traced).
`climb_agreeing`'s doc names two such readers and says that no agreeing ladder
reads them; this one does.

In a build without debug assertions the ladder goes on: at a point scalar it
answers past any kept reading whose margin is not poisoned. Not measured.

## Rows that show it

`crates/sweep/tests/a_wall_drilled_through_its_seam.rs` (PR 11206):
`a_pipe_is_cross_drilled_alike_wherever_its_seam_stands` and
`a_cup_a_cone_and_a_rod_are_cross_drilled_alike`.

## Done when

Those two rows pass with debug assertions on, and `climb_agreeing`'s doc says
what a point run owes a reader that decides over boxes of its own.

## Cured, 2026-12-26

**The assertion was wrong and not the bodies.** `k_stats::straddle` joins two
bounds of one number, and at a point scalar its margin reads as an enclosure over
a box. It cannot be told apart there, since the door knows no scalar, and some
callers hand it the two ends of a true box. So the assertion looks only at
readings in band throughout a box now, which `straddle` never leaves, and still
refuses a point ladder over enclosures that has one.

**Without the assertion the bodies were right**, on main at 816dc7d28a3, against
the orchestrator's quadrature within 2e-7: a pipe less a pin of 0.05, 0.2 and
0.3, 4.375449144, 4.268363199 and 4.122445004; a cup 4.553462732; a cone
4.551244730; a rod 6.033120895, each at every seam. BOXFINISH had 18 of 18
operations on a rod at the closed form.

The row is `ladder::agreeing_rows::a_rung_open_between_two_bounds_of_a_number_is_passed_at_a_point`
in `geom-core`'s fast set, and the scenes are `sweep`'s
`a_wall_drilled_through_its_seam` and eleven more of its slow set.

*Not here*: the same caller, `IslandReading::read_paths_from`, over a box of
parameters against its members. It follows on its own.
