---
id: edge-picking-is-unforgiving
kind: issue
title: picking an edge needs pixel accuracy, a miss says no pick and the picked edge is a faint hairline named in kernel words
status: open
opened: 2026-12-11
priority: P3
cost: M
---

## Finding

Driven: blend tool, two clicks on the plate's 5 mm vertical edges gave
"blend tool: no edge under the cursor — no pick taken". The one picked
edge is a faint cream hairline, named "the lateral edge over the start of
piece 1 of loop 0 step 0 of Extrude 1". Wanted: a pick tolerance of a
few px, a hovered/picked edge drawn heavy, and a short name.
