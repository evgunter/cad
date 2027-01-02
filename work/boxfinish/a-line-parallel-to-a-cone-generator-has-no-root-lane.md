---
id: a-line-parallel-to-a-cone-generator-has-no-root-lane
kind: issue
title: A line edge parallel to a cone's generator, a generator lying on the cone included, is not answered by the line x cone lane: its quadratic degenerates and the lead rung keeps the frontier
status: dispatched
opened: 2026-10-06
priority: P0
cost: M
refs: [4135]
---


Left by the lane that gave a cone face its crossing lane
(`an-edge-crossing-a-cone-face-has-no-root-lane`).

## What

`line_quadric::line_cone_roots` decides the line × cone quadratic
`G = A t² + 2B t + C` (`line_quadric::line_cone_quadratic`). Its lead
rung (`line_quadric_cone_lead`, `A/|dir|²` levered by the segment's
length) reads ZERO for a line parallel to a generator, where `G`
degenerates to a linear function with at most one root, and the lane
answers `CircleRoots::Uncertain`: the frontier
(`CurvedPierceUnsupported`). Two poses take it:

- a line parallel to a generator and off the cone: one crossing (of
  the nappe the line runs along, or none), the linear root
  `t = −C/2B` read with its own depth rung;
- a GENERATOR lying on the cone (`A = B = C = 0`): an edge on the
  carrier, which a wall's ruling answers `SpanVerdict::Constant` and
  the endpoint arms then read as an ON event or a cosurface question.

Row: `curve_face::line_quadric::line_cone_rows::a_miss_a_graze_and_a_ruling` (geom-brep) pins the
first pose's refusal. No finished body has been built that reaches
either through the crossing sweep (`topo::sweep_split`).

## 2026-10-09, a finished body reaches the second pose (VERBS-CONE U7)

With `Cone` on the operand roster, the preview cone of
the cone admission's spec (`docs/doc-ledger/germ-verbs-cone-spec.md`) against a quarter frustum sector of its
own carrier (`(0.1, 0.2) (0.8, 0.2) (0.4, 0.6) (0.1, 0.6)` revolved
`π/2` about `y`) refuses B ∖ A `CurvedPierceUnsupported` on the
sector's generator edge, which lies on the cone, and the other three
ops `CrossingAtConeApex` on the cone's seam generator, whose line runs
through the sector face's apex. Pinned as a refusal in
`sweep/tests/cone_operand_rows.rs`
(`a_tangent_plane_and_a_sector_on_the_cone_face_refuse`): a cone sector
lying on a cone face is a coincidence D10 holds, so the row stays a
refusal whatever this item lands.

## 2026-10-11, a prism edge along a cone's ruling (FLUSH)

A square prism whose corner edge is a ruling of a frustum's wall (the
frustum about `y`, radius 1 at `y = 0` to `0.5` at `y = 2`, the edge at
azimuth `0.7` between `y = 0.5` and `1.5`, the square opening into the
cone) refuses `CurvedPierceUnsupported` on that edge in all six ops
and orders, before any record is carried: the second pose above,
reached by a finished planar operand. Pinned as a refusal in
`sweep/tests/a_ruling_through_a_box_corner_edge.rs`
(`a_prism_edge_along_a_cone_ruling_refuses_at_the_crossing_layer`).
The cylinder's twin of the pose builds, and once this lane answers
the cone's, the cone's owes what that file's cylinder test checks:
the edge's two ends recorded as v-f rests on the piece of the wall
that holds them (`boolean::ops::Descendants::holder`).

## 2026-10-13: names retired by PR 4820 (FUSE)

PR 4820 retired `Descendants::holder`. A vertex-on-face rest on a
divided face is now placed by `boolean::ops::place_found` (a found
row) or `boolean::ops::carried` (a carried row), both over
`records::landings`.

## 2026-10-29: the waisted body against its copy reaches the first pose (SPLITDOOR)

With the carrier ladder's cone arm (`splitdoor/curved-copy`), the glue door settles a cone face with its copy, so `sweep::test_support::waisted` against an identical copy (or one turned about its axis) gets past the glue door to the crossing sweep. Every op, both orders, at ε 1e-6, 1e-9 and 1e-12, refuses `CurvedPierceUnsupported { operand: A, face: FaceKey(4v1), edge: EdgeKey(2v1) }`: a ruling of the upper cone, `(1, 1, 0)` to `(0.5, 0.5, 0)`, against the lower cone's face (apex `(0, 1, 0)`, axis `+y`, `α = π/4`). The ruling runs parallel to the lower double cone's upper-nappe generator and meets it only at the waist end, so `line_quadric_cone_lead` decides Zero (`Unsettled::Degenerate`), `carrier_touch::off_face` does not settle it, and the `(Zero, Positive)` endpoint arm keeps the frontier. Pinned as a refusal by `crates/sweep/tests/curved_copy_against_itself.rs` `the_waisted_body_against_its_copy_refuses_at_the_line_cone_lane`.

The same branch moves the 2026-10-09 sector row: `cone_operand_rows::a_tangent_plane_refuses_and_a_sector_on_the_cone_face_builds_where_it_certifies` now builds `∩` and the cone less the sector at their closed forms, and refuses `∪` and the sector less the cone `FallbackExtentUnsupported` at the section pass.

## 2026-11-01 — the sector row builds every op (SPLITDOOR, `splitdoor/sided-followups`)

The paragraph above says the sector row refuses `∪` and the sector less
the cone. Since PR 6070 those build too. `∪` is the cone, and the sector
less the cone is nothing: the section pass defers the settled pair, and
the shells' sides answer it
(`cone_operand_rows::a_tangent_plane_refuses_and_a_sector_on_the_cone_face_builds_where_it_certifies`).

