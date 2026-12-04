---
id: a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner
kind: issue
title: A plane face's lens, two edges meeting tangent at both ends with both vertices in one cell (a plane touching a bore's rim), is read by no corner, so the pair refuses Departure
status: closed
opened: 2026-12-03
priority: P0
cost: M
branch: embedcorner/lens-second-order
closed: 2026-12-04
pr: 8188
---


## Finding

The residue of `a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth`
after the second-order arm (`embedcorner/second-order-arm`). A lens has no
corner to read: `corner_of` returns `None` where the two edges' two common
ends are both among the cell's local vertices.

## Evidence

Measured through the census door on `embedcorner/second-order-arm-measure`
(`TMP_GATE`), before and after the arm, unchanged:

- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`:
  every solid that refused still refuses `Uncertified { Departure }`, at
  edges (`6v1`, `12v3`, `14v3`, `9v7`, `16v1`, `15v3`, `22v1`) and at
  vertex `6v3`.
- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal`:
  the same, at edge `6v1` and vertices `6v3`, `2v1`.

That these exits are the lens and not a second cause beside it is read off
the parent row's trace (cells holding both vertices of the rim circle and
the touching ellipse), not re-traced on the arm's head.

## What a fix needs

A lens read at one of its ends with the other edge decided onto the read
edge's face side at second order (its height over the read curve's graph,
`H″ = b_O″ − g″·a_O′² − g′·a_O″`, decided toward the face and levered at
the tie's arm), the piece leaving each vertex taken separately (the spike's second pitfall: the hull of the rim circle's
parameters in the cell encloses `|C′|²` to zero).

Since PR 8097's delta fixes (`34f45b58c`), `departure` names such a pair
at the lens's vertex: where both parts are stuck together there, `lens`
types the refusal `Uncertified { Vertex(v), SecondOrder }` rather than
`Departure`. It is still a refusal: this row is the reading it waits on.

## Closed (PR 8188)

Traced on the arm's head (`embedcorner/lens-second-order-measure`, `TMP_LENS`).

The lens is each face's at the touch point `P`, whose two copies (two vertex
keys at one point) every cell near it holds:
- **the bore wall's crescent**: rim parallel and section ellipse, both from `P`
  round to `P`;
- **the cap and the section plane**: each holds its curve from `P` round to `P`,
  and the chord through `P` as two collinear edges.

Each is now read at a corner, its curve decided onto the straight side's face
side at second order from both ends (`lens_leaves`): on the cylinder from the
parallel or from the curve, on a plane from the line run on through `P`. The
lens solids are `Embedded`.

Two other shapes on the same witnesses are filed:
`two-faces-sharing-both-arcs-of-a-conic-through-a-touch-vertex-refuse-structural-at-once`
and `a-closed-curve-touching-a-face-at-a-vertex-shared-alone-is-read-by-no-corner`.
