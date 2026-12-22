---
id: a-thin-cap-clipped-by-a-third-face-meshes-nearly-flat
kind: issue
title: A thin cap clipped by a third face meshes nearly flat
status: open
opened: 2026-12-04
priority: P2
cost: M
refs: [the-mesh-cures-a-side-two-faces-can-both-make-three-ways, a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it]
---

## Finding

A cap of a ball thinner than δ that also meets a third face meshes positive but nearly flat: down to 0.014 of its volume where main returns 0.78 of it. PR 7573's join splits, beside the side two patches both make, the sides of a triangle all of whose corners are chord points the face shares with one face across, where that face has such a triangle back (the pair trigger, `mesh::join::census`). One corner on the third face's arc puts a sphere patch of rim points out of its reach.

**Why P2, not a defect of PR 7573.** `crates/mesh/README.md` (PR 7592, decided 2026-12-04): "δ does not bound volume. Once δ times a body's area reaches its volume, a mesh within δ of every face may enclose nothing". These caps are such bodies, every cell meshes and passes `check_mesh`, and none is refused or non-positive. Ev took that answer after these nearly flat caps were described on PR 7592 ("a thin cap clipped by a third face comes back positive but nearly flat and passes a sign check"). What is lost is volume that main's in-lane rule kept and that the mesher does not owe.

## The family, as constructed

`ball_poled_y(1, origin)` less `brick((bx, 2), (−2, 2), (−2, 2))` for bx 0.5, 0.2 and 0.8, and that body for bx 0.5 less `brick((−2, 2), (−2, 2), (0.5, 2))`; each met with the half space `n·p ≥ 1 − h`, `n = dir(lat, az)` as `sweep`'s `snowman.rs` spells it; h 0.003, 0.01, 0.03, 0.08; lat 40 to 88 by 6, −50, −70; az 0, 20, 90, 300; δ 10⁹, 1, 0.3, 0.1, 0.03, 0.01, 0.003, 0.001; cells of fewer than three faces dropped; the reference is main's own mesh at δ 10⁻³. 246 bodies, 1,968 cells, ε 10⁻⁹.

| (main at `080fefddfe`) | under 0.02 of the body's | < 0.05 | < 0.10 | < 0.25 | under half of main's | least / body | least / main | refused, ≤ 0 |
|---|---|---|---|---|---|---|---|---|
| main | 0 | 0 | 0 | 21 | – | 0.197 | – | 0, 0 |
| the split off | 3 | 21 | 28 | 149 | 145 | 0.014 | 0.018 | 0, 0 |
| the pair trigger (PR 7573) | 3 | 20 | 26 | 138 | 133 | 0.014 | 0.018 | 0, 0 |
| H1: a side both of whose ends the face shares with one face, every face | 0 | 0 | 0 | 21 | 34 | 0.197 | 0.381 | 0, 0 |
| H2: H1 where the face across has such a side back | as the pair trigger, cell for cell | | | | | | | |
| V2: H1 on curved faces, in place of the pair trigger | 0 | 0 | 0 | 21 | 34 | 0.197 | 0.381 | 0, 0 |
| V3: V2 on sides of a triangle all of whose corners are shared points | as V2, cell for cell | | | | | | | |

H1 and H2 were measured on main at `985009a7b7`, the rest at `080fefddfe`; the pair trigger gives the same table on both. Its two-face class (636 cells) is cured: none flat, negative or refused, least 0.363 of main's.

## Why each wider form does not land

