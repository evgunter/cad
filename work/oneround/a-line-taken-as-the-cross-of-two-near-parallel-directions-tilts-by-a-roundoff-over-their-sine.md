---
id: a-line-taken-as-the-cross-of-two-near-parallel-directions-tilts-by-a-roundoff-over-their-sine
kind: issue
title: A line taken as the cross of two directions tilts by a roundoff over their sine, in readers other than the two-line gap
status: open
opened: 2026-12-27
priority: P1
cost: M
---


`Vec3::cross` cancels between near-parallel directions, so the cross over its
length is tilted by a roundoff over their sine. Two lines' gap along it is
`two-crossing-cylinders-gap-rounds-over-their-axes-sine`, now read by
`UnitVec3::cross`. A search of `crates/*/src` for a cross that is normalised,
or divided by its length, within the same function (2026-12-27) found these
readers besides. Each takes a different quantity, so none was converted.

| Site | What is crossed | What it decides or places | Can it take a side wrongly past the band? |
|---|---|---|---|
| `boolean/vtxfac.rs`, two rims' caps | two caps' normals, decided apart first (`NodeCapsParallel`) | `NodeCapLine`: the sign of their line against the node's normal, over the arm | **Yes, by the arithmetic below** (P1) |
| `intersect.rs`, `plane_plane_section` | two planes' normals, decided apart first | places the section line. Its caller is the offset door (`offset_derive.rs`), which restates an edge on it | **Its line leaves both planes past the band, by the arithmetic below** (P1). Whether a later reading refuses that edge was not traced |
| `boolean/insert.rs`, `moved_ray` | two sector planes' normals, for two pairs | `MovedRay`: whether the two pairs' lines point one way | Not where the planes are apart past the band: the cosine is near ±1 there and the tilt under 0.1. That the planes are decided apart before it was not traced (P3) |
| `curve_pair/polish.rs`, `Along::two_sided` | two curves' derivatives, not of unit length, at a near pair | the pair's height and slack, for the window's floor and `PolishRead::Placed` | No: the tilt acts on the pair's own gap alone, so the height is off by that gap's roundoff over the sine (P3) |
| `curve_pair/pose.rs`, `line_line` | two lines' unit directions | places a crossing that is read again: `the-curve-pair-line-line-crossing-is-read-from-the-carriers-origins-uncharged` | Its own row (P3) |
| `pair_section/ruling.rs`, `axis_distance` | a cone's ruling and a cylinder's axis | the distance between the two lines, over a cell | No: it charges its rounding, so it costs refusals. `site-rounding-charges-owed-a-re-posing` (P3) |
| `sweep` `blend/build.rs`, the corner's score | two supports' normals | which edge's chart a corner takes | No side: it picks one of three charts (P3) |

**First to trace: what each of the two comes to for a body, and whether a later
reading refuses it.**

- `NodeCapLine` says which way the caps' line runs at a node where two rims meet,
  and so which side of each cap the partner's rim starts on: the order of the
  germs about the node, and the direction of the edge minted on that line. On
  the wrong side, does `mint_ring` or a check on the finished body refuse, or is
  a body built with the wrong pieces?
- `plane_plane_section` gives the offset door the line on which it restates an
  edge between two planes. Off its planes by more than the band, does the edge's
  certification refuse it, or is it stored?

**Traced, `plane_plane_section`** (2026-12-27, at `e9d4b886fc`): a refusal at
worst, and the line is **cured** (`UnitVec3::cross`, `UnitVec3::meet`). The offset
door reaches it when one wall of a bent side is moved (`replace_face_offset`):
prisms 1 and 100 m long, bent by 40, 1e3 and 1e5 ε, square and turned, moved by a
tenth and three tenths of the bend. 64 of 96 build at 1e-6, 47 at 1e-9 and none at
the least ε, and all that build pass tier 3. Its line leaves a plane by up to
2.3e-5 over a metre at the least ε, and by 1e-16 cured. No answer moved: at the
least ε, 88 refuse at `VertexDisagreement`, where the corner's own roots part first.

**The two that can.** Unit normals `12ε/arm` apart, just past the parallel band,
against exact arithmetic, 1,500 draws a line. The cap line is read against a
normal within the band of square to it.

| ε | arm | cap line's margin off by, at most | opposite side past the band | the line leaves its plane over the arm by |
|---|---|---|---|---|
| 1e-6 | 100 m | 0.05ε | 0 | 0.05ε |
| 1e-6 | 1800 m | 16ε | 0 | 16ε |
| 1e-9 | 1 m | 5.6ε | 0 | 6ε |
| 1e-9 | 100 m | 5e4 ε | 745 | 4e4 ε |
| least | 1 m | 3e6 ε | 763 | 3e6 ε |

That is the reading alone. No body was found that reaches either site there, and
none was looked for. Both take unit normals, so `UnitVec3::cross` serves them as
it stands.

**What the search missed**, found by the review of PR 11767 by reading, and not
measured. The first is of the shape that was searched for.

- `topo/src/shell.rs`, `walls_cross`: the line two moved walls' planes share is
  the cross of their normals, and its point a quotient by the squared cross.
  It decides `MovedWallsOverlap` and `MovedWallsBesideJoint`, just past
  `MovedWallsTransversal`. Measured on a pair apart by just past the parallel
  band: the point leaves a wall's plane by 0.23ε at most at 1e-6 and 100 m, 19ε
  at 1e-9 and 1 m, 2e5 ε at 1e-9 and 100 m, and 1e7 ε at the least ε and 1 m.
  **Cured** with
  `a-corner-between-two-near-parallel-walls-is-refused-when-its-body-is-turned`,
  where a body reaches it.
- `topo/src/offset_axial.rs`: a sine as `√(1 − cos²)` decides
  `OffsetAxialRead::Azimuth` near tangency.
- `topo/src/solid_contain.rs`, a planar face's advance along a ray, a quotient by
  the ray's cosine: two faces' crossings can be ordered by its rounding. It is
  the lane of `oneround/solid-contain-quotients`'s.
- Places, and no decision on the cross: `topo/src/offset_derive.rs` (a line's
  shift over the squared sine), `topo/src/draft.rs` (the pivot over the squared
  slope), `step-import/src/snap.rs` `two_planes`, `geom::Line::closest_params`.
- `√(1 − c²)` as a sine: `geom-brep/src/extent.rs`, `least_draft.rs`,
  `curve_pair/polish.rs` (`one_sided`), `pair_section/circle_torus.rs`.

Not listed: a cross of directions that stand square or are read only for the
cross's length (a tilt, whose rounding is a roundoff and no quotient), and test
code. The search reads one function at a time, so it misses a cross that is
normalised in another.

`axis_distance` and the two-sided pair read the same distance between two lines
as the cylinders do. The first is over an enclosure's cell and the second has no
unit directions, so `UnitVec3::cross` does not take them as they stand.

**Quotients by a determinant of directions**, found by a search of `crates/*/src`
when the planar corner was cured
(`a-corner-between-two-near-parallel-walls-is-refused-when-its-body-is-turned`),
and not measured:

- `sweep/src/blend/arms.rs`, `corner_ball`: a ball's centre between three planes.
- `topo/src/offset_axial.rs`, the crossing of two profile lines: two walls of
  near one slope.
- `topo/src/offset_together.rs`, `solve_planar_corner`: the first triple that
  resolves places the corner, so a fourth plane may be asked against a corner
  that two near-parallel planes placed, where a wider triple was there.
