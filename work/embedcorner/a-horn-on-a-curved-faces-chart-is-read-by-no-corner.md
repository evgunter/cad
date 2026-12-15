---
id: a-horn-on-a-curved-faces-chart-is-read-by-no-corner
kind: issue
title: A kept horn on a curved face's chart, two of its edges leaving a vertex along one ray, is read by no corner, so a cell holding it is unpresented at every depth
status: open
opened: 2026-12-03
priority: P2
cost: M
---


## Finding

E7 promises second order where a face's two edges leave a vertex along one
ray (`docs/ERROR-DESIGN.md`, the local certificates). In `injective.rs`, a
corner of two curved edges reaches `graph_read`'s corner step through
`reading` (`Reading::Curve`). There the other edge, curved, is read with the
curve as one run (`curve_onward`), and only on a chart with no periodic
axis. A horn's two edges leave the vertex the same way, so they form a cusp
and no graph, and `curve_onward` reads none. On a cylinder's, cone's,
sphere's or torus's chart the corner is unpresented at every depth.

On a plane the same cells are read by the first-order readings once the
strut below the horn is read at second order. PR 8142 measured this: a horn
reading built there certified nothing the census door did not already
certify, and was dropped. That says nothing of a curved chart.

## Evidence

None measured. Every horn among PR 8142's witnesses is a plane cap's
(`embedcorner/second-order-arm-measure`, `TMP_ARM`). This row was filed from
the code at `5390a52f0`, deleted with the horn reader at `03e5df4c5`, and
restored by PR 8142's fix pass (review B, M5): its finding never depended on
that reader.

## 2026-12-07: a plane cap's horn the census door refuses (`embed/contact-depth`)

Measured on `embed/contact-depth` @ `eaa7152b4d` (gate profile,
`f64`, default ε, the verdict door `band_open_mixed_chain::door_in_every_pose`),
so the plane case above is not always read either.

- **The body**: a brick `(0, 2) × (0, 2) × (0, 1)` joined (`topo::union`)
  to a cylinder of radius 1 about `(0, 1)`, `z ∈ [−1, 0]`, four arcs
  (`sweep::test_support::cylinder_of_arcs_at(4, 1.0, (0, 1), −1, 1)`),
  tangent to the brick's `y = 0` wall along the `z` line through the
  origin. Builder: `crates/sweep/tests/contact_depth_bodies.rs` (an
  `#[ignore]` measurement on the branch's probe, not committed):
  `CONTACT_DEPTH=1 cargo nextest run -p sweep --test all --run-ignored all -E 'test(/contact_depth_bodies/)' --no-capture`.
- **The verdict**, in all four poses (as built, turned about a generic
  axis, mirrored, a hundred units off):
  `Refused(Uncertified { a: 6v1, b: 8v1, shared: Vertex(11v1), arm: Departure })`.
- **The corner**: face 6v1's edges 5v1 and 13v5 both leave vertex 11v1
  (the origin); the probe's corner log reads their tangents away from it
  one ray (`cos = 1 ± 3e-15`): a horn. By the geometry it is the piece of
  the brick's floor outside the cylinder's cap, bounded by the wall's foot
  along `+x` and the rim leaving the origin along `+x`; that 6v1 is that
  face is not traced by key.
- **The tie beside it is read**: the brick's wall and the cylinder share
  11v1 alone; tier 3 keeps the tie (edges 1v1 and 16v1), and
  `tied_parted` reads that pair (3v1 × 12v1): slopes about `1e-16` at the
  vertex, bends 1 and 0. The refusal is the horn's pair, not the tie's.
- **Not traced**: whether tier 3 classes anything on 5v1 or 13v5 at 11v1;
  what the corner presentation reads there (which `Reading`, and why the
  plane's first-order readings do not part 6v1 from 8v1); what face 8v1 is.
