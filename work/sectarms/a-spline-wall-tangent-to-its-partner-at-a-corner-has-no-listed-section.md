---
id: a-spline-wall-tangent-to-its-partner-at-a-corner-has-no-listed-section
kind: issue
title: A spline wall touching its partner on a side and at a corner of the wall has no listed section, so klein wall 3 stops at the interior-loop guard
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P0
cost: H
---

Filed by the tangent-end unit (`sectarms/nurbs-cone-arm-3`), which moved
klein wall 3 onto it. P0 because the curved demo joins wait on it
(`work/splice/curved-demo-joins-build.md`).

## What happens

Klein wall 3 (`demos/tour/src/klein.rs`, `wall3_pinned`), the bulb ∪ the
loop, joins, describes every edge and passes its gates, then stops at the
guard that no section loop went unseen
(`crates/topo/src/boolean/ops.rs`, `guard_refusal`), at ε 1e-6 and 1e-9
(measured 2026-12-23 under `ci-tour`):

`CurvedPairUnsupported { op: Union, site: InteriorLoopGuard, face: 4v1
Cylinder, other_face: 3v3 Nurbs }`

The guard reads the pair's listed section, and has none for this one. The
guard reads whole carriers: inside the two faces the pair meets only on
the rim they share.

## Klein's pair, traced

The neck's cylinder (radius 0.275, its face up to `z = 3`) and a quarter
of the loop's outer wall, read alone in `geom-brep` at both ε. The wall's
side `v = 0` is the rim. Its side `u = 1` lies in the plane `y = 0.275`,
tangent to the cylinder, so `φ = x²` along it, a double zero wherever `x`
is 0:

| on side `u = 1` | `z` | what |
|---|---|---|
| `v` = 0 | 3 | the corner on the shared rim |
| `v` = 0.006873 | 3.052 | past the neck's face |
| `v` = 0.99313 | 0.652 | past it |
| `v` = 1 | 0.6 | the wall's far corner, past it |

Two readings refuse, the first in the way of the second:

1. **The boundary pass**, at the second row: `BoundaryGraze { side: U High,
   v: 0.0068733 }`, its slope along the side exactly 0, so `pair_section`
   answers `Pinched { ssi_boundary_crossing }` (163 ms at 1e-9, 11 ms at
   1e-6).
2. **The regularity sweep**, asked without the pass, at the first row:
   `Declined::Floor` at the corner, on the first floor cell it reaches.

Klein wall 4 stops on the same pair at the same graze, once its pieces are
sorted (PR 9891).

## The corner alone

`crates/geom-brep/src/pair_section/spline_implicit/rim_rows.rs` holds a
wall on a quarter of a cylinder's rim, tangent to the cylinder at one end
of it, with no touch elsewhere. Its boundary pass answers, and the whole
reading then refuses: `Unaccounted { "the exhaustiveness subdivision
exceeded its 200000-cell budget" }`, for a cylinder, a sphere and a cone,
at either end, at both ε. The same walls with no tangency are listed, in
under 0.2 s.

## Why

Each of those points is a critical point of `φ`, and it is on the
boundary of the wall's chart. The pass decides a side's root by the slope
along the side, zero there. The sweep accounts a critical cell only by a
region lying strictly inside its piece, and none holds a cell at a corner;
`a-node-within-a-floor-cell-of-a-side-or-crease-declines` is that limit for
a node near a side.

## What would close it

Either of:

- **The guard reads the faces**, not the carriers, and clears a pair that
  meets only within the band of an edge the faces share. It must clear the
  corner as well as the graze, since the corner is on that edge.
- **The section is listed**: a side's touch read as a node, and a node on a
  corner accounted by the sweep. The first changes what
  `crates/geom-brep/README.md` C3 says ("A section that is tangent to a
  side refuses, and names the side"), so it is a design question.
  `ssi::node::node_end` proves what the second would need: a critical point
  at the end, and no other in the part of a box about it on the chart.

Whether the union then builds is not known.

**2026-12-24, the witness is a test fixture (PR 10224).** The Klein scene's
loop is swept exactly now, so no demo join stops here. The fitted loop's
union with the bulb still does, and `union_stop` in
`demos/tour/tests/rim_tangent_loft.rs` (which was `klein::wall3_pinned`)
holds it.

## Closed: the guard reads the faces (PR 10060)

By the first way above. `geom_brep`'s
`pair_section::spline_implicit::faces` asks whether a loop can lie inside
both faces before it asks how the surfaces meet, and clears both the graze
past the neck's end and the corner on the shared rim. The bulb and the fitted
loop, which is now the fixture `demos/tour/tests/rim_tangent_loft.rs`, join
at ε 1e-6 and 1e-9, are one solid, and hold the two volumes less what they
share. At 1e-12 the union stops at
`sectarms/a-tangent-rims-certificate-refuses-beside-the-node-at-1e-12`.

The section itself is still not listed, and nothing waits on it.
