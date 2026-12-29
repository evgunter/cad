---
id: two-faces-of-one-spline-wall-are-parted-by-no-separator-at-the-line-that-cuts-them
kind: issue
title: Two faces of one spline wall are parted by no separator at the line that cuts them
status: closed
opened: 2026-12-24
priority: P1
cost: H
pr: 10576
closed: 2026-12-28
---

## Finding

`topo::clearance::embedded` refuses a valid solid,
`Uncertified { arm: Departure }`, at an edge between two faces of one spline
surface. The solid is `topo::test_support::barrel_solid`: a spline wall that
closes, cut into two faces by two of its generators, between two planar caps.
Each wall face is embedded, by itself and beside the caps. The two together
are refused at the generator at `u = 0.3`, on the wall that bulges and on the
straight one (`straight_barrel`), at `f64`, ε 1e-9.

The false
`Crosses` on the same body hid it
(`a-face-across-a-closed-spline-walls-seam-is-read-as-crossing-itself`), and
it has nothing to do with the seam.

It is P1 because the body is valid and every solid with a spline wall cut
along one of its lines holds such a pair. On `embedgate/gate`, whose finish
asks the question, three tests stay red for it: the volume tests of
`crates/topo/tests/a_face_across_its_walls_seam_at_rest.rs`.

## What was traced

On the straight wall, cut at 0.3 and 0.95, down to cells 8e-6 wide in `u`:

- Both faces are presented, each with its side on the shared generator: one
  over `[0.3, 0.300003]`, the other over `[0.299988, 0.3]`.
- No separator parts them. The planes of `planes_through`
  (`crates/topo/src/injective.rs`) are built through a line or a conic edge,
  and hold a spline edge's plane only to the band. The generator is stored as
  a spline curve. Why each other separator fails was not traced.
- Tier 3 keeps no class for the edge: a tangency beside a spline face is not
  carried across its spans
  (`a-tangency-beside-a-spline-face-is-not-carried-across-its-spans`).
  Granted `Seam` by hand, the pair is refused all the same, so the class is
  not the cause.

## Fix

Read the two faces in the one chart they share. The monotone arm already
shows a spline chart one to one over the hull of two cells of one face. Where
it does so for a cell of each face, in one lap of the chart's cover, a point
the two cells have in common is one point of the chart. Where each face's
part of its cell is decided on its own side of an iso line their shared edge
lies on, that point is on the line.

- The two faces name one surface by its key.
- An edge that is no iso line of the chart is not read so.
- A hull too wide for the arm splits, as a face's own pair does.

## Done when

The barrel is `Embedded` with every face asked, at the cuts its seam's tests
use, and a straight wall in two faces with it. Two faces of one wall that
overlap past their line by 3 ε are refused, and so is a wall that folds over
the hull of two cells neither of which folds.

## Closed 2026-12-28

Main reads the pair. On main `8bc90969ef` with PR 10576's window it was refused
`Departure`; on `405b44efc9` with the same window it is `Embedded`, at the
five cuts tried, in either channel, on the bulging wall, the straight one and
one that turns a corner at its seam. Which change between the two did it was not
traced; PR 10808, which reads a spline wall's seam to its end by the wedge
there, is the likely one. The rows are
`the_two_faces_of_one_wall_are_embedded_at_their_generators` and
`a_solid_whose_wall_closes_is_embedded`
(`crates/topo/tests/a_face_across_its_walls_seam_is_embedded.rs`).

One face on both sides of its cut is still refused:
`a-face-wrapped-once-round-a-closed-spline-wall-is-refused-at-its-own-cut`.
