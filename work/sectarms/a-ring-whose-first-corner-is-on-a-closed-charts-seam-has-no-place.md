---
id: a-ring-whose-first-corner-is-on-a-closed-charts-seam-has-no-place
kind: issue
title: A ring whose first corner stands on a closed chart's seam line has no decided place
status: open
priority: P1
opened: 2026-12-24
---

## Seen (PR 10291's review, 2026-12-24)

On a wall closed in `u` over `[0, 1]`, a ring over `[1.0, 1.05]` of the
cover, its first corner exactly on the seam line, refuses
`Unplaced(Undecided { NoWindow })`, and the volume of its face with it. The
same ring over `[0.97, 1.0]`, whose first corner is off the seam, measures.
Found by the reviewer; the cause below is read from the code.

`face_lift` places a ring by its reference point. The point's window is
clipped to the knot domain (`Trim::windows`, `crates/topo/src/spline_trim.rs`),
and on a closed channel a side at the domain's own end is a way out
(`Trim::ways_out`), because the chart's cells are not read past it there. A
point on the seam line has no room to that side, so no window clears the
band.

A pocket lined up with a wall's seam is ordinary geometry. No verb makes
one today
(`work/sectarms/every-driven-boolean-on-a-closed-spline-wall-refuses.md`).

## Owed

A window that runs on across a closed channel's seam, its arms read from the
cells on both sides; or the ring placed by another of its points, which a
ring that lies along the seam still defeats.

- The window `(1.0, 1.05)` in
  `a_face_across_its_walls_seam_with_a_ring_has_its_volume`.
