---
id: a-head-across-a-crease-or-a-seam-is-cut-to-it-by-halving
kind: issue
title: A head that crosses a crease or a spline's seam finds it by halving, in about fifty pieces, and one on an edge of uneven speed is certified in up to hundreds
status: open
opened: 2026-12-23
priority: P3
cost: E
---


A head is cut before anything is certified where one stratum is guessed to
give way to the next: the face's vertices, its trim, and where the edge runs
off the face (`course`, `crates/topo/src/clearance/part_distance.rs`). Three
places that part a path of the chart are not guessed, and a head across one
is halved down to it:

- a crease of the face, where the chart's partials jump
  (`path_rows::a_head_ends_where_a_spline_face_does_and_not_at_a_seam`, the
  roof: 51 pieces);
- a closed spline's seam (the tube of the same row: 52 pieces);
- a crease of the edge itself, a knot where its curve turns
  (`path_rows::a_head_ends_at_its_first_leave_whatever_is_guessed`, 21 to 23
  pieces).

It costs time and no verdict. None is met on the first bodies of the demo
tour, where no head reads twenty pieces.

**What would mend it.** Each place is known without a search: a crease is a
knot, of the face or of the edge, and a seam is the end of the domain. The
edge's own knots can go into the course as they are. The face's need the
parameter where the foot crosses the knot, by a bisection of the foot's
chart place in plain values.

## An edge of uneven speed

A path of the chart runs between its two places at an even pace
(`path_beside`, `crates/topo/src/clearance/part_distance.rs`), and the edge
may not. So a piece stands off its path by a term that grows as the square of
the piece's length, along the edge itself, and the head is certified in
pieces short enough to bring that under the level, however well its end is
guessed.

Measured on 588 straight heads over the unit cube's top face (at ε `1e-9`,
from a corner, a side and the middle, seven headings, seven rises, either
end), as lines and as quadratics whose speed runs from 1.6 to 0.4 of their
mean, against the search by halving that the guess replaced. The pieces a
head, on the uneven ones:

| rise | by the guess | by halving |
|---|---|---|
| 0 (in the plane, read whole) | 6,242 | 6,262 |
| 1e-6 | 527 | 641 |
| 1e-4 | 9 | 95 |
| 1e-2 and steeper | 1 to 2 | 83 to 90 |

An even one reads one or two at any rise.

**Cutting smarter does not mend it.** A failed piece cut at once into as many
parts as the square root of its bound over the level asks for, up to eight,
read 171,156 pieces over the whole set against 307,428, in 17 s against 25, and
up to four 208,516. A crease then costs half as many pieces again (91 on a
bump), since beside one the term grows as the length and more parts are read
than are of use.

**What would mend it** is a path at the edge's own pace: the map from the
edge's parameter to the chart's segment a quadratic whose second derivative
follows the edge's, and the bound read off the second derivatives, which cancel
there. The enclosures of the first derivatives do not: each is a box, and what
is left of two that turn together is as wide as either. That is a new bound
beside `longest_between`, and wants enclosures of a spline's second derivative
over a range.
