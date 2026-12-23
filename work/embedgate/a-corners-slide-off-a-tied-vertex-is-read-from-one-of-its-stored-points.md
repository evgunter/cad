---
id: a-corners-slide-off-a-tied-vertex-is-read-from-one-of-its-stored-points
kind: issue
title: A corner's slide off a tied vertex is read from one stored point, and the tie's own residual is not counted
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

To be settled where the gate takes in PR 10100. That PR makes `injective::sign_on` hold a corner's slide along its face off the shared vertex within ε, by tier 3's end pin where the corner carries one, else by its enclosure against the separator's anchor point.

On main a vertex has one stored point. On the gate one name can stand for several vertices tied by a record, each with its own point, within ε of each other. The end pin is against the edge's own vertex, and the separator is anchored at one of the points under the name. So two faces' corners can each be within ε of their own vertex and those vertices ε apart: by hand, the two corners may then be about 2ε apart along one line beyond what either pin says, and nothing counts it.

Read from the code and not run. No body is known to reach it.

## What a fix needs

- The tie's residual counted with the end pin in one sum decided within the band, as `corner_on_its_anchor` sums an edge's pin and its offset.
- A row: two faces at a tied vertex, each corner within ε of its own point, the points 0.9ε apart the same way, which must refuse; and one where the sum is within ε, which certifies.
