---
id: a-hole-rims-vertex-answers-selections-distances-and-poses-though-its-place-is-a-convention
kind: issue
title: A hole's rim vertex answers selections, distances and point poses, though its place is only a convention
status: open
opened: 2026-12-26
priority: P1
cost: M
design: true
refs: [answers-that-turn-on-something-the-kernel-picked]
---


Found by the TOPO orchestrator's search for answers that turn on something the kernel picked (2026-12-26, `122462aba6b`, eps 1e-9, through `pncad-py`). The list is `work/topo/answers-that-turn-on-something-the-kernel-picked.md`.

## What is wrong

A round rim's vertices stand where the drawing of the circle happened to start. Names already keep a closed edge's conventional vertex out (`crates/editor-core/src/names/README.md`, N2). But `circle` draws two arcs, so a hole's rim has two ordinary vertices, and `vertex_position`, `PlaneDistance` on vertices, `measure::distance` and `PoseDef::Point` all read them.

**Run:** a 4 x 4 x 1 plate with a round hole. Turning the drill a quarter about its own axis changes nothing about the part. The selection "vertices 1.8 to 2.2 m from the wall x = 0" goes from 0 vertices to 4.

## The question

Is where `circle` starts something the author wrote (its doc says that it draws two halves), or a pick? If a pick: leave such vertices out of answers unless they are asked for as such, or let a circle be one closed piece.
