---
id: a-wall-crossing-its-partner-on-one-side-is-silent-about-another-side-in-band
kind: issue
title: a NURBS wall that meets its partner elsewhere says nothing of a side or corner that comes within the escalation band of it: the section reaches or lists its other components
status: open
priority: P2
cost: M
opened: 2026-12-22
---

Found while closing
`a-walls-side-or-corner-approach-in-band-that-the-sweep-reads-regular-answers-the-certified-empty`,
whose fix reads the wall's sides only where the section would be the
certified empty.

## What happens

The flat wall `z = 0` over the unit square against the sphere centred at
`(0.4, 0.4, 0.3)`, its radius the distance to the wall's corner `(0, 0)`
plus a gap. The corner lies inside the sphere by about the gap, and the
sphere crosses the wall's `x = 0` and `y = 0` sides further along. At
ε 1e-9, with the gap at 0.05, 0.5, 0.95 and 1.5 of the band's escalation,
the pose answers alike: `Reaching`, the wall's `U`-low and `V`-low sides.
Nothing says that the corner is within the band of the sphere at the
first three (a probe, not committed).

The same holds of any answer that is not the empty: an interior loop or a
touch listed beside a side in band.

## Why

`never_empty_in_band` (`crates/geom-brep/src/pair_section/spline_implicit.rs`)
lets any answer but the empty stand, and the sides are not asked
(`sides::past_the_band`) where the section has a component. The pass itself
reads such a corner as `CornerClass::Empty` and reports nothing
(`crates/geom-brep/src/ssi/boundary.rs`). A critical point in band inside
the rectangle escalates whatever else the section holds
(`Declined::InBand`), so a side's approach is read more loosely than an
interior one.

## Who reads the pass's "clear"

`corner_class` and `side_region` still read an in-band corner or side as
clear, and the pass hands its strip to its readers as holding no section
(`BoundaryPass::clear`). Only the two certified empties of
`spline_implicit::section` and `curved::section` ask the sides
themselves. Every other reader is unprotected:

- the pass itself, which drops a root inside a clear cell
  (`Pass::run`);
