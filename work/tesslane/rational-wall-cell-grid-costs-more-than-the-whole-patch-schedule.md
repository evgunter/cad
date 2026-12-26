---
id: rational-wall-cell-grid-costs-more-than-the-whole-patch-schedule
kind: issue
title: on rational skinned walls the per-cell grid builds more cells than the whole-patch schedule (held < 1)
status: closed
opened: 2026-10-02
closed: 2026-12-26
priority: P1
cost: M
---

Met while giving the tour lily's swept leaves lanceolate sections
(`demos/tour/src/lily.rs`, SHOW unit `lily-lanceolate-blade-sections`):
a lens of two arcs, swept along a nine-station spine and skinned at
degree 2 along the path, so every lateral wall is a RATIONAL patch.

## What the sweep reads

The committed baseline's rows for the two leaves
(`docs/tess-budget-data/tess-budget-baseline.csv`), per lateral wall:

| face | triangles | cells | grid_cells | patch_cells | span_opt_cells |
|---|---|---|---|---|---|
| `lily_leaf_b` 2 | 3878 | 1792 | 2016 | 630 | 1792 |
| `lily_leaf_b` 3 | 2534 | 1792 | 1344 | 408 | 1792 |
| `lily_leaf_c` 2 | 3642 | 1792 | 1904 | 493 | 1792 |
| `lily_leaf_c` 3 | 2298 | 1792 | 1232 | 297 | 1792 |

`tess-lint` reports `held` (`patch_cells / grid_cells`) at **0.3×** on
both scenes: the shipped per-cell grid builds about three times the
cells the retired whole-patch schedule would, on the same
certificates. Everywhere else in the corpus `held` is the TESS-SPAN
gain, at or above 1; the teapot's rational spout walls are the other
place it falls below (0.7× on the sweep this was measured beside).

## The mechanism, as the columns show it

`cells` is 1792 = 7 knot spans × 16 × 16: the rational arm's bound is
assembled on the cells of `patch_bound::RATIONAL_CERT_SPLITS`
refinement (`mesh::nurbs_cert::nurbs_cell_bounds` says so), and the
per-cell grid sizes each of those cells on its own. `span_opt_cells`
equals `cells` on every row — the cheapest split per cell is ONE
division per cell — so the per-cell schedule is floored at the
refinement's cell count, whatever the surface needs. The whole-patch
schedule, sized by one sup over the face, needs 297 to 630.

So on a mildly curved rational wall the per-cell grid's floor, not
its curvature, is what the triangles pay for. A polynomial wall's
cells are its raw knot spans (six on the kite leaves these replaced),
which is why the floor never showed.

Related: `work/tesslane/C23.md` asks whether `RATIONAL_CERT_SPLITS` and
`geom`'s `RATIONAL_METER_SPLITS` are one schedule at 16 — the same
constant whose cell count is this row's floor.

## What would close it

Not this lane's to choose. Two shapes the numbers suggest: let the
per-cell grid merge cells whose own steps exceed the cell (a cell
needing a fraction of a division donates it to its neighbours), or
size a rational face by `min(per-cell, whole-patch)` since both are
certified. Either restores `held ≥ 1`.

## Cost today

The two leaves went 454 and 384 triangles (kite) to 6468 and 5992
(lens), with `total` slack 30.8× and 31.8× against the corpus's
other Hessian-sized scenes' 16–29×. Not a budget blow-up the scene
should be coarsened for; recorded so the floor has a row.

## Moved to TESSLATTICE (the NURBS lattice: its share, its rows and cells, and what it costs on swept and lofted walls) (2026-10-28)

Cut out of TESS by its semantic-seam split (`work/README.md`, Track size) when TESS measured 146 budget points against 30. Moved by `git mv`; the id and body are unchanged.

- 2026-11-02 — moved from TESSLATTICE to TESSSIZE by `git mv` when TESSLATTICE merged into TESSSIZE, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and TESSLATTICE had fallen far under it).

- 2026-11-14 — moved from TESSSIZE to TESSLANE by `git mv` when TESS and TESSSIZE merged into their successor TESSLANE (`docs/doc-ledger/tess-and-tesssize-leave-the-tracker.md`), id and body unchanged.

## Merged from `rational-pieces-force-rows` (2026-12-24)

The same floor seen on a lofted wall: `v_cuts` holds the 16 dyadic reading pieces of a single degree-1 span, and `NurbsCellGrid::band_schedule` lands a row on every cut, so the lane emits 16 rows where the whole-patch step asks for 7, about 2.3 times the triangles.

The direction it gave: `v_cuts` means both "where the bound is read" and "a mandatory row", and only the first is needed. Let rows skip reading cuts (`NurbsCellGrid::cert` already handles boxes that straddle cells), or coalesce pieces of equal bound before scheduling. Witness: the triangle count on a lofted rational wall at fixed δ falls, the falsifier stays green, and crease cuts (multiplicity at least the degree) still force rows.

- 2026-12-26 — **Re-banded P1** (TESSLANE orchestrator; Ev, in chat: whatever would be likely to cause a perceptible lag in a very common situation is P1 at least). Every loft or sweep with an arc in its section has such a wall, and it emits two to three times the triangles that its certificate asks for, which is paid in meshing, in upload and in every frame drawn.

## The witness left the tour (DEMOS, 2026-12-26)

`lily_leaf_b` and `lily_leaf_c` are swept along their arc by `path_sweep` now (PR 11511), so their walls are tori and no rational skin, and the table above is of the scene before that. **The three sepals are the witness that is left**: in the nightly's release-budget sweep (run 51902506956) `lily_sepal_a` reads `held` 0.5x and `split` 0.8x, 8,725 of its 8,774 triangles on its two rational walls. `lily_leaf_a` reads `held` 0.9x, on 24,718 triangles.

## Closed (2026-12-26)

A cut of the cell table is where the bound is read, and only a crease is a
line of the lattice. The bands are the runs of cells that lay the fewest
nodes (`nurbs_cert`, `Run::banded`). The boundary's chords were the other
half: they were held to the face's one worst step, and are now held to the
steps of the rows of cells that they run beside.

Triangles at a delta of 1e-1, 1e-2 and 1e-3:

| body | before | after |
|---|---|---|
| a lens-section leaf (nine stations) | 602, 2194, 7560 | 32, 406, 3734 |
| a round lofted straight | 980, 3308, 10508 | 108, 316, 2604 |
| a round lofted to half its radius | 5316, 21556, 72084 | 220, 3796, 33780 |

No wall of these has more cells than the whole-patch schedule, so `held` is at
least 1 (`mesh`'s `spline_wall_counts` pins that, not the counts).
