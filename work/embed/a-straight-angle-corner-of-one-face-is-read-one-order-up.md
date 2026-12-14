---
id: a-straight-angle-corner-of-one-face-is-read-one-order-up
kind: unit
title: a corner of one face whose edges meet at a straight angle is read one order up: the bend's sign over the piece at the vertex, and the dip within ε
status: closed
opened: 2026-12-06
priority: P1
cost: M
branch: embed/corner-order-up
refs: [8624]
closed: 2026-12-14
pr: 9110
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
  row kinds with a closed form (`Harmonic`, `IsoLine`). A kind with
  none reads the whole line: its bend is undecided and it behaves as
  today.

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

## Built and measured (2026-12-13, `embed/corner-order-up`)

On main (PR 9110, widths-as-signs merged first); `embed/order-two-depth`
merged for `depth_within`. Gate env, `--profile ci`.

**The enclosure.** `geom_brep::Pcurve::second_rate_box` (`rate.rs`,
beside `rate_box`): a harmonic image's `−pa·cos t − pb·sin t`, an iso
line's zero; every other kind, the arc rim included, `NoClosedForm`.
The arc rim's closed form was built and taken out: no reader asks it
(`an-arc-rims-second-derivative-has-no-reader`). The box at a point lies
in the box of every piece holding it, for every closed form, both arc
rims, a conic and a line projected on all six charts, a general image
and a projected net (the net within 1e−12: it is not exactly isotone,
about 7e−14 at a piece's end).

**The depth.** `crate::order_two::depth_within` (`crates/topo/src/order_two.rs`,
its own branch `embed/order-two-depth` for the contact-depth unit):
`r²/(2b)` in metres through an upper bound on the chart's speed, decided
within ε; it knows nothing of corners, and a speed that is not positive
reads no depth.

**The reading.** `bends_onto_face` in all three corner readers: in
`walk_from_vertex` at `AtOrder::Two`, on the piece at the vertex the first
order does not sign (`leaves_line`, `leaves_curve`), and on the whole
straight edge in `leaving`. Its rate and bend are the other edge's height
over the line (`leaves_line`) or over the curve's graph (`OverGraph`, from
the curve's `Jet` at the vertex). The graph's slope is carried to the
other edge's end by the gap term, `g″` times the column gap, read only
where both points lie in the columns `g″` is enclosed over. Read only
where the rate at the vertex holds zero, only at a straight angle
(`straight_angle`: the other edge's advance decided `onward`, against the
line's own way `line_away` or the curve's column advance, over the piece
for a curved edge), and not where the other edge is shared too
(`OnShared::Both`). Each sign is read at a named site
(`…_CORNER_BEND`, `…_CORNER_STRAIGHT`, `…_CORNER_DEPARTS`); the depth at
`…_CORNER_DEPTH`. `leaving` reaches a cylinder; `leaves_curve` reaches a
plane alone (`reading_in`'s lean guard on a periodic chart, `curve_onward`
on a cylinder's `OnShared::Alone` path).

**The witness**, `2v1 × 12v1` asked alone, both fillet orders: `Embedded`
in 50 splits, presented by `leaves_line` at `14v1`; rate at the vertex
`[−1e−323, 1e−323]`, least bend 0.09996, depth `[0, 6e−323]` m. The body
refuses at `6v1 × 9v1` on the depth budget
(`two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk`).

**Reach**, reading on against off on one head (`db7efda815`, widths and
main merged), default ε:
- topo + geom-brep: 48 walks let through on 23 rows, all presentation
  rows; off, exactly this unit's 16 order-two rows fail.
- sweep's embedding modules: 19,409 walks on 14 rows (the barrel 8,104);
  door verdicts identical on and off but the witness row's.
- No verdict moves on main.
- The tour at 1e-12, traced: no walk let through.

**Filed.** `an-arc-rims-second-derivative-has-no-reader` (EMBED, P4);
`a-periodic-charts-g1-corner-of-two-curves-gets-no-reading-before-the-order-two-reading-is-tried`
(EMBEDCHART, P3: `reading_in`'s lean guard; bodies reach it, the reading
presents none of them).

## Closed

Built and merged by PR 9110 (`embed/corner-order-up`), dual review letter H through a first and a delta round, no MAJOR in either; the second-reviewer row is `docs/second-reviewer-log/rows/PR-9110.md`. The must-refuse body on the reading's live path is its own filed row (`a-straight-angle-corner-read-at-order-two-has-no-must-refuse-body`).
