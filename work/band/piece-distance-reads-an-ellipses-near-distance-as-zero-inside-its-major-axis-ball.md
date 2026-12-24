---
id: piece-distance-reads-an-ellipses-near-distance-as-zero-inside-its-major-axis-ball
kind: issue
title: sweep's piece_distance reads an ellipse piece's near distance as |c − centre| − major, zero anywhere inside the ball of its major semi-axis, and two end-face clearances read it
status: closed
opened: 2026-12-06
closed: 2026-12-24
priority: P3
cost: E
---

Found by the delta review of PR 8493 (`embed/cover-gauge`), 2026-12-06;
filed by its lane, not fixed there.

## What

`sweep::blend::surgery::piece_distance`'s ellipse arm
(`crates/sweep/src/blend/surgery.rs`) reads a piece's distance range from
a point `c` as `(max(|c − centre| − major, 0), |c − centre| + major)`,
`major` the ellipse's `speed_hi`. Its near end is zero anywhere inside the
ball of the major semi-axis about the centre, however far `c` stands from
the ellipse: the class of
`work/embed/an-ellipse-arcs-cover-reads-zero-near-distance-anywhere-between-its-semi-axes.md`,
in a hand-written bound that never calls the cover, so that unit's fix
(the ellipse's gauge in `geom::cover`) does not reach it. It is an
under-read, never past the distance.

Readers of the near end, each a clearance (a larger reading clears):
- `open/end_face.rs`, `whole_clearance`: `near − reach`, the whole edge
  clear of the section's reach.
- `open/end_face.rs`, `apart`: `near − outer`, two pieces apart about a
  conic's centre.
- `surgery.rs`'s `StripLevel::level_margin` calls it for lines and
  circles only (an ellipse goes through `boxed_reach`, the cover).

A sibling in the same file reads the same ball: `open/end_face.rs`'s
`outside` bounds how far an ellipse piece stands outside the section by
`scaled(centre − c) − major/minor`, the piece's whole major-axis ball.

So each loses power on an ellipse edge whose points stand inside the
major-axis ball (any ellipse arc but its two ends near the major
vertices), and certifies nothing wrongly.

## Owed

First: find which body, if any, refuses for it (an end face of a blend
beside an elliptic edge). Then the near end read through the ellipse's
arc cover (`carrier.cover_over(window).distance_range(Site::Point(c)).0`),
which since PR 8493 carries the ellipse's gauge and the arc's own window,
or through the gauge directly once `geom` exposes it.

## Closed (2026-12-24, tracker clean-up): fixed

`piece_distance`'s ellipse arm (`crates/sweep/src/blend/surgery.rs`) now reads `geom::Position::distance_over`, the ellipse's own least and greatest distance over the window. The siblings the row names went with it: `open/end_face.rs` reads `apart` through `segment_distance_over` and `outside` through the section's scaled norm over the window. No read of the major-axis ball is left there.
