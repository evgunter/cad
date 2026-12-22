---
id: graph-pane
kind: unit
title: graph: the Recipe graph pane (boxes, status indicator, readout, placed badge; select, hover, follow)
status: closed
opened: 2026-12-05
priority: P1
cost: H
parent: the-viewer-has-no-graph-view-of-the-document
refs: [8380]
branch: graph/pane
closed: 2026-12-06
pr: 8462
---


Design: PR 8380 (G6); Ev's round-2 answers there settle it.

`Pane::Graph` ("Recipe graph") drawing `crate::graph` through the
layout: boxes with name, status indicator, short readout and placed
badge; arrows solid/dashed/dotted by class; click on a box = the same
`SessionOp::Select` a tree row sends (seats an open tool alike); hover
via `row_hovered`; follows a selection made elsewhere; pan, zoom, fit;
labels reachable by the headless driver and `drive`. Any layout cache
is keyed by generation, current or absent. Frame-state inventory in
`app.rs` accounts for new fields. Check first whether egui registers
box labels for the label driver. CHROME seam (`app.rs` `Pane`, docking):
announce on `work/chrome/log.md`.

**From the layout and model reviews (orchestrator).**
- **Box size is the pane's to keep value-invariant.** `graph_layout`
  takes each box's `Size` from its caller, and G6 says the layout never
  depends on values. So a box's size must come from structure only: a
  fixed width per box kind, with the readout elided to fit rather than
  widening the box. Test it: a parameter edit leaves every `Size`, and
  so the layout, unchanged.
- **The four-to-two class mapping has one home.** `crate::graph` has
  four arrow classes (material, shape, reference, observed); the layout
  weighs two (solid, reference). Write the mapping once, as a method in
  `crate::graph`, not as an ad hoc match in the pane.
- **Arrows between the same pair.** Pass each arrow's seat index as the
  layout's tiebreak key, so a lane belongs to its seat whatever order
  the arrows are listed in.

## Closed

PR 8462: `pane::graph`, a tab beside Features. It had a dual review on
Opus 5.5 (mergeable, no MAJOR) and one fix pass. It merged over an
inherited wasm32 clippy red from main, on Ev's ruling in chat; that
red is filed as `work/oneround/wasm32-clippy-reds-on-an-unread-locus-pieces-field.md`.
