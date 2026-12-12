---
id: graph-find-node
kind: unit
title: graph: a find-node field on the recipe graph
status: closed
opened: 2026-12-05
priority: P1
cost: E
parent: the-viewer-has-no-graph-view-of-the-document
refs: [8380]
branch: graph/cones-and-find
closed: 2026-12-06
pr: 8536
---


Ev, PR 8380 round 2: "sure, why not". A layered graph is not a list
read top to bottom by name; a small field on the graph pane finds a
node by label, selects it and pans to it (the same select a box click
sends). Needs `graph-pane`.
