---
id: scenes-drop-a-body-s-finish-and-take-it-again
kind: unit
title: SceneBody holds a bare Body, so scenes drop the finish their verb gave and take it again to measure
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `SceneBody::plain` takes a `Body<f64>`, so scenes call `.into_body()` on what a verb finished, and then `at_rest(&body)` to measure it: the gate and the quadrature run twice, at some twenty sites (`bud`, `diechamfer`, `ring`, `tubewall`, `rocker`, `curvedcut`, `twopeg`, `bodies`, `cutaway`, `diefillet`, `fivewall`, `torusvessel`). `soapdish` measures the finished body, and drops the finish only to hand `SceneBody::plain` a `Body`. The door is `AtRestBody::measure`, on a scene body that holds the finished one.

The tour half of `work/onecopy/a-fold-and-a-scene-keep-a-working-copy-of-records-beside-the-body.md`. The tour's wall time is a P2 of its own (`work/green/the-tours-wall-time-about-doubled-on-main-during-2026-12-06.md`).

With it goes the volume helper, written again in `bracket`, `clevis`, `klein` and `lily` (review of PR 11468, which gives it a home in `booleans.rs`).