Moved from ROOTS to GERM on 2026-11-02, by `git mv`, when ROOTS merged into GERM: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so GERM, GERMCERT, ROOTS and APEX came in under one budget.

## 2026-11-20: one rule set (`germ/line-cone-one-rule-set`)

The ray's own generator-parallel row (`bool_ray_cone_lead`) is retired:
both callers read `line_quadric_cone_lead`'s `Unsettled::Degenerate`,
which an edge refuses and a ray grazes. Neither pose is answered yet.
## 2026-12-26: a funnel of one wall thickness cannot be cut (DEMOS)

A frustum less a coaxial one of the same slope refuses
`CurvedPierceUnsupported` in all three ops, at ε 1e-6, 1e-9 and 1.37e-12:
the first pose above, the cut frustum's seam ruling against the other
one's cone. As `(radius, height)`, each turned once about the axis:

- the outside from `(2, 0)` to `(1, 2)`;
- the inside from `(2.3, −1)` to `(0.3, 3)`, which runs parallel to it 0.2
  further in and past both its ends.

With the inside's first point at `(2.2, −1)`, which is not parallel, all
three ops build. The surfaces do not meet, so the difference is the
plain funnel.

Found from the tour's Klein bottle, whose bulb is a wall of one thickness
with a conical flare: the solid inside its outer face less the one inside
its inner face refuses the same way at the same three ε. The scene draws
the wall's section and turns it once, which needs no boolean.

## 2026-12-27: a tapered tube cut in two does not unite (IMPORTGATE)

The first pose again, on a tube whose two walls are cones of one slope. The
seam of one half's bore runs parallel to the other half's outer cone, and the
union refuses `CurvedPierceUnsupported` on that edge and that face.

Profile as `(radius, height)`, turned once about the axis: `(0.2, 0)`,
`(0.3, 0)`, `(0.48, 0.6)`, `(0.38, 0.6)`. Cut by a block whose face passes
through height 0.3 on the axis. Both halves build. Their union should be the
tube, volume 0.128176980266. At ε 1e-6, 1e-9 and 1.37e-12 alike:

| the cut's tilt, rad | union, either order |
|---|---|
| 0 (level), 0.05, 0.3, 0.6, 0.9 | refuses |
| 1.2 | builds, with the right volume |

At 1.2 the plane crosses all four rims of the tube. At the other tilts it misses
at least one.

- **Two sections drawn apart and stacked refuse too**, all three ops in both
  orders at the three ε: this profile up to height 0.3, and
  `(0.29, 0.3)`, `(0.39, 0.3)`, `(0.48, 0.6)`, `(0.38, 0.6)`.
- **With the walls not parallel it builds**: the level cut, the bore's slope
  0.301 against the outside's 0.3, at each ε. At 0.300001 it builds at 1e-9 and
  1.37e-12 and refuses at 1e-6.
- **What builds at every tilt above**: a solid frustum, a whole cone, a
  tapered bore in a straight outside, and a solid cylinder.

In a random draw of 58 tubes cut on a slant and united, 30 did not build, all
of them here: 13 of 24 at 1e-9, 12 of 24 at 1e-6 and 5 of 10 at 1.37e-12. All
16 straight tubes built, and 12 tapered ones.

P0 from P2, by the README's own words: a normal verb broken on normal geometry
(a union of two halves of a funnel, level cut included).

Moved from GERM to BOXFINISH on 2026-12-27, by `git mv`: a lane of ours builds it.

## 2026-12-27: a disc cut free by a ring, and what is cut from it next (BOXFINISH)

The first pose again. A plate `[0, 4]² × [0, 1]` less a V-ring that is as steep inside as
outside, tip in the plate's top, is two solids that touch along the tip's circle. Any next
operation that reaches both refuses: a seam ruling of the disc's cone runs parallel to a
generator of the plate's, on its far side. With the two slopes different (0.15 and 0.2 of a
radius over 1.5 of height, say) all four of the next cuts tried build, over the same circle.
Run at main 19e6194f885, `f64`, ε 1e-9.

## 2027-01-02: a tapered hole down a drafted boss, of one draft (ONEROUND)

The first pose again, on a body that is ordinary to draw: a boss of radius 1 at
mid-height, drafted, less a hole of radius 0.3 at mid-height through both its
ends, its axis parallel to the boss's. Main at 7be8f2974de, `f64`, ε 1e-9.

Drafts of 2°, 1° and 0.5°; the boss 1 and 2 tall; the hole's axis off the
boss's by 0.01, 0.05, 0.1, 0.2, 0.3, 0.4, 0.5 and 0.6. That is 48 poses for
each way of drafting the hole:

| the hole's draft | refused, of 48 |
|---|---|
| the boss's, the same way up | 48, `CurvedPierceUnsupported` |
| the boss's, the other way up | 48, `CurvedPierceUnsupported` |
| half the boss's | 2, `EdgeFacePose::ConeDepth` in band |

Every one that builds has its right volume, within 5e-6 of one integrated apart
from the kernel. With the hole's draft 1.02 of the boss's, 1° and 0.2 off,
both ways up build.

One was traced (1°, 2 tall, 0.2 off, the same way up). The refused edge is the
hole's seam ruling, of direction `(0.0174524, −0.9998477, 0)`, against the
boss's wall, whose seam ruling has that direction too: the quadratic's lead is
zero and the line has one root.

The two `ConeDepth` poses are the 2° boss 1 and 2 tall, with a 1° hole 0.2 off.
Their depth reads `1.10e-9` and `1.12e-9` at the same edge and face. No ruling
is parallel there.

**PR 11982's head (6ba8b882678) builds all 144**, those two among them, each with
its right volume, within 5e-6.
