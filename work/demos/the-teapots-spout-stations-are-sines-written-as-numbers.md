---
id: the-teapots-spout-stations-are-sines-written-as-numbers
kind: unit
title: The teapot writes its spout's stations as computed sines and hand-builds its path steps
status: closed
opened: 2026-12-26
closed: 2026-12-26
pr: 11611
priority: P2
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). In `demos/tour/src/teapot.rs`:

- `spout_stations` writes each station's sine and cosine as a literal. A station is a turn about the arc's centre: slide, spin, slide back, with the angle a formula over a declared `bend`, so one edit bends the spout;
- `lpt`, `line_to` and `arc_to` build `ProgramStep`s by hand, where the path verbs and `LoopProgram::from_recorded` are what `bracket` uses;
- the y axis is spelled as x turned a quarter, and `SketchAxis::Y` exists.

**Closed 2026-12-26.** Each station is a slide, a spin and a slide back,
with its angle a formula over the variable `spout_bend`, and
`tests/teapot.rs` bends the spout with one edit. The arc's radius is a
second variable, `spout_radius`: it would be the spout's length over its
bend, and a formula divides by a plain number only
(`work/doctail/a-formula-divides-by-a-plain-number-only.md`). So an edit
of the bend runs the spout further round the same arc, and makes it longer. The outlines are path verbs lifted
by `LoopProgram::from_recorded`.
