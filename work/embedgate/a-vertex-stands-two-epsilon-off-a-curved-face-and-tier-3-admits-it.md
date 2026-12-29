---
id: a-vertex-stands-two-epsilon-off-a-curved-face-and-tier-3-admits-it
kind: issue
title: Tier 3 admits a vertex nearly 2 ε off a curved face, where it holds one within ε of a plane
status: closed
opened: 2026-12-28
priority: P1
closed: 2026-12-29
---

## Finding

`crates/topo/README.md` held the error of a vertex two faces share within ε, apart from the depth of a tangency. On a curved face tier 3 did not hold it so.

**Tier 3 admitted up to 2 ε.** It read a vertex against its face only where the face is a plane (check 3, `crates/topo/src/validate.rs`). On a curved face the vertex was held by its edges alone: each edge's end within ε of the vertex (`CertCheck::EndpointStart`, `EndpointEnd`), and its samples, the ends among them, within ε of the surface (`CertCheck::SurfaceResidual`, `crates/geom-brep/src/certify.rs`). The two add.

Measured at ε = 1e-9 on `test_support_fixtures::seamless_drum`, radius 1, the wall's radius made smaller and the vertices moved out along it:

| wall in | vertices out | vertex off the wall | `topo::geometric` |
|---|---|---|---|
| 0.9 ε | 0 | 0.9 ε | valid |
| 0 | 0.9 ε | 0.9 ε | valid |
| 0.9 ε | 0.9 ε | 1.8 ε | **valid** |
| 0.95 ε | 0.95 ε | 1.9 ε | **valid** |
| 1.2 ε | 0 | 1.2 ε | refused, `SurfaceResidual` |
| 0 | 1.2 ε | 1.2 ε | refused, `EndpointStart` |

Where a face's boundary passes the vertex twice, its normal is read there and 1.8 ε escalates (`PinchCornerEscalated`, `FaceNormalRead::OnChart`): the same drum with a seam. That is a reading of the normal, asked only there.

A plane face has the same sum at its edges' ends: `work/restfront/tier-3s-planar-arm-never-reads-an-edges-carrier-ends.md`.

**No body an operation or an import makes stands so.** Every body handed to tier 3 as `f64` in the fast sets of topo, sweep and step-import, on main with PR 12044:

| | 1e-9 | 1.37e-12 |
|---|---|---|
| bodies admitted | 9,522 | 9,421 |
| their vertices on curved faces | 61,606 | 61,336 |
| of those, past ε | 1 | 1 |
| the farthest but that one | 0.5 ε | 0.5 ε |

The one is a fixture, a lone vertex 0.05 m off a fitted face asked with the volume check left out (`validate::offset_fit_door_rows::the_f64_door_re_derives_the_approx_face`). The 0.5 ε is a test that places its carriers so. A vertex with no edge is refused on a finished body wherever it stands (`ScaffoldingEmptyLoop`).

Counted again with the check switched on, for a body that it alone refuses: the fast sets of topo, sweep, step-import and editor-core at 1e-9, 1e-6 and 1.37e-12, at every scalar, and the slow sets of topo, step-import and editor-core at 1e-9. It alone refuses three asks, each of the same kind of fixture: one fitted face with a lone vertex and no edge, asked with other checks left out.

## Fixed

Check 3 reads every face's corners by one reader, `vertex_on_surface`: past the band `CornerOffFace`, in it `CornerOnFaceEscalated`, and else kept as a fact with its residual (`Tier3Facts::vertices_on_surface`). On a spline or fitted face it asks first how far the vertex is from the surface at the place the face's own edge image ends, and walks the surface only where that does not settle it.

The drum's 1.8 ε is refused as undecided, naming both corners and the wall: `tier3_tests::a_curved_faces_corner_past_the_band_is_refused_though_its_edges_pass`.
