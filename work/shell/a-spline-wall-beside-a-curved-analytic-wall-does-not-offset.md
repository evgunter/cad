---
id: a-spline-wall-beside-a-curved-analytic-wall-does-not-offset
kind: issue
title: a spline wall beside a curved analytic wall does not offset: no lane marches the pair for the offset door
status: open
opened: 2026-12-24
priority: P2
cost: H
---

Found by `shell/marched-moved-edge`.

A moved edge between two analytic walls follows their marched section
(`crates/topo/src/offset_derive.rs`, `section_marched`). That reading picks the
component that continues the old edge by the two surfaces' implicit normals and
residuals, which a spline has neither of, so a pair with a spline wall and a
curved analytic one is refused before it is read: the kind pair as
`ReplaceFaceError::NeighborPairUnroutable`, and in `section_marched` as the
value's `GeneralRung`. Planes and other fits beside a spline have their own lane.

A fix marches the pair from the old edge's own points and picks the component by
the walls' chart normals.
