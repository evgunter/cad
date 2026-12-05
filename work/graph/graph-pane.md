---
id: graph-pane
kind: unit
title: graph: the Recipe graph pane (boxes, status indicator, readout, placed badge; select, hover, follow)
status: parked
opened: 2026-12-05
priority: P1
cost: H
parent: the-viewer-has-no-graph-view-of-the-document
refs: [8380]
blocked_on: [8380]
---


Design: PR 8380 (G6). Waits on Ev's round-2 answers there.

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
