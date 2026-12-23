---
id: a-donut-with-a-thin-fin-on-its-crown-refuses-between-its-two-torus-halves
kind: issue
title: A donut with a fin 2 mm thick on its crown refuses the embedding gate between its two torus halves, across the crown circle, in every pose at f64
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

Found by ONEROUND's corner-readings lane (2026-12-23). It is older than
that unit: main at `bba16986e5` refuses the same body with the same words.

The body is the ring torus `(2, 0.5)` about `y`, its profile two half
circles, union the box
`[2 - 1e-3, 2 + 1e-3] x [0.49, 1.5] x [0, 1]`: a donut with a fin 2 mm
thick standing on its crown. The fin straddles the crown circle
`v = pi/2`, the edge the donut's two torus faces share, and cuts it, so
what is left of the circle ends at the fin's two end faces.

Through `topo::clearance::embedded` at the document's budgets, `f64`,
default eps, as built, turned, far, on non-dyadic coordinates and
mirrored, all five read

    Refused(Uncertified { a: 4v1, b: 5v1, shared: Edge(3v1), arm: Departure })

both faces the torus's, `3v1` the crown circle between them. The two
faces are one torus's, so nothing is wrong with the body.

| | default | 1e-6 | 1e-12 |
|---|---|---|---|
| main, f64 | refuses, five poses | the union does not build | not run |
| corner-readings, f64 | refuses, five poses | the union does not build | refuses, five poses |

At 1e-6 the union refuses first (`Escalated`, a containment). At
`Interval` it does not build at the default eps (`GermSectionUnbuilt`).

## Not traced

Which cell the walk stops on, and why the departure signs nothing there.

## Done when

The union is `Embedded` in the five poses at `f64`, or this row names the
reading it waits for. Its bodies: `ring::<f64>(2.0, 0.5)` and `boxed` of
`crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`.
