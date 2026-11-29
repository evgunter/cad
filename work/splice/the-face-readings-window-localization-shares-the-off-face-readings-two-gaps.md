---
id: the-face-readings-window-localization-shares-the-off-face-readings-two-gaps
kind: issue
title: face_reading's window localization has the two gaps carrier_touch's off-face reading closed: a long contact stretch exhausts its budget, and a window holding a span end on the face's edge is never off
status: open
opened: 2026-11-29
priority: P2
cost: M
---


Found by `splice/seam-on-edge`'s sweep, while closing
`a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band` in
`topo::boolean::carrier_touch`. No witness reaches it yet.

## What

`topo::boolean::face_reading::window_off_face` localizes a window with
its own `localize`, a near copy of the off-face reading's walk as it
stood before that PR. It keeps both of the gaps the PR closed there:

- **The floor's budget.** A piece neither distance bound clears is cut
  to `tangency_floor` of the carrier's reach, which assumes a quadratic
  parting. A span tangent to the carrier to higher order, or osculating
  it, stays in band over a stretch many floors long and runs
  `PIECE_BUDGET` out (`Unlocalized`, the window kept). `carrier_touch`
  now settles a piece by its own ball off the face as it walks.
- **An end on the face's edge.** A window is a span's (`Walked::whole`
  for a refused span), so it may hold a span end lying on the face's
  boundary edge, and no ball about that end is off the face.
  `carrier_touch` now reads such an end as an exit: the edge's side,
  proved for the pieces beside the end, and the piece holding it the
  end's meeting when its chord is within the band.

The two walks also differ in their clear test (`bound − escalate` here,
`bound` there), which is why they were not merged in that PR.

## Owed

A witness (a line or conic span, read by `face_crossings`, tangent to a
curved carrier to higher order beside a face, or ending on its edge
tangent to it), then the same two readings here, or one walk the two
readers share.
