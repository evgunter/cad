---
id: scenes-drop-a-body-s-finish-and-take-it-again
kind: unit
title: Some scenes still drop the finish their verb gave and take it again to measure
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the DEMOS audits of 2026-12-26. `SceneBody` took a bare `Body<f64>`, so scenes called `.into_body()` on what a verb had finished, and then `at_rest(&body)` to measure it: the gate and the quadrature ran twice.

`SceneBody::finished` now holds the finished body, and the tour measures, meshes and exports it on that finish. A scene measures its body with `booleans::measured` or `booleans::volume` (`AtRestBody::measure`), and moves it with `AtRestBody::moved_by`, which carries the finish. `world::body_of` gives a document's body as the evaluation finished it.

**Left**: `clevis`, `torusvessel`, `mcchain`, `mcplate`, `walls`, `chain`, `assembly`, `teapot`, `klein` and `lily` still hand `SceneBody::plain` or `SceneBody::seamed` a bare `Body` that a door had finished, or take its finish again to measure it. `clevis`, `klein` and `lily` each keep a volume helper of their own where `booleans::volume` serves. `SceneBody::plain` and `seamed` stay until those have moved; `SceneBody::at_rest` stays for the assemblies.

The tour's wall time is a P2 of its own (`work/green/the-tours-wall-time-about-doubled-on-main-during-2026-12-06.md`).