- **H1** cures the family and the class (least 0.782 of main's on the 636-cell two-face class) but splits every plane's diagonals whose ends lie on one curved neighbour: +160 % plane triangles over `mesh` (+4.1 % of all), eleven rows red, the whole frustum at δ 2·10⁻⁸ refusing `UnresolvedWinding` where it meshed, and no volume gained (a plane piece lies in its triangle).
- **V2** and **V3** cure it too and cost +0.01 % and +0.02 % over `mesh`, but +7.02 % and +7.07 % over `sweep`'s meshing modules, against the condition of about 1 %, with no outcome flip. The cost is two arms of main that lay whole patches on their boundary points with no thin region: `spheres_crossing_off_every_edge`'s trimmed sphere faces beside a pole (15,998 → 47,992 and 31,427 → 94,279 triangles, +22 % of that module) and `bisector_nodes`' trimmed cylinders, which the rowless arm lays on boundary points alone (118 → 178 a face, +5.5 %). Without `spheres_crossing_off_every_edge` the overhead is +0.26 %.

## The cells the trigger reaches in part

Box 0.2, height 0.03, azimuth 90°, at latitude 76° (δ 0.1 to 10⁹) and ±70° (δ 0.1): 0.434 of main's volume under the pair trigger and every wider form alike. At latitude 76° the cap's rim nears the box face tangentially and the chord pass lays 1,081 rim points even at δ 10⁹. The lane lays the sphere on them alone: 975 of 1,082 triangles all-rim, one interior point at 0.0003 above the cap's plane (the cap is 0.03 high). The trigger splits each side once at its foot, in one pass, and never re-reads the pieces: 568 interior points, the highest 0.0168 over the plane; 407 triangles stay all-rim, through a corner on the box's arc. Main lays 570 interior points up to 0.0284.

## What main's in-lane rule did, and why the census does not

Main's trimmed lane (PR 7198, retired by PR 7573) took any CDT triangle with a side joining two non-adjacent polygon points that one other face holds both of (`TrimPolygon::faces_holding_side`), inserted a point inside it and re-ran the triangulation, round after round, until no such triangle was left: on that sphere, 570 points. The census runs once, after the lanes, on the placed patches' shared ids, and splits a side in place at one point; a piece's new sides each have a split point as an end, which is no shared point, so nothing qualifies again. Iterating would re-enter the lane (its triangulation, certificate and fold rounds) with the neighbour back in its inputs and its memo key, which PR 7573 retired.

## What a cure has to tell apart

A thin region, where a face's patch can lie on its neighbour's surface, from a whole patch laid on its rim with no thin region: main's trimmed sphere arm and rowless cylinder arm lay the second on ordinary bodies, so "every corner is a shared point" does not separate them; the pair trigger does by asking the same of the face across, which a third face's corner defeats. No cure is proposed here.

- 2026-12-05 — (TESSLANE, `tesslane/certificate-decides` integrated with `tesslane/join-split` at 0ac014e78ff) **One more cell of the family, at δ sizing.** The cap of `sweep` `snowman::a_cap_thinner_than_delta_encloses_its_volume` toward latitude 68°, azimuth 0°, height 0.03, at δ 0.1: 0.6576 of the body's volume while the chart lane sized at δ/2 (join-split alone), 0.2437 with every chart-lane face sized at δ. Mechanism, read off `mesh::join::census`' split list on the integrated tree: the list is empty on every face of the cap at δ 0.1, so neither the pair trigger nor the foot acts, and the cap is the two lanes' own triangulation of a rim that holds fewer chord points at δ (10 sphere triangles, 10 on the box's plane face, 2 on the third). With the split point forced to the chart midpoint the mesh is the same to every digit, so at δ 0.1 the cell no longer witnesses the foot. The same cap at δ 0.05 does (split lists of 6 and 9 sides; 0.6576 at the foot, `FoldedTriangle` at the chart midpoint) and at δ 0.03 the join again splits nothing and it encloses 0.7375 either way. The row holds the δ 0.1 cell to a closed manifold of positive volume, beside the latitude-45° cell (0.2383, split list empty).
- 2026-12-05 — (TESSLANE, PR 7615 at `8851f0af83` against main at `8c59af5f8e`, which has PR 7573's join) **It is a family at δ sizing, not the one cell above.** Sizing every chart-lane face at δ about halves its triangles, and a cap lower than δ can then lose most of its volume: the certificate bounds each triangle's distance from its face and says nothing of volume (`crates/mesh/README.md`, "δ does not bound volume"). Two scans, each head against main, same construction (`snowman`'s `cap(lat, az, h)`: the unit ball less the box `x ≥ 0.5`, met with the half space toward `dir(lat, az)` at `1 − h`), ε `10⁻⁹`:
  - *This lane's*, 16 caps × δ 1, 0.3, 0.1, 0.05, 0.03, 0.01, 3·10⁻³, 10⁻³ = 128 cells (latitudes 45° to 80°, azimuths 0°, 20°, 30°, 300°, h 0.03 and 0.05, and the snowman's h 0.001 cap; a 17th, latitude 69° azimuth 300°, does not build on either tree). Every cell meshes a closed manifold of positive volume on both trees; none refuses. Under half the body's volume: 24 on the head, 16 on main. Eight cells fall from at least half on main to under half on the head and none rises:

    | lat | az | h | δ | main | head | triangles main → head |
    |---|---|---|---|---|---|---|
    | 45° | 300° | 0.03 | 0.1 | 0.621 | 0.238 | 14 → 14 |
    | 55° | 300° | 0.03 | 0.1 | 0.616 | 0.034 | 20 → 18 |
    | 68° | 0° | 0.03 | 0.1 | 0.658 | 0.244 | 52 → 22 |
    | 68° | 20° | 0.03 | 0.1 | 0.518 | 0.281 | 56 → 24 |
    | 69° | 0° | 0.03 | 0.1 | 0.620 | 0.168 | 66 → 26 |
    | 72° | 20° | 0.03 | 0.05 | 0.695 | 0.020 | 88 → 58 |
    | 80° | 0° | 0.03 | 0.05 | 0.793 | 0.325 | 88 → 54 |
    | 80° | 0° | 0.03 | 0.03 | 0.801 | 0.326 | 114 → 70 |

    Seven of the eight have h < δ and the eighth h = δ. The least share on the head is 0.020.
  - *The addendum review's*, 17 three- and two-face caps × 8 δ = 136 cells: every cell closed and positive on both trees, none refused; under half 48 on the head against 32 on main; 16 cells fall from at least half to under half, none rise, all 16 with h < δ. Its two cells quoted to this lane (latitude 55°, azimuth 300°, δ 0.1: 0.616 → 0.034; latitude 69°, δ 0.1: 0.620 → 0.168) are in the table above to the digit. The two scans' caps are not the same list, so the counts are not expected to agree.

  The mechanism of the row's own cell (latitude 68°, δ 0.1: an empty split list, the same mesh with the split point forced to the chart midpoint) is the line above and both reviews confirmed it; it is not shown to be the mechanism of every cell here.
