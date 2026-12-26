---
id: the-heatsink-tapers-its-fins-with-a-draft
kind: unit
title: No demo drafts a wall: the heatsink's fins are plain rectangular extrudes
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `Node::Draft` landed on 2026-12-23 and no scene uses it, nor `GeomPred::FaceLean`, the selector that picks walls to draft, nor any measure but `Distance`.

A cast or extruded heatsink has tapered fins, so `demos/tour/src/heatsink.rs` drafts its one fin before the pattern repeats it, picking the walls by their lean. Beside it the scene can ask its own document "is this one piece?" (`MeasurePrimitive::Solids` equal to 1) and what angle the fin's walls lean at (`MeasurePrimitive::Angle`).
