---
id: containment-carrier-ball-levers-a-conic-arc-at-its-whole-turn
kind: issue
title: the containment walk's carrier ball levers a conic arc round its whole turn
status: closed
closed: 2026-12-09
opened: 2026-10-08
priority: P2
cost: E
---

Found by TANG's span-bounded conic reach (the sweep of Euclidean conic-reach sites).

## What

`splitting::containment::carrier_ball` bounds a circle or an ellipse edge by its carrier's whole ball, `(centre, radius)` or `(centre, major.max(minor))`, whatever span the edge holds. `extent_from` folds that into the point-in-loop extent as `|centre − from| + radius`, the `point_in_arc_loop_arm` schedule gate's lever.

On a short arc of a large rim the lever is the rim's size, not the loop's. It only over-states, so the gate escalates more than it needs to, never less.

The ellipse arm also takes `major.max(minor)` rather than the larger magnitude. The mint certifies an ellipse stored with a negative `major`; see `Reach::lever_from`.

## The shape of a fix

`geom_brep::Reach::span_reach_from` of the edge's `Reach::Span` gives a span-bounded reach from a point, past the arc by at most a quarter of its bulge. Where a ball is needed, the arc's quarter-chords and bulges bound one too.

## Slate triage (2026-10-26, CLEAVE)

- Re-banded P4 → P2: a short arc levered at its whole carrier's ball: interval and error propagation, P2 by `work/README.md` Priority.
- Moved to HONEPAIR (`work/honepair/`) by `git mv`, id and body unchanged: the P2 track opened for one verdict decided on one margin at its own reach: rows that decide two margins one at a time, compose two readings, or lever a reading at the wrong extent. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

Moved from HONEPAIR to HONE on 2026-11-20, by `git mv`, when HONEPAIR merged into HONE: HONEPAIR held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.

## Closed

Stale on `origin/main` at f1ad5e4675 (vetted 2026-12-09, HONE vetting lane).
`splitting::containment::carrier_ball` is gone. `extent_from`
(`crates/topo/src/splitting/containment.rs`) folds each edge's
`step_cover`, which is `crate::cover::edge_cover` of the edge's own
span, through `ExtentBall::of_cover_from(..).lever_from(from)`, so a
short arc is levered at its own cover, not its carrier's whole turn,
and no `major.max(minor)` remains. Landed with PR 6399
(cover-edge-doors) and PR 6596 (cover-levers).
