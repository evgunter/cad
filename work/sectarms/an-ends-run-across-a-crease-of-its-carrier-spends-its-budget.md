---
id: an-ends-run-across-a-crease-of-its-carrier-spends-its-budget
kind: issue
title: A run from an end to a crossing over a C0 knot of its edge spends its budget and refuses
status: open
opened: 2026-12-24
priority: P3
cost: S
---

An edge of degree 1 with a knot, straight across it, starts 0.5 ε under a
plane, climbs one in a hundred and crosses it 10 ε past the knot, at ε 1e-9.
`curve_face::cross` refuses it, `Unsettled(Meter { row:
"geom_brep::EndRunRead::Budget" })`. With no knot, or at degree 2 with one,
it is one meeting joined to the end.

`walk_pieces` (`crates/geom-brep/src/curve_face/carrier_distance.rs`)
bounds a piece's bend off the chord, and a piece that holds the crease has
no bound that shrinks, so all 64 pieces go on it. Cutting the run at the
carrier's knots first would read it. Found while writing `knot_run_rows`.
It is a grazing pose, and typed, hence P3.
