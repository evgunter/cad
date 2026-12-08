---
id: main-red-the-cross-mirror-image-rows-do-not-complete-at-1e-12
kind: issue
title: At ε = 1e-12 the meeting rods' cross mirrored across a generic plane does not complete its rows, so a_nodes_corners_hold panics before it asks
status: closed
closed: 2026-12-05
opened: 2026-12-03
priority: P0
cost: E
---

## Finding

Found by `embedchart/nodes-union-repin` on 2026-12-03. Not traced.

Run as `CAD_TOLERANCE_EPS=1e-12` on main `14f4777fc` (dev profile,
opt-level 1),
`self_intersection_proves_injectivity::a_nodes_corners_hold` (and `a_nodes_lens_refuses_at_second_order`, which builds the same mirrors)
panics in `mirrored_across` before any verdict is asked:

> the mirror image's rows complete: [Pcurve { finding: Certify {
> half_edge: HalfEdgeKey(54v1), error: Escalated { check: Envelope,
> sample: 0, cause: Indeterminate { margin: MarginDiag(Enclosure { lo:
> 0.0, hi: 1.2348724223173696e-12, … }) } } } }]

The row builds every pose of an operation before asking any of them,
so the first mirror built on the grid fails it, the `∩` of
`node_operations` at either scalar (measured before the row split
in PR 8129). The row passes at default ε and
at `1e-6`. This is the cone cuts' 1e-12 shape
(`work/pcert/an-interval-base-cut-of-a-cone-does-not-build-at-1e-12.md`,
`the-mirror-of-a-split-cone-escalates-its-pcurve-envelope-at-1e-12`):
an `Envelope` margin at about 1.2 × the band.

Owed: whether the row should skip an unbuilt mirror at `1e-12` loudly,
as the cone rows' `twin` does, or the mirror's pcurve envelope should
certify there. That is PCERT's ground if it is the band.

## Closed

Green on main at `ε = 1e-12`; nothing to pin. On 2026-12-05 the hosted
probe run 47580043063, on main `187e778503` at `CAD_TOLERANCE_EPS=1e-12`
with the slow set, ran
`self_intersection_proves_injectivity::a_nodes_corners_hold` and
`a_nodes_lens_is_parted_by_its_pencil` (the lens row's present name),
and both passed: every mirror the rows build completes its rows
there. So no skip went in, and no PCERT row was filed. The merge between
`14f4777fc` and `187e778503` that greened it was not bisected. If this
mirror refuses at `1e-12` again, skip it the way the cone rows' `twin`
does in that file, and file the refusal on PCERT beside
`the-mirror-of-a-split-cone-escalates-its-pcurve-envelope-at-1e-12`.
