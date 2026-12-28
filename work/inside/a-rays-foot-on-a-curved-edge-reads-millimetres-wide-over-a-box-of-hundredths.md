---
id: a-rays-foot-on-a-curved-edge-reads-millimetres-wide-over-a-box-of-hundredths
kind: issue
title: A ray's foot on a curved edge reads millimetres wide over a parameter box of hundredths of a millimetre, so its on-carrier reading is undecided on every leaf that reaches it: 192 reads on the tour's first drive
status: open
opened: 2026-12-05
priority: P2
cost: M
---


Found by the gap-after-clear lane's trace (BOXFINISH), 2026-12-05, on
`boxfinish/wall-roots` at `dc6e62d553`, the tour's first drive with the
switch's box arm off (a local instrument, not in the tree).

`topo::solid_contain::curved_edges`' `passes`
(`crates/topo/src/solid_contain/curved_edges.rs`) carries a point that
its carrier's lower bound does not clear to the ray's closest approach
by alternate feet (`span.span().foot(r, near).seed()`, then
`ray.foot(carrier.eval(near))`), and reads the result on the span
(`geom_brep::curve_pair::Span::read`).

Measured, three of the reads (`Sym<Interval>`; a circle of radius
1.22 mm about `(-1.5e-3, 0, 0)`, axis `z`; two parameters whose
brackets are 6e-5 and 5e-5 wide):

- the point handed to the read is
  `x ∈ [-4.12e-3, -9.7e-4]`, `y ∈ [-7.63e-3, 2.76e-3]`,
  `z ∈ [-7.7e-4, 7.1e-4]`: 3.2 mm by 10.4 mm by 1.5 mm, a box that
  holds the circle's centre and most of the circle;
- its foot's parameter on the circle reads `[-24.9, 27.4]`,
  `[-26.7, 29.8]` and `[-21.7, 30.5]`: eight turns;
- the gap then reads `[0, 9.76e-3]` and the clearance `[0, 6.89e-3]`,
  both undecided, and the read refuses naming `curve_carrier_gap`.

All 192 such reads on the drive end that way (every `Foot::on_carrier`
call the drive makes on a circle whose clearance is not decided
positive), and each puts a gap and a clearance escalation on its
node's log. The same graphs read at single members of the box (with
the angle's hulls read as hulls, a diagnostic) give a gap of 0.18 to
3.2 mm, never near the band
(`work/sym/a-margin-over-a-hull-declines-the-point-reading-and-climbs-to-nothing-where-every-member-reads-it-definite.md`),
so the point is not on the edge at any sampled member and the
undecided reading is the box's width.

Not traced: which step makes the width. Inferred from the values: the
point's box reaches the circle's centre, so its angle reads the whole
window (`geom::Azimuth::near`), the carrier's point at a whole window
is the whole circle, and the ray's foot of that is as wide as the
circle; each further round reads the last one's width. `geom`'s own
foot keeps each polish iterate a point for this reason
(`crates/geom/src/curves/on_carrier.rs`, module doc: "An iterate held
as an enclosure would carry that width into every later step and
compound it"); these alternate feet hold enclosures.

The seed's own width, before the feet, was not printed. PR 7724's body
measured the ray's start at 0.57 mm by 1.21 mm over a 0.1 mm box and
named the fixed-ray unit
(`the-side-readers-ray-rides-the-body-it-reads-over-a-box`) for it;
whether that unit also covers these feet is for its owner to say.

- 2026-12-24 — P2, cost M, where it had no band: interval width that leaves a drive's edge readings undecided, on points that are never near the edge.

## Read 2026-12-26 (nothing run)

- Does each round read the last one's width? Yes, by reading. `passes`
  (`crates/topo/src/solid_contain/curved_edges.rs`) runs `FEET` = 8 rounds of
  `near = span.span().foot(r, near, band).seed()` and
  `r = ray.foot(carrier.eval(near))`, and `Foot::seed` hands back the foot's
  `t` as found. Neither `near` nor `r` is taken to a point between rounds.
- `Foot::seed`'s doc calls that value "a seed for a further search ... never
  the point's parameter", and `FEET`'s says that the count "is work, not
  soundness". So a seed taken to a point between rounds is likely sound for
  the clear answer only if the final `Span::read` still reads a whole
  enclosure; that was not worked through.
- The clear-first reading (`carrier.clearance(seed)`) is ahead of the loop, so
  only a point that it leaves open pays for this.
