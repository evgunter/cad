---
id: the-teapots-spout-stations-are-sines-written-as-numbers
kind: unit
title: The teapot writes its spout's stations as computed sines and hand-builds its path steps
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). In `demos/tour/src/teapot.rs`:

- `spout_stations` writes each station's sine and cosine as a literal. A station is a turn about the arc's centre: slide, spin, slide back, with the angle a formula over a declared `bend`, so one edit bends the spout;
- `lpt`, `line_to` and `arc_to` build `ProgramStep`s by hand, where the path verbs and `LoopProgram::from_recorded` are what `bracket` and `clevis` use;
- the y axis is spelled as x turned a quarter, and `SketchAxis::Y` exists.
