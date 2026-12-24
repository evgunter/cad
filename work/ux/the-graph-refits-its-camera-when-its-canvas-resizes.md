---
id: the-graph-refits-its-camera-when-its-canvas-resizes
kind: issue
title: The graph pane refits its camera whenever its canvas resizes, moving nodes under a resting pointer
status: open
priority: P3
cost: E
opened: 2026-12-14
---


The graph pane (`crates/viewer/src/pane/graph.rs`, `graph_ui`, from
about line 509) takes its canvas as whatever room is left under its
header (`ui.allocate_exact_size(ui.available_size(), ..)`). It refits
its camera whenever that canvas's size differs from the size it last
fitted for (`resized`, `fitted_for`), as well as on a refit asked for
or a new selection while drawn around it. A refit recentres and
rescales the whole graph, so every node moves.

Not every resize is the person's own action. The header can change
height without anything done in the graph pane: the `NO_MATCH` line
(`if *missed { ui.weak(NO_MATCH) }`, just above) arrives or leaves
above the canvas, and a header line can rewrap. The tile can be resized
by the layout around it. Any of these moves the graph's nodes under a
pointer resting on one, which is what the Properties pane's hold
(`crates/viewer/src/pane/hold.rs`) exists to prevent there.

Found by the class sweep on PR 9262 (the hold's give-back). A fix would
keep the camera's place on a resize the person did not make: keep the
world point under the pointer (or the canvas centre) fixed, and refit
only on the person's own ask or a new neighbourhood.