- `ImplicitSection::all`, whose accounting excludes the clear cells
  (`crates/geom-brep/src/ssi/implicit_chart.rs`), and through it
  `plane_nurbs_ssi` (public), `PairSection::read_whole`
  (`spline_implicit::whole` and `curved::whole`; the boolean reads it in
  `section_cert.rs`'s `of_listed` and `section_table.rs`), and
  `read_crossing`. `read_whole` is asked only of a section already
  classified, so a pose with no component has met the sides there;
- `ImplicitSection::branch_at`, which `crates/topo/src/offset_derive.rs`
  reads a moved plane's section through: it answers what holds a seed,
  and says nothing of a side in band beside it.

## Measured on a boolean

No op built a body with a side or corner in band (2026-12-22, probes, not
committed). A box of side 2 lofted at degree 1, its four walls bilinear
splines, against a ball; union, intersection and subtraction, each in
both orders; the ball's radius set so the sphere stands at `k` of the
escalation from a corner or a side, `k` at ±0.05, ±0.5 and ±0.95, with
±1.5 and ±20 outside the band; ε 1e-6, 1e-9 and 1e-12. All six ops answer
alike at each in-band pose:

| pose | decided Zero (±0.05) | in band (±0.5, ±0.95) |
|---|---|---|
| the sphere crosses the wall on two sides, a corner in band (ball centred outside the box, and inside) | `GermSectionUnbuilt`, the carry | `Escalated`, `bool_vertex_face_side`: the corner is a vertex, read against the sphere |
| an interior loop, a side in band | `CurvedPierceEscalated`, `spline_composite_past_the_band`: the side is an edge, read against the sphere | the same |
| the first pose, the corner cut off the face | `GermSectionUnbuilt`, the carry | `ResultInvalid`, the result's volume not computed, as at ±1.5 and ±20 |
| the second pose, the side cut off the face | `GermSectionUnbuilt` | `GermSectionUnbuilt`, at ±1.5 and ±20 too |

So where the side bounds the face, the boolean's own vertex and edge
readings escalate, or read the corner on the sphere and the join then
refuses it. Where the face does not reach the side, there is
no contact to report, and an escalation of the side would be a refusal
the pose does not owe.

PR 9800's review measured the same on another body: a lofted cylinder
against a ball, a corner and a ruling at several fractions of the band,
three ops, every one refused typed at the vertex or edge reading first.

Not measured: a sheet body, a touch listed beside a side in band, and a
trimmed face whose op builds at rest (the trimmed poses above stop
elsewhere at every gap, so they show no wrong body and no right one).

## A whole side in band, on a fixture and on solids

On main 20bdca1c89. A wall whose side `v = 0` lies in band along its whole
length, `k` ε off the partner, and which crosses the partner higher up: the
section lists the arc and says nothing of the side. The fixture is
`rim_off_rows.rs`'s arched wall, at ε 1e-9, 1e-6 and 1e-12:

- the plane at ±1.01, ±3 and ±9.9 ε, and the leaning wall at the negative ones;
- the cone at ±1.01 and ±3 ε, and the leaning wall at the negative ones. At ±9.9 ε, and on the torus at all of these, it
  refuses on another reading (`Pinched`).

On solids' own faces, at ε 1e-9: a square loft's wall beside a box face at
+1.01, +3, +9.9 and −3 ε, and a round loft's off a cone or a torus at ±1.01
and ±3 ε.

**No solid tried reached a result with it.** Both unions, both intersections
and both differences at each of those poses all refuse, on the reading of the
rim's vertex in band (`VertexOnFace`, `VertexOnCurvedFace`) or of the
containment. Not run on main: leaning round lofts off the torus, and off the
cone at −1.01 and −3 ε.

PR 10279 (closed, not merged; branch `sectarms/rim-row-distance`) refuses
where the wall leaves such a side **outward** (`sides::none_undecided`, asked
of the sides `BoundaryPass::undecided` names; on the plane at +1.01, +3 and
+9.9 ε). It stays silent where the side is just **inside** the partner, about
a corner in band, and about a side in band along part of its length.

## Next

The section answers without a word where it has not decided, so this is P1,
though no wrong body is known to come of it. A cure tells a side's approach
(`φ` growing inward from a stretch in band that holds no root) from the points
in band beside a crossing, and escalates on the first where the face reaches
the side. Where the side lies within ε of a cone or torus instead,
`the-boundary-pass-reads-a-sides-distance-from-a-cone-or-torus-many-times-too-far`
has to be cured with it: read the rim, and still answer where the wall's
second crossing stands just past ε of it, or refuse there on purpose.

## 2026-12-26: a dip between two clear ends, and P2

Every pose above has a whole side in band, so its end vertices are in band too,
and the boolean refuses on them (`VertexOnCurvedFace`) before it reads a
section. The pose with no such guard is a side that comes into band at its
middle alone. On main `261d6812d4c`, at ε 1e-9, 1e-6 and 1.37e-12: a lofted
wall that arches away from its partner and crosses it higher up, its rim
nearest the partner at mid-length by `k` ε and at least a centimetre clear at
both ends. The rim is a straight line outside the cone and torus, an arc
outside the plane, and an arc inside each; `k` is ±0.3, ±0.6, ±0.9, ±1.01, ±3
and ±9. Six ops at each, and off the plane a split by it.

**No wrong body.** Of 1,368 runs 324 build, 108 at each ε. Each has its volume
within 1e-8 m³ and its pad of an independent integral, passes tier 3′ (a
split's halves: tier 3) and meshes at 1e-3. The rest refuse, on the reading of
the edge against the face:

| partner | what the ops do, the same at the three ε |
|---|---|
| plane | build within ε, with the touch on record; refuse `EdgeOnPlane` from 1.01 ε, and so does the split |
| cone | refuse at every `k`: `CurvedPierceUnsupported` at ±0.3 ε, `CurvedPierceEscalated` past it |
| torus, arc inside | refuse at every `k` |
| torus, line outside | refuse to +0.6 ε and at every `k` below 0; **build at +0.9 to +9 ε, with nothing said of the touch** |

The last is the line × torus root door's own silence, and is on
`work/germ/the-line-torus-door-misses-silently-within-the-band.md`. It is not
the section's.

So the section's silence reaches no body in any pose tried: the edge and the
vertex are read first. That makes this P2. The readers of a section that
have no such reading before them were read and not run: STEP import's
`served_pair`, for an edge between a wall and a face it dips to.
