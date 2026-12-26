---
id: the-heatsink-tapers-its-fins-with-a-draft
kind: unit
title: No demo drafts a wall: the heatsink's fins are plain rectangular extrudes
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-26
pr: 11446
branch: demos/heatsink-impeller
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `Node::Draft` landed on 2026-12-23 and no scene uses it, nor `GeomPred::FaceLean`, the selector that picks walls to draft, nor any measure but `Distance`.

A cast or extruded heatsink has tapered fins, so `demos/tour/src/heatsink.rs` drafts its one fin before the pattern repeats it, picking the walls by their lean. Beside it the scene can ask its own document "is this one piece?" (`MeasurePrimitive::Solids` equal to 1) and what angle the fin's walls lean at (`MeasurePrimitive::Angle`).

## Closed (2026-12-26, PR 11446)

The one fin is seated on the plate and drafted by 3° before the row
repeats it. Its walls are the faces that stand parallel to the pull
(`GeomPred::FaceLean`), and the neutral plane is the plate's top face, so
a sunk fin and a flush one are both their drawn size where they leave the
plate, and add the same volume. The document asserts that the fin's four
walls lean at least 2° (`MeasurePrimitive::Angle`) and that the finished
part is one solid (`MeasurePrimitive::Solids`), and the scene edits the
draft to 1° once, where the first claim is violated. The volume is held to
the frustum's closed form at 5, 7 and 9 fins, and with flush fins at 5 and
7.
