---
id: a-rational-spline-faces-certificate-is-built-again-at-every-tessellation
kind: issue
title: A rational spline face's certificate is built again at every tessellation, a warm memo hit included, and takes seconds
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: M
---


## The finding

A body with a rational spline wall (a loft or a sweep whose section holds
an arc, a very common part) takes seconds to mesh, and the time hardly
depends on δ. Release build, 4 vCPU, cold, median of three, δ the body's
diagonal over 1000 and over 3000 (about the viewer's starting δ on a part
of 100 to 300 mm):

| tour body | rational walls' share of the body | diagonal / 1000 | diagonal / 3000 |
|---|---|---|---|
| `teapotvessel` | 16 spline faces | 5170 ms, 39k triangles | 4498 ms, 95k |
| `lily_leaf_a` | two lens walls | 3402 ms, 24k | 3682 ms, 59k |
| `lily_sepal_a`, `_b`, `_c` | two lens walls | 1600 to 1700 ms | about 1370 ms |
| `lily_leaf_b`, `_c` | two lens walls | about 860 ms, 6k | 800 to 900 ms, 15k |
| `twisted_loft` (integral, for scale) | | 45 ms, 76k | 141 ms, 222k |

The viewer meshes again every body that an edit changes, on its index
worker, so this is how long the picture lags each edit of such a part.

## The cause, read in the code

`mesh::nurbs_cert::nurbs_cell_bounds` asks
`geom_brep::patch_bound::patch_cells_across_creases` for the face's cell
table from nothing, on every `tessellate` and `tessellate_with`. The
rational arm reads each knot span on 16 × 16 pieces
(`RATIONAL_CERT_SPLITS`) in interval arithmetic.

- **Nothing holds it.** `tessellate_impl` makes a new `FaceBounds` for
  each call, though the table is a function of the surface alone.
- **The patch memo does not spare it.** The chord pass fills the table
  (`face_bound`) before any face's memo is consulted, so a body meshed a
  second time unchanged should pay it again.
- **It is filled serially**, ahead of the per-face parallel map.

How the seconds divide between this table and the rest is to be measured
first.

## Two precedents

`geom_brep::offset_meters::chart_arm_cells` holds a chart's cells in a
memo keyed by the chart (PR 10836), and a curve holds its speeds by knot
span, shared by its clones (PR 10528). `NurbsSurface` already holds
`OnceLock` caches of its own.

## Done when

- a face whose surface did not change pays nothing for its certificate on
  a second tessellation, and an edit pays only for the walls it changed;
- the cold table costs a small fraction of what it does now, or what is
  left is shown to be what the certificate costs;
- `mesh`'s hosted criterion bench has a row with a rational spline wall.
  It has a torus and a washer today, so nothing would have shown this.

## Closed

The table was the whole cost: on `lily_leaf_a` 4126 ms of table against a
3584 ms call, and a warm memo spared none of it. It is now held for the
process under the chart's own numbers
(`geom_brep::patch_bound::chart_sups`), it holds the five norms the mesher
reads and forms nothing else, and its knot span cells run in parallel.

Release, 4 vCPU, a two-walled lens loft with that leaf's cell count
(25 stations, 11264 cells) and one of 9 stations (3072), the same bytes of
mesh before and after at four δ:

| loft | before, every time | first | again |
|---|---|---|---|
| 25 stations | 3.3 to 4.5 s | about 0.58 s | 2 to 45 ms |
| 9 stations | 0.8 to 1.3 s | about 0.17 s | 1 to 30 ms |

`tessellate/lens_loft/{first,again}` are its rows in the criterion bench.
What is left of a first bound is
`work/tesslane/a-rational-walls-first-bound-still-takes-half-a-second.md`.
