---
id: graph-cones-and-focus
kind: unit
title: graph: upstream/downstream cones of the selection and the around-the-selection toggle
status: closed
opened: 2026-12-05
priority: P1
cost: M
parent: the-viewer-has-no-graph-view-of-the-document
refs: [8380]
branch: graph/cones-and-find
closed: 2026-12-06
pr: 8536
---


Design: PR 8380 (G6). After `graph-pane`.

Mark the selection's upstream and downstream cones on the graph; an
"around the selection" toggle that draws only the two cones; a selected
variable marks its readers. New theme marks join the G5 colourblind
simulation test (`tests/theme.rs`).
