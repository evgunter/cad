---
id: a-cylinder-through-a-hole-tangent-along-a-ruling-with-no-vertex-there-refuses-curved-pierce
kind: issue
title: A cylinder through a plate, a hole tangent to its wall along a ruling with no vertex of either rim there, refuses CurvedPierceUnsupported in every op
status: closed
opened: 2026-10-31
priority: P1
cost: M
closed: 2026-11-30
---


Found sweeping `a-one-segment-cylinder-through-a-plate-tangent-to-a-hole-refuses-single-site`
for its class.

## The pose

The cylinder `r = 0.3`, `z ∈ [−1, 1]`, through the plate
`[−1, 1]² × [−0.5, 0]` holed through by `r = 0.1` about `(0.4, 0)`
(tangent outside the wall along the ruling through `(0.3, 0)`) or about
`(0.2, 0)` (tangent inside), with no vertex of either rim on that
ruling: the cylinder's at azimuth 1 or π, the hole's at 0 (outside) or
π (inside), one-segment rims; and the review probe's two-arc pose with
the cylinder's vertices at 1 and 1 + π and the hole's at 2 and 2 + π.

## What it reads

Every op in both orders refuses `CurvedPierceUnsupported`, at rest and
turned, on `main` and on
`cleave/one-segment-cylinder-through-a-holed-plate` alike (the PR 5808
review's probe `rev5808r`, S4, extended; its own poses, the vertices at
1 and 2, at the default ε, `1e-6` and `1e-12`, the others at rest at the
default ε):

- one segment: `CurvedPierceUnsupported { operand: B, face: FaceKey(2v1), edge: EdgeKey(5v3) }`
  with the cylinder first, `operand: A` with the plate first;
- two arcs (vertices at 1 and 2): `face: FaceKey(4v1)`, `edge` the
  hole's rim (`6v1` outside, `5v3` inside).

The two walls are tangent along the ruling between the plate's faces
and run on together past each rim, so the reduction's covered arm
(`boolean/reduce.rs` `interior`, `sheets_part`) keeps the rims' pair
deferred where the sheets do not part; which of `reduce.rs`'s five
`CurvedPierceUnsupported` raises answers here is unmeasured. With a
vertex of either rim on the ruling the pose builds (the hole's alone,
or the cylinder's alone, but for the op keeping both walls, which
refuses `EdgeInFace` with the `CurvedFace` gap; both there, every op).

## Slate triage

2026-11-01: claimed from CLEAVE by `git mv` after PR 6177 merged (CLEAVE's split note: the cylinder-tangent rows 6177 files move to TANGRIM); id and body unchanged. (TANGRIM orchestrator)

- 2026-11-10 — Evidence from BAND's kiss-of-two-solids designers: two external cylinders tangent along a ruling, with their chart seams off the kiss (discs about (0,0) and (2,0) split at π/2 or 0.7), refuse `topo::union` with `CurvedPierceUnsupported`. The same pair with both seams on the kiss unions to two solids. Likely the same root as this row, for an external pair rather than a cylinder through a hole.

Moved from TANGRIM to TANG on 2026-11-20, by `git mv`, when TANGRIM merged into TANG: TANGRIM held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one TANG carries.

## 2026-11-30: re-banded P1, as step 1 of the circle build (TANG orchestrator)

Ev approved PR 7882: the general tangent-locus text, with the coaxial circle built (`dev1-cylinder-sphere-circle-locus-arm`). Every full-turn face's seam meridian or ruling crosses a kiss circle, touching the partner at a double root that lands in band. So this row's reading gates every circle pose, and it inherits P1 by the blocker rule (`work/README.md`, Priority). Widened scope: the crossing layer reads an edge that touches the partner only at a point on a GLUED tangent locus (a line now; the circle once the glue carries it) as the touch the glue already decided, rather than root-finding it. The edge is split there only where the junction reading cuts the locus into edges. This serves the vertex-free line kiss as well.

## Closed (2026-11-30)

`tang/glued-locus-touch`. Measured first on main: every pose's refusal, in every op, both orders and both rests, was the one raise of the deferred covered touch (`reduce.rs` `settle_deferred`, a `DeferredTouch`'s refusal), on a rim whose covered arc touches the partner wall mid-span and which nothing split. The crossing layer now reads a covered edge it would defer against the locus its parent was glued `Tangent` along (`reduce.rs` `touch_on_glued_locus`, the glue's `GluedPairs::tangent_locus`, a `Curve3`): the edge meets the partner face where it meets that locus, split and recorded there as a vertex on the locus is, and the edge join takes the split back where nothing makes it a corner. Rows: `sweep/tests/a_touch_on_a_glued_tangent_line_reads_the_glues_decision.rs`, at ε default, 1e-6 and 1e-12. Every op builds at its closed form, tier 3 and 3′, but the op whose crescents are material (the plate less the cylinder, the hole outside; their common part, the hole inside), which owes the two coincident cusp edges no arm builds and refuses `CarryRefused` on the walls' face–face record; that form is `a-material-crescent-tangent-line-builds-two-coincident-cusp-edges`, whose row now carries the evidence.
