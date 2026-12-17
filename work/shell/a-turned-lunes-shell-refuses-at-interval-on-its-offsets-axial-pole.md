---
id: a-turned-lunes-shell-refuses-at-interval-on-its-offsets-axial-pole
kind: issue
title: A turned two-arc lune's shell refuses at Interval on its offset's axial pole, where f64 hollows it
status: open
opened: 2026-12-01
priority: P2
cost: M
---


## Finding

From EMBED's lane `embed/stuck-typing` (2026-12-01), asking the two-arc
lune's hollow at `Interval` once its cavity certificate stopped
refusing it (`work/embed/a-lunes-cavity-refuses-its-shell-at-interval.md`).

The two-arc lune of
`crates/sweep/tests/self_intersection_proves_injectivity.rs`
(`two_arc_lune(0.0, None)`), turned about `(1, 1, 1)` by 1.0 and then
hollowed by 0.05:

- at `f64`, `topo::shell` hollows it and the hollow holds
  (`a_two_arc_lune_turned_then_hollowed_holds`);
- at `Interval`, the same lune turned by the same motion (stated at
  `f64` and lifted, the suite's `moved`) is refused by `topo::shell`
  before any certificate is asked:
  `ShellError::Face { face: 1v1, error: Escalated { source:
  Indeterminate { margin: Enclosure { lo: 0.0, hi: inf }, band: { zero:
  1e-9, escalate: 1e-8 }, predicate: "offset_axial_pole" } } }`.

The lune as built (not turned) hollows at `Interval` and holds in four
placements moved AFTER it is hollowed
(`a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement`), so
the refusal is of the offset of a face whose frame is an enclosure, not
of the lune.

## What it costs

A valid body one door refuses at a certifying scalar, in a pose the
point scalar hollows. Not measured: which face `1v1` is (a cap or a
sphere half), whether the margin's upper end is unbounded for every
turned frame or for this axis, and whether any other turned revolved
body shells at `Interval`. The cause is the payload above, not a trace.

## Evidence

`a_two_arc_lune_turned_then_hollowed_holds` pins the refusal at this
exit by its predicate's name, and is red the day the twin hollows.

## 2026-12-06: a second witness, as built (EMBEDCHART, `embedchart/shallow-seam-vertex`)

The nearly domed vessel (`shell_operands::nearly_domed_vessel(0.5, 0.6,
gap)`, and its off-grid twin at `(0.55, 0.66)`), at gaps 1e-12, 5e-10
and 2e-8, is refused by `topo::shell` at `t = 0.05` at `Interval`, AS
BUILT (not turned):
`Face { face: 2v1 (the sphere), error: Escalated { Indeterminate {
Enclosure [0, inf], band (1e-9, 1e-8), predicate: "offset_axial_pole" } } }`.
At `f64` it hollows and its hollow is embedded in five poses. Pinned in
`a_shallow_dome_holds_at_its_circle::a_shallow_dome_holds_along_its_circle_at_interval`,
which asks to be completed with the hollow the day it builds. So the
predicate refuses an unposed sphere too: the frame being an enclosure
is not the whole of it.
