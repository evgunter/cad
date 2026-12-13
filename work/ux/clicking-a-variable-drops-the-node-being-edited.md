---
id: clicking-a-variable-drops-the-node-being-edited
kind: issue
title: clicking a variable's value makes it the selection, closing the profile editor and moving the variables pane under the pointer
status: open
opened: 2026-12-11
priority: P3
cost: M
---

## Finding

Driven: in the plate profile, click `hole_r` in the variables pane and
type `4 mm`. Propagation worked, but the profile editor closed (the
variable became the selection) and the pane jumped from y ≈ 851 to
y ≈ 508. The named slot reads `radius = hole_r = 0.0025 m  computed`, in
metres, though the variable is listed in mm. Related:
the-properties-pane-buries-the-selection (layout).
