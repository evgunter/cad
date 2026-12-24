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

`odri/motor_antigravity_4004_custom_shaft.step` imports, and its export
imports back, but the export never reaches a fixed point at ε 1e-9: about
290 of its 706 lines differ at every trip. The samples of its holes' marched
edges move. Over ten trips no coordinate moved more than 1e-9 m between two
trips, or from the first export, so the movement does not build up; the
volume held to 1e-15 relative. At ε 1e-12 the second trip's export is
byte-identical to the first's.

The import marches each edge's section in the edge's own ball, whose
boundary passes through the edge's ends, and where the march meets it
follows the rounding of the digits read. With the ball widened by an eighth
the export settled at the second trip, but that made a caller's number a
lever (`an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-a-coarse-band`).

## Done when

The shaft's second round trip exports the first's bytes at ε 1e-9, and
`SAMPLED_AFRESH` in `crates/step-import/tests/wild.rs` is gone.
