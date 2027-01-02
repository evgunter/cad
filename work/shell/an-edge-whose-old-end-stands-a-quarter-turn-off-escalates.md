---
id: an-edge-whose-old-end-stands-a-quarter-turn-off-escalates
kind: issue
title: The axial door's edge anchor escalates where the old end stands a quarter turn from the new carrier's own zero, though either answer would serve
status: open
opened: 2026-12-28
priority: P3
cost: E
---

Found by `shell/smooth-joint-corner`, on its random family of turned bodies.

`offset_axial::param_on` starts the read of an edge's old end on the new
carrier from the old parameter or from a half turn on, whichever names the
nearer point, and decides that by a difference of distances
(`OffsetAxialRead::EdgeAnchor`). Where the old end stands a quarter turn from
both, the difference is in the band and the door escalates. Its doc says that
neither read is near its cut there, so either start gives the same parameter,
and an exactly equal pair does keep the old one.

Measured: a wedge of 2 rad whose outline runs smoothly from arc to arc,
sealed, wall 0.05, at `ε = 10⁻⁶`:

    Escalated { margin 1.3864085110781854e-6, Band { zero: 1e-6,
      escalate: 1e-5 }, predicate: "topo::OffsetAxialRead::EdgeAnchor" }

One of 61 shells of that family, and none at `10⁻⁹` or `1.37·10⁻¹²`. It is
chance: the carrier is a fresh section circle, whose frame has no relation to
the old one's.

**Closes when** an undecided comparison keeps the old parameter, as an equal
one does, with a row at a quarter turn.
