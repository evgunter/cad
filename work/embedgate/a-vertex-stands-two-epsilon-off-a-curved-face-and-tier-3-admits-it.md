---
id: a-vertex-stands-two-epsilon-off-a-curved-face-and-tier-3-admits-it
kind: issue
title: Tier 3 admits a vertex nearly 2 ε off a curved face, where it holds one within ε of a plane
status: open
opened: 2026-12-28
priority: P1
---

## Finding

`crates/topo/README.md` holds the error of a vertex two faces share within ε, apart from the depth of a tangency. On a curved face tier 3 does not hold it so.

**Tier 3 admits up to 2 ε.** It reads a vertex against its face only where the face is a plane (`ValidationError::PlanarFaceResidual`, `vertex_on_plane`, `crates/topo/src/validate.rs`). On a curved face the vertex is held by its edges alone: each edge's end within ε of the vertex (`CertCheck::EndpointStart`, `EndpointEnd`), and its samples, the ends among them, within ε of the surface (`CertCheck::SurfaceResidual`, `crates/geom-brep/src/certify.rs`). The two add.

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

*Not counted*: the slow sets, editor-core, and bodies at `Interval` or `Sym`.

## Fix

Tier 3 reads a curved face's vertices as it reads a plane's: past ε a finding, in the band an escalation, and the residual kept as a fact the embedding question can use. An analytic face has the distance in hand (`geom_brep::implicit_residual`); a spline or fitted one needs its nearest point, whose cost is to be measured. A new refusal at tier 3 is Ev's to approve.

## Done when

- The drum's 1.8 ε row refuses or escalates at tier 3, naming the vertex and the wall, and its 0.9 ε rows are admitted.
- The count above, over the slow sets, editor-core and `Interval` too, loses no body an operation makes.
