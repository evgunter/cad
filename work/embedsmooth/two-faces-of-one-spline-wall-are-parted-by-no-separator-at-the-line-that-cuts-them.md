---
id: two-faces-of-one-spline-wall-are-parted-by-no-separator-at-the-line-that-cuts-them
kind: issue
title: Two faces of one spline wall are parted by no separator at the line that cuts them
status: closed
opened: 2026-12-24
priority: P1
cost: H
branch: embedgate/one-spline-wall-in-one-chart
pr: 10690
closed: 2026-12-24
---

## Finding

`topo::clearance::embedded` refuses a valid solid,
`Uncertified { arm: Departure }`, at an edge between two faces of one spline
surface. The solid is `topo::test_support::barrel_solid`: a spline wall that
closes, cut into two faces by two of its generators, between two planar caps.
Each wall face is embedded, by itself and beside the caps. The two together
are refused at the generator at `u = 0.3`, on the wall that bulges and on the
straight one (`straight_barrel`), at `f64`, ε 1e-9.

The false `Crosses` on the same body hid it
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

## Closed

PR 10690 reads the pair so (`injective::one_wall`). The barrel is `Embedded`
with every face asked, at the seam tests' cuts, in either channel, and the
straight wall with it
(`crates/topo/tests/a_face_across_its_walls_seam_is_embedded.rs`). The overlap
and the fold are refused on two cells
(`crates/topo/src/clearance/one_wall_rows.rs`). The barrel whose rims are
split on the seam is refused still, for its caps' run
(`a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run`).
