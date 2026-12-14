---
id: new-plane-ignores-the-picked-face
kind: issue
title: New plane with a face picked makes a datum at the origin, inside the body, with six rows of zeros marked computed
status: closed
opened: 2026-12-11
priority: P2
cost: M
branch: ux/draw-on-datum
closed: 2026-12-14
pr: 9164
---

## Finding

Driven: extruded plate, click the top face, `New plane`. `Datum 1` is
made at the origin, inside or under the body; nothing new is visible. Its
rows read `slide along x value = 0 computed`; the unit picker says
`computed` for a literal 0 (`crates/viewer/src/pane/properties.rs:1271`).
Wanted: a picked planar face seats the new plane on it. Related:
a-datum-is-drawn-at-a-fixed-world-size.
