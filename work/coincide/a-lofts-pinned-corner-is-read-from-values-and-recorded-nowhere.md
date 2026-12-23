---
id: a-lofts-pinned-corner-is-read-from-values-and-recorded-nowhere
kind: issue
title: A loft reads a corner, and a whole side, as fixed between two sections from its values, and nothing records it
status: open
opened: 2026-12-23
priority: P3
cost: M
design: true
---

Found by reading, in the sweep of `coincide/a-proof-answers-for-its-zeros`;
no scene was built.

`crates/sweep/src/loft/stacking.rs` decides whether a profile corner is
the same world point in two adjacent sections (`corner_pinned`,
`loft_corner_pinned`), and whether a whole side is one curve in both
(`rim_pinned`). A pinned corner is one vertex where a moving one sweeps
an edge, and a held side sweeps no wall. So the reading changes which
cells the body has, a structural act by `docs/DESIGN.md`
`[verdicts.consumers]`, and nothing records it: the `unproven-coincidence`
lint never hears that two sections share a corner only at the numbers
typed.

`a-revolve-vertex-read-as-on-the-axis-is-recorded-nowhere` is the same
class in the revolve and asks the same question about noise. Decide the
two together.
