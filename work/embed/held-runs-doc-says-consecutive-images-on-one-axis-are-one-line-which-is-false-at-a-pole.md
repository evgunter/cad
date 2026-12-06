---
id: held-runs-doc-says-consecutive-images-on-one-axis-are-one-line-which-is-false-at-a-pole
kind: issue
title: HeldRun's doc says two consecutive images holding one axis meet only on one line, which is false at a pole or an apex, where two meridians meet
status: closed
closed: 2026-12-06
pr: 8362
opened: 2026-12-01
priority: P3
cost: E
parent: the-lift-states-one-held-line-breaks-its-runs-and-gives-a-joint-whole
---


## Finding

Read, not measured: from the two designers who weighed EMBED's row
`a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it`
(2026-12-01, `[ev]` PR 7991). Filed by the EMBED orchestrator.

`HeldRun` (`crates/topo/src/pcurves/lift.rs`) is a maximal run of a
loop's consecutive chart images that hold one axis fixed, which
`Lift::runs` reads as one side. Its doc says two consecutive images
holding one axis meet only on one line. At a joint on the chart's
singular set that is false: two meridians meeting at a sphere's pole or
a cone's apex both hold `u`, at two different values, and are two
lines. Both designers add a second case: two rows that run opposite
ways along one line.

Whether `Lift::runs` itself joined such a pair, or only its doc said so,
was checked on 2026-12-05: the code joined them (below), so a reader of
runs got one side where there were two.

## What a fix needs

Read `Lift::runs` at a pole joint (a sphere face of two meridians and a
parallel) and say what it returns. A run breaks at a joint on the
singular set and where the direction along the line reverses; the doc
says so, and the code does if it does not already. PR 7991's design
leans on runs for the embedding certificate, so this is read before
that unit is briefed.

## 2026-12-06: measured, then fixed (`embed/joint-lift`)

The code did join them, not only the doc: `Lift::runs` grouped by axis
alone (the joint-probes lane read one run on axis U across a pole, and
one across two rows running opposite ways). `runs` now reads each
joint's kind (`Lift::joint`, `JointKind`) and goes on only across one
`InRun`: one axis, both ways shown alike, off the singular set
(`Lift::singular_joints`, decided at the caller's band). `HeldRun`'s doc
says so. Caught by `topo` `pcurves::joint_kind_rows::two_meridians_meeting_at_a_pole_are_two_runs`
(a meridian straight through the pole onto the twin sheet, one way, is
two runs; red with the singular break removed),
`two_rows_running_opposite_ways_are_two_runs` (red with the reversal
break removed), `a_loop_that_winds_joins_no_run_at_its_closure`, and
`sweep` `the_lift_reads_one_held_line::the_octants_meridians_are_two_runs_at_its_pole`
at both scalars.
