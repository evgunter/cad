---
id: the-slotted-pyramid-floors-at-eps-1e-12
kind: issue
title: Main's slotted pyramid is refused at ε = 1e-12: the walk reaches the depth floor on pairs other than the needle's
status: review
opened: 2026-12-22
priority: P2
cost: E
branch: embedgate/pyramid-1e-12
pr: 9759
---

## Finding

Main's slotted pyramid
(`topo clearance::vertex_alone_rows::a_pair_beside_a_vertex_two_faces_share_alone_is_never_offered_to_the_verifier`)
is certified by the at-rest gate's whole-body ask at the default ε, 1e-9
and 1e-6, but refused at 1e-12: the walk reaches the depth floor, and the
floor reads as `EmbeddingUncertified` (about 50 s, local, CI's build
settings). The row allows the refusal at that leg and holds it to the
uncertified finding, never told it crosses.

The needle's corner, the default ε's cause
(`work/embedgate/the-gates-whole-body-ask-cannot-certify-the-slotted-pyramid-at-the-default-eps.md`),
is not where this leg ends; no piece of the pair below is ever presented,
so `sign_on` is never asked.

## Diagnosis

A probe on `first_order` and `clearance`'s depth floor (2026-12-22,
`CAD_TOLERANCE_EPS=1e-12`, CI's build settings; the row runs in 37 s)
reads one floor refusal: `Uncertified { 2v1, 6v1, Edge(4v1), Departure }`
at pair depth 61.

- `2v1` is the base plane `z = 0`, its frame exact. `6v1` is the needle,
  the slot's end face, normal `(0.894, 0, 0.447)`. They share the needle's
  base edge `4v1`, `(0.5, −s, 0)` to `(0.5, s, 0)`, `s = 10` bands
  `= 1e-10`: `2e-10` long, twenty bands.
- In all 258 `first_order` calls on the pair both sides answer
  `Unpresented::Local(None)`, at every depth to the floor. The needle's
  local boundary is all three of its edges with both base vertices `4v1`
  and `5v1`, in every cell; the plane's is the slot's end and sides
  (edges 2–4) at `4v1` or `5v1`.

Two causes, compounded.

1. **Conditioning, on the needle.** The needle's frame encloses its
   normal's `y` as `[−1.3e-6, 1.3e-6]`, and its `u_ref` as widely.
   `geom_brep::newell_plane` (production; the fixture's
   `test_support_fixtures::plane` calls it, here at `T = Interval`) sums
   `(p − centroid) × (next − centroid)` about an inexact centroid: terms of
   size one cancel to a `y` that is exactly zero, carrying about `1e-16`,
   normalized by the normal's magnitude, about `2s = 2e-10`. So the
   needle's vertices' chart places are smeared about `±1e-6`, its window
   with them, and no cell of it isolates a vertex at any depth (the floor
   cell at `u ≈ −2e-6` holds both base vertices, at `u ≈ ±1e-10`). A
   tighter evaluation of the same normal reads its `y` as zero.
2. **The depth floor against a twenty-band feature, on the plane.** The
   base plane's floor cell is at `2^-40` of its window's area
   (`DEFAULT_MAX_CELL_DEPTH`), halved evenly (`Axes::Metric`, the wider
   side), about `1.9e-6 × 3.8e-6`; the slot end's corners `4v1` and `5v1`
   are `2e-10` apart in `y`, so every cell near them holds the whole end
   edge with both its corners. The floor allows a `y` width of about
   `2e-12` halved on `y` alone, but the presentation names no axis
   (`Local(None)`).

## Fix

Ruled local by the orchestrator (2026-12-22):

1. `newell_plane`'s normal by the tightest evaluation over the polygon
   (the vertex cross product, or the like), keeping its `onehome` expect.
2. The plane presentation names the axis across a short edge it holds with
   both its ends (`Local(Some(axis))`), so the walk halves across it: a hint
   only, which a wrong choice spends depth on and never soundness.

A reading of a cell holding a whole short edge with both its corners, or a
different depth floor, stays closed unless these two do not certify the
pyramid at `1e-12`.

Fix 1 alone certifies the pyramid at `1e-12`, so the hint (2) is not
built: the ruling held it open only for the case where 1 did not certify.
`geom_brep::newell_plane` now sums the cross products about the
polygon's first vertex, `(p − p0) × (next − p0)`. Each term is exact in
the inputs' own differences, so no inexact centroid enters the sum. The
needle's normal then reads its `y` tight (about `1e-15` wide, not
`1.3e-6`), as does its `u_ref`. Its base vertices sit apart in its chart,
and the walk certifies the pyramid without reaching the floor. The
centroid is still the frame's origin; only the normal's sum changed.

Rows: `geom-brep newell::tests::a_needles_normal_is_read_tight_at_the_interval_lane`
(red on the centroid form). The pyramid row now asserts that the finish
certifies at every ε, 1e-12 included.
