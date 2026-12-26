---
id: no-scene-lays-out-a-grid-or-repeats-a-loop
kind: unit
title: No scene lays out a grid of features or repeats a loop inside one profile
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `pncad::pattern::grid` and `LoopProgram::Each` are used by no scene. A perforated plate is both: holes drawn in the profile, whose count is a parameter, or pegs and vents laid out as a grid (a vented lid, a pin-fin heatsink).
