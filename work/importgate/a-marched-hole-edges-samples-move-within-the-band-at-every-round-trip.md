---
id: a-marched-hole-edges-samples-move-within-the-band-at-every-round-trip
kind: issue
title: "import: the custom shaft's export never settles; each round trip moves the samples of its marched edges by up to 1e-9 m at ε 1e-9"
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by `importgate/curved-rings` (2026-12-24).

`odri/motor_antigravity_4004_custom_shaft.step` imports (since PR 10536 at an
ε_in of 2e-7 m, its edges standing further off its surfaces than it declares),
and its export
imports back, but the export never reaches a fixed point at ε 1e-9: about
290 of its 706 lines differ at every trip. The samples of its holes' marched
edges move. At ε 1e-12 the second trip's export is byte-identical to the
first's.

The movement builds up, and stays under ε. Each trip moves the samples
further the same way until the sum nears ε, and then they jump back. Measured
by the review of PR 10265, per run ε:

| run ε | step, first trips | farthest from the first export | behaviour |
|---|---|---|---|
| 1e-10 | 2.0e-11 m | 8.4e-11 m | jumps back every 5 trips |
| 1e-9 | 3.4e-10 m | 1.0e-9 m, just under ε | repeats every 12 trips |
| 3e-9 | 1.5e-11 m, about 5% more each trip | 2.9e-9 m | 46 trips of drift, then a jump of 2.9e-9 m |

The volume held to 1e-15 relative, and the one vertex printed as moved moves
4e-19 m, so the samples probably slide along the curve; that was not
measured. `wild.rs` holds each of thirteen trips to ε from the last, and
their drift to ε from the first export: 9.96e-10 m each at ε 1e-9.

The import marches each edge's section in the edge's own ball, whose
boundary passes through the edge's ends, and where the march meets it
follows the rounding of the digits read. With the ball widened by an eighth
the export settled at the second trip, but that made a caller's number a
lever (`an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands`).

## Done when

The shaft's second round trip exports the first's bytes at ε 1e-9, and
`Settles::WithinTheBand` in `crates/step-import/tests/wild.rs` is gone.
