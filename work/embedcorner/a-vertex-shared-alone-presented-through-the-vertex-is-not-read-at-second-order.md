---
id: a-vertex-shared-alone-presented-through-the-vertex-is-not-read-at-second-order
kind: issue
title: The second-order arm at a vertex two faces share alone reads a corner at the vertex only; a face presented by a side running through the vertex (Zero::Through) is left undecided
status: closed
opened: 2026-12-04
priority: P1
cost: M
branch: embedcorner/zero-through
closed: 2026-12-04
pr: 8190
---


## Finding

`injective.rs`'s `tied_side` reads a face at a tied vertex only where it is
presented with its corner there (`Zero::Point`). A face presented by a side
running through the vertex, on a line or circle edge (`Zero::Through`), is
not read, so `tied_parted` leaves the pair undecided. The pair then splits,
and some cells reach the depth floor as `Uncertified { Vertex, Departure }`.

## Evidence

Measured on `embedcorner/second-order-arm-measure` (`TMP_TIED`), on the
frozen head of PR 8142 (`04fefe7f4`):
`a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose`.
- Pairs that stay undecided:
  - `4v1` × `12v1` at `8v1`;
  - `3v1` × `8v3` and `3v1` × `9v3` at `11v1` and `5v1`.
- Both faces, or one of them, present as `Zero::Through`.
- With the arm on, 16 of that body's door asks move from refused to
  `Embedded`; 56 still refuse.

## What a fix needs

Accept `Zero::Through` in `tied_side`. The side's image passes through the
vertex, so read the two tied side-curves on both sides of it: their slopes
at the vertex's place on the side, and the second-derivative difference
over each side, decided toward tier 3's side. The argument is
`tied_parted`'s own.

## Closed

PR 8190: `tied_side` reads a side through the vertex as its two arms
either side of the vertex's place on it (`Presented::place`). On the
witness, all 56 asks that refused move to `Embedded`; nothing moves
from `Crosses`.
