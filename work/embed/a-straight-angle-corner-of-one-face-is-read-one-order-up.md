---
id: a-straight-angle-corner-of-one-face-is-read-one-order-up
kind: unit
title: a corner of one face whose edges meet at a straight angle is read one order up: the bend's sign over the piece at the vertex, and the dip within ε
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
branch: embed/corner-order-up
refs: [8624]
---



## Where it comes from

The finding and its measurement:
`a-corner-of-one-face-whose-edges-meet-at-a-straight-angle-is-read-at-first-order-and-never-decided`.
Three designers weighed it and agree after three rounds and a
measurement (the record is on
`analysis/design-fork/a-straight-angle-corner-of-one-face-read-at-first-order`).
The words it adds to `docs/DESIGN.md` `[topology.tiers]` are with Ev
on their own PR; this unit builds under the sentence Ev ratified on
PR 8533 ("each reading it stands on is a sign, read off its
enclosure and held against no band, or a distance, decided within
ε") and merges only once Ev has answered.

## What the unit makes true

A face's two edges meet at a **straight angle** where they leave a
vertex along opposite rays. The second edge is then tangent to the
first edge's curve continued past the vertex, and its first-order
rate off that curve is zero at the vertex, so no piece holding the
vertex is ever signed at first order.

- The rate at the vertex's own parameter is read first. Where it is
  one sign, the corner is read at first order as today.
- Where it contains zero, the piece at the vertex is read one order
  up: the **bend** (the second derivative of the edge's height off the
  continued curve) by its sign over the piece, off its enclosure; and
  the **dip** (how far the edge could stand on the wrong side beside
  the vertex), at most (rate at the vertex)² ÷ (2 × least bend over
  the piece), in metres through the chart's speed, decided within ε
  on its own beside the gap the vertex already concedes.
- Bend to the face's side: the corner is read from its shared edge
  (the line reading), as a convex corner is.
- Bend away, or undecided: the corner falls to the one-run reading
  where that reading exists, exactly as an unread line corner does
  today. Else it is unread.
- An enclosure of a chart curve's second derivative exists for the
  row kinds with a closed form (`Harmonic`, `IsoLine`, `IsoArc`). A
  kind with none reads the whole line: its bend is undecided and it
  behaves as today.

## Not this unit

- The one-run reading on a cylinder's, a cone's or a sphere's chart:
  `work/embedchart/a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run`.
- The widths read as signs:
  `the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate`
  (this unit stacks on it).
- The 52ε gap that still refuses the witness body:
  `two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk`.
- A curve tangent to an axis's columns at a vertex:
  `a-curve-tangent-to-an-axiss-columns-at-a-vertex-is-graphed-over-it-in-no-cell`.

## Built and measured (2026-12-07, `embed/corner-order-up`)

Stacked on `embed/widths-as-signs` @ `9184e21aed` and
`embed/order-two-depth` @ `607d19c76a`. Gate env, `--profile ci`.

**The enclosure.** `geom_brep::Pcurve::second_rate_box` (`rate.rs`,
beside `rate_box`): a harmonic image's `−pa·cos t − pb·sin t`, an iso
line's zero; every other kind `NoClosedForm`. The arc rim's closed form
was built and taken out: no reader asks it
(`an-arc-rims-second-derivative-has-no-reader`). `rate_box` is isotone
at `Interval` for every closed form, both arc rims and a conic and a line
projected on all six charts; a general image and a projected net read
no box at a point.

**The depth.** `crate::order_two::depth_within` (`crates/topo/src/order_two.rs`,
its own branch `embed/order-two-depth` for the contact-depth unit):
`r²/(2b)` in metres, decided within ε; it knows nothing of corners.

**The reading.** `side_at_order_two` in all three corner readers: in
`walk_from_vertex` on the piece at the vertex where the first order does
not sign it (`leaves_line`, `leaves_curve`), and on the whole straight
edge in `leaving`. Read only where the rate at the vertex's own parameter
holds zero, only at a straight angle (the other edge leaves along the
continuation: `leaves_line` from the read line's own way, `line_away`;
`leaves_curve` and `leaving` by the column advance `onward`), and not
where the other edge is shared too (`OnShared::Both`, where the run
along both is the separator the partner needs).

**The witness**, `2v1 × 12v1` asked alone, both fillet orders: `Embedded`,
21 splits, 2 certified, presented by `leaves_line` at `14v1` (8 walks, all on
the first piece); rate at the vertex `[−1e−323, 1e−323]`, least bend
0.09996, depth `[0, 6e−323]` m. The body refuses at `6v1 × 9v1` on the
depth budget (`two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk`).

**Reach**, reading on against off on the same head:
- topo, default ε: 8 walks on 6 rows; no door verdict moves.
- sweep's embedding rows (20 modules), default ε: 27,070 walks on 12 rows
  (`leaves_curve` 13,378, `leaves_line` 9,174, `leaving` 4,518; fillet
  tangent joints are straight angles). 9 `Refused` → `Embedded`
  (`a_four_arc_barrel_holds_at_both_scalars_in_every_pose` 8,
  `a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints`
  1), none the other way; both rows turn green.
- At ε = 1e−12: topo green on; sweep 17 rows red either way (the base's), 3
  green only with the reading on (the two above and the witness row).
- The tour: 99/99 either way, no walk let through, door verdicts identical.

**Filed.** `an-arc-rims-second-derivative-has-no-reader` (EMBED, P3);
`a-periodic-charts-g1-corner-of-two-curves-gets-no-reading-before-the-order-two-reading-is-tried`
(EMBEDCHART, P3: `reading_in`'s lean guard; bodies reach it, the reading
presents none of them).
