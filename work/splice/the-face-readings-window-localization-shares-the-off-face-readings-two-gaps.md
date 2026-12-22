---
id: the-face-readings-window-localization-shares-the-off-face-readings-two-gaps
kind: issue
title: "face_reading's window localization shares the off-face reading's two gaps: a long contact stretch exhausts its budget (closed in the off-face reading by PR 7876, open here), and a window holding a span end on the face's edge is never off (open in both)"
status: open
opened: 2026-11-29
priority: P2
cost: M
---


Found by `splice/seam-on-edge`'s sweep (PR 7876), while closing
`a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band` in
`topo::boolean::carrier_touch`. No witness reaches it yet.

## What

`topo::boolean::face_reading::window_off_face` (`face_reading.rs:280`)
localizes a window with its own `localize` (`face_reading.rs:353`), a
near copy of the off-face reading's walk (`carrier_touch::off_face`,
`carrier_touch.rs:99`, and `Walk::clusters`, `carrier_touch.rs:224`) as
it stood before that PR. It shares both of these gaps; the PR closed the
first there:

- **The floor's budget.** A piece neither distance bound clears is cut
  to `tangency_floor` of the carrier's reach (`face_reading.rs:367`),
  which assumes a quadratic parting. A span tangent to the carrier to
  higher order, or osculating it, stays in band over a stretch many
  floors long and runs `PIECE_BUDGET` out (`Unlocalized`, the window
  kept). The off-face reading now settles a piece by its own ball off
  the face as it walks.
- **An end on the face's edge.** A window is a span's (`Walked::whole`
  for a refused span), so it may hold a span end lying on the face's
  boundary, and no ball about that end is off the face. This gap is open
  in both readers: PR 7876 dropped its exit certificate for it, and the
  end's meeting is to be read through the boundary pass
  (`curve_face::read`/`located`), pending a ratified change to
  `crates/geom-brep/README.md`'s C5 clause.

## The twins

Verbatim or near-verbatim between the two files:

- `CLUSTER_BUDGET = 8` (`face_reading.rs:261`, `carrier_touch.rs:88`);
- the `Unlocalized` stop (`face_reading.rs:321`; `carrier_touch.rs:194`,
  now a variant of `Stopped`);
- the `parting` match over `MedialDistance` (`face_reading.rs:364`,
  inline; `carrier_touch.rs:185`, `parting`);
- the per-piece Lipschitz, curl and second-order bound block
  (`face_reading.rs:382` on, `carrier_touch.rs:243` on). They differ in
  the clear test: `Margin::of(bound - escalate)` under
  `curve_face_window_piece_clear` (`face_reading.rs:407`) against
  `Margin::of(bound)` under `bool_touch_piece_clear`
  (`carrier_touch.rs:265`).

## Owed

- The one-home question: whether the two readers share one walk (the
  clear test's margin then decided once), or the window reader keeps its
  own and takes the two readings over.
- A witness: a line or conic span, read by `face_crossings`, tangent to a
  curved carrier to higher order beside a face, or ending on its edge
  tangent to it.

## Made one (SPLICE `splice/stretch-reading`, 2026-12-02)

`face_reading::window_off_face` now reads a window by
`carrier_touch::off_face`, the one localization: `face_reading`'s
`localize`, its `CLUSTER_BUDGET` and `Unlocalized` are gone, the clear
test decided once (`bool_touch_piece_clear`, a piece's least distance
decided past the band), and a piece settled by its own ball as it walks
for both readers. The second gap is read by the stretch reading
(`topo::boolean::stretch_reading`): a cluster whose ball the face's
boundary reaches is read at its meetings with the boundary, the stretch
of an end's meeting the end's. The face reading's row that pinned the
`− escalate` margin (`a_piece_within_the_escalation_of_the_carrier_is_not_cleared`)
is now `a_piece_is_cleared_of_the_carrier_past_the_band_and_only_there`.
