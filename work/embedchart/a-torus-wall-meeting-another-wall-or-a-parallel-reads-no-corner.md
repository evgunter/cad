---
id: a-torus-wall-meeting-another-wall-or-a-parallel-reads-no-corner
kind: issue
title: A torus face's corner where a spiric wall arc meets another wall arc (of the same oval or a different spiric) or meets a parallel at a reflex angle reads no corner, so every plane/torus pair stays stuck on the torus's side
status: dispatched
opened: 2026-12-02
priority: P0
cost: M
branch: embedchart/torus-wall-corner
refs: [departure-reads-no-curved-corner-off-its-shared-edge, curved-presentation-reads-plane-and-cylinder-images-only]
---


## Finding

Cut from `departure-reads-no-curved-corner-off-its-shared-edge` (its "spiric wall continued onto its next arc") by two traces: `embedchart/trace-curved-corner` (`80b1c67f5b`, `measure/embedchart-trace-curved-corner.md`, measured on EMBEDCORNER's curve-corner head `8fd9ded998`), and `embedchart/trace-curved-presentation` (`8d0a9cf108`, `measure/embedchart-trace-curved-presentation.md`, shapes T and C, on main). On the torus side of every plane/torus witness the torus is stuck at a corner of its wall images:

- **reflex wall/parallel**: a wall arc meets a parallel (`Circle`, `iso-v`) at an angle over π on the face's side (`leaves_graph`'s `Leaves::Reflex` when the wall is read through the vertex, `leaves_line`'s negative rise when the parallel is): the six reflex plane/torus tests (all their refusals), the donuts (18 of 42), `ringed_curved_faces…` (12 of 24). `present_curved` runs on along a straight edge at such a corner (`RunOn`); `present_wall` does not.
- **two wall arcs of different spirics**: the fat corner bar's end-square plane against its side, the donut's base against its walls (fat bar 216 of 240, donuts 24 of 42; 383 face-sides at 128°): `reading`'s `Wall` arm takes a straight parallel only. A wall image is a graph over `v` by construction, so the run of two walls is one graph where both advance the same way: an extension of `present_wall`, both axes periodic.
- **one oval continued through a vertex** (C): two `Spiric` arcs of one oval meeting where a torus edge splits it (fat bar 24, donuts 18): a tangent continuation, as `Reading::Conic` reads for a conic; `continues` → `one_conic` takes circles and ellipses only.

No plane/torus witness turns from this alone: the plane's side needs the plane image of a spiric (`curved-presentation-reads-plane-and-cylinder-images-only`, shape S, under design). Under the presentation trace's probe (`TMP_CVP` + `TMP_CVS`) the plane side is presented and every such pair waits on the torus, so that probe is this row's instrument.
