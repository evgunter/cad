---
id: a-lofts-pinned-corner-is-read-from-values-and-recorded-nowhere
kind: issue
title: A loft reads a corner, and a whole side, as fixed between two sections from its values, and nothing records it
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P3
cost: M
design: true
---

Found by reading, in the sweep of `coincide/a-proof-answers-for-its-zeros`.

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

**What was tried.** Two triangles that share the corner `(0, k)` and
`(0, h)`, the second turned about `y`, lofted, with `k = h` at the numbers.
The corner is the first section's point, so a row on the far cap that reads
it as the second's would prove for every `h`. No such row could be built: a
plate with a corner on it, and a plate that covers a cap, were each united
with the loft at either cap, and every union refuses at the spline wall's
corner (`NormalAtSplineCrease`, `SplineCrossingUnsettled`), with `h`
written as `k` as well. The same parts laid at rest record no row. So the
false proof stays possible on paper, and the mark is owed with the first
boolean that builds there.

## Closed (2026-12-24, tracker clean-up): merged into `a-revolve-vertex-read-as-on-the-axis-is-recorded-nowhere`

Carried under `## Merged from a-lofts-pinned-corner-is-read-from-values-and-recorded-nowhere` in `work/coincide/a-revolve-vertex-read-as-on-the-axis-is-recorded-nowhere.md`.
