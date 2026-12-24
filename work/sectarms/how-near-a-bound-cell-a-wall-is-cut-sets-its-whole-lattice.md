---
id: how-near-a-bound-cell-a-wall-is-cut-sets-its-whole-lattice
kind: issue
title: A spline wall cut an ulp past a cell of its curvature bound asks gigabytes of lattice, and the mesher aborts
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: M
refs: [row-raised-bands-cost-grows-with-the-band-spread, a-trim-image-an-ulp-past-its-walls-domain-grows-the-cell-candidates-without-bound]
---

Found by the reviews of PRs 10281, 10291 and 10365, and older than all three.

A round loft through radii 1, 1.3, 1 cut at `z = 0.5` builds with the right
volume, and `mesh::tessellate` of the part below at δ = 1e-2 aborted the
process on a 2.7 GB request. It was not one height only: the part below
`z = 0.500001` took 90,542 triangles a wall, and below `z = 0.500000001`
2,874,136, against 2,450 at 0.45.

**The cause.** A rational wall's second derivatives are bounded on sixteenths
of each knot span (`geom_brep::patch_bound::RATIONAL_CERT_SPLITS`), and
`nurbs_cert::NurbsCellGrid::band_schedule` lays one band of the lattice
between two of those lines. The rim's image at `z = 0.5` strays 4e-16 past
`v = 1/2`, so the trim box left a band that tall. The CDT's one plane was the
geometric mean of the extreme band aspects, so a band of aspect near 1e14 moved
it by about 1e7, and every other band then took that many times its rows. Each
axis's count was under `sizing::MAX_COUNT` and nothing capped their product.

**The fix.** A strip that the trim leaves past a cut has no say in the plane
while its one row is under the clearance share of the row beside it
(`nurbs_cert::is_trim_strip`), and its nodes, which lie on the cut, keep the
clearance of the band beside it (`nurbs_cert::BandSchedule::clearing_step`): in
a clearance of its own height it laid them a rounding under the rim, and at 7/16
28 of the wall's triangles faced into the body. A spline wall's lattice is
capped before it is made (`sizing::capped_product`).

A thin band *between* two others, from two knots close together, still counts:
that is `row-raised-bands-cost-grows-with-the-band-spread`, which now refuses
typed where its lattice would pass the cap.
