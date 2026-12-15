---
id: a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure
kind: issue
title: A concave crease between a cylinder and a plane beside a seam's vertex refuses Departure once the seam is read
status: dispatched
branch: embedchart/concave-crease
opened: 2026-12-10
priority: P0
cost: M
refs: [no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth, the-departure-arm-refuses-valid-bodies-at-the-merged-gate]
---

## Finding

Measured by EMBEDSMOOTH's lane `embedsmooth/tangent-seam` (2026-12-10),
release, with a temporary probe calling `topo::clearance::embedded` on
the bodies of `crates/editor-core/tests/intent_s6_d_tangency.rs` and
`intent_s6_e_traced_on_a_face.rs` (30 readings). Once a pair across a
`Seam` is read at second order (`seam_parted` in
`crates/topo/src/injective.rs`), no reading refuses across a seam, but
none goes Embedded either. Each now refuses `Uncertified { Departure }`
across a different edge:

- **Cylinder/Plane across a `Crease(Concave)`** near the seam's vertex,
  the bulk: `7v3 × 8v3` across `14v3` near vertex `11v1` (the departure
  refining the second face to the depth floor); `3v1 × 11v1` across
  `12v3`; `4v1 × 11v1` across `11v3`; `3v1 × 10v1` and `4v1 × 10v1`
  across `10v3`; `3v1 × 8v7` across `22v1`.
- Plane/Plane at vertex `8v1`.
- Plane/Cylinder across a `Crease(Convex)` at `21v1`.

Not traced further. The cylinder's cell beside the seam's vertex is the
reflex-corner cell of
`a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero`,
so where the cell is presented, and whether the carrier arm
(`creased`) offers a sign on its corner piece, is the first thing to
read. These are gate-only refusals: the tests pass on main.

## Measured on the gate's landing census (2026-12-15)

The EMBEDGATE landing census of the at-rest gate covered the `sweep::all`
tests that PR 9341's closure run (run 49464544852) never reached. Each
test below is green on main `adb627477f` and red on `embedgate/gate`
`9c2e89f274`, run in CI's closure config (`--profile ci`, opt-level 1).
So each one is a **gate-landing blocker**. The pair was read off the
refusal. Kinds and edges come from a probe that was measurement only,
at the gate's refusal, on the first refusing body. This row's priority
is left as it is.

- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal`
  (`crates/sweep/tests/common/bores.rs:108`, tilt 0.2, azimuth 0, s = 1)
  is refused `Uncertified { 1v9, 2v5, Edge(6v1), Departure }` at the
  split's finish (`ResultNotAtRest`). That is Cylinder `1v9` against
  Plane `2v5` across the bore's rim circle `6v1`, where the splitting
  plane touches the rim at its seam. EMBEDCORNER's closed
  `a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner`
  and `a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth`
  name this test. Placed here by shape: a cylinder against a plane,
  across a circle, beside a seam. Whether the rim is read as a concave
  crease was not traced.
- **The closest owner, unconfirmed:**
  `verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms`
  (`crates/sweep/tests/verbs_germarms.rs:622`, pipe ∪ bar). It is
  refused `Uncertified { 4v1, 10v3, Edge(13v3), Departure }`, Cylinder
  `4v1` against Plane `10v3` across circle `13v3`, and on a second body
  `Uncertified { 1v1, 10v7, Edge(32v1), Departure }`, Plane against
  Cylinder across circle `32v1`. Whether a seam's vertex is beside these
  edges was not read.
