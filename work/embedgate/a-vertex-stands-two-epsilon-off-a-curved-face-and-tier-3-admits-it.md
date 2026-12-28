---
id: a-vertex-stands-two-epsilon-off-a-curved-face-and-tier-3-admits-it
kind: issue
title: Tier 3 admits a vertex nearly 2 ε off a curved face, and the embedding question lets a corner stand 2.8 ε off one
status: open
opened: 2026-12-28
priority: P1
---

## Finding

`crates/topo/README.md` holds the error of a vertex two faces share within ε, apart from the depth of a tangency. On a curved face neither gate holds it so.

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

**The embedding question concedes more than that.** A plane face with a 90° corner at the vertex, bounded by an arc, against a cylinder wall through the vertex tangent to the arc certifies with the wall up to 2.6 to 2.8 ε into the face. That is the plane separator's reading of a whole corner, and no cut one: a plane between the two concedes each face its own error. Found by PR 12034's scan, with that PR's change switched off, on five walls of radius 0.09 to 3.2. A corner cut in two is held to 1 ε from its edge's own end.

No body crossing by it is known, and a body tier 3 admits brings at most the 2 ε. A plane face has the same sum at its edges' ends: `work/restfront/tier-3s-planar-arm-never-reads-an-edges-carrier-ends.md`.

## Fix

Two parts, and the second needs the first's bound:

- **Tier 3 reads a curved face's vertices as it reads a plane's**, with the residual kept as a fact, so a vertex is within ε of every face it bounds. First measure which bodies the operations make stand past ε, since each would refuse.
- **The plane separator sums what it concedes at a shared vertex** into the vertex's own ε, or the README states the bound it has.

## Done when

- The drum's 1.8 ε row refuses or escalates at tier 3, naming the vertex and the wall.
- The 90° corner refuses with the wall past the bound the README states, and certifies at 0.9 ε.
