---
id: a-pinch-corner-at-a-short-spline-edge-is-read-by-its-fitted-slope
kind: issue
title: Tier 3's pinch corners read a spline edge too short for its two faces to tell its direction by its fitted slope
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by reading, 2026-12-26 (SPLITDOOR, `corner-directions`). **No body shows
it.**

`validate::side` in `crates/topo/src/validate.rs` says how an edge leaves a
corner, for check 9's pinch corners, a loop's crossings
(`crates/topo/src/loop_crossing.rs`), the census's cones and the splitter's cone
corners. A spline's direction there is its two faces', as everywhere
(`star::Departure`). Where the two faces are of kinds that say one and do not
decide it, an edge a few ε long between them or one between two faces nearly
tangent there, the Boolean and the splitter refuse the corner. These readers
cannot yet: a side with no departure is passed over in silence (`Unsided`), so
a crossing at it would go unreported. So the fitted slope stands there
(`Departure::or_by_slope`), as it did for every spline edge.

## What a fix takes

An answer for a side whose direction is not decided, which each caller refuses
or escalates (`PinchCornerEscalated`), and `Departure::of` in its place.
