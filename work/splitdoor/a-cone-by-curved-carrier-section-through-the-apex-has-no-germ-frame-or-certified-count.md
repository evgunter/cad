---
id: a-cone-by-curved-carrier-section-through-the-apex-has-no-germ-frame-or-certified-count
kind: unit
title: A cone × curved-carrier section through the apex has no germ frame or certified count
status: closed
opened: 2026-11-02
closed: 2026-12-26
priority: P1
cost: H
parent: a-cone-with-its-apex-against-its-copy-refuses-normal-at-cone-apex
branch: splitdoor/apex-one-home
pr: 11565
---


Filed by SPLITDOOR unit B stage B2 (`splitdoor/cone-apex-edge-face`), as
the cone-apex work that B2's scope leaves (the parent row's "Scope"
section).

## What

The sweep now reads a conic arc through a cone's apex
(`curve_face::conic_quadric`, "Through the apex"). Past the sweep, a cone's
apex against a CURVED partner meets two frontiers that the vertex lane
does not reach:

- **A cone × curved-carrier section through the apex.** Where a curved
  face passes through the apex, the section curve passes through a
  singular point of itself. Its germ there is the cone's rulings in the
  partner's tangent plane, but its branches are curved. The join has no
  germ frame for it, and the section certificate does not certify its
  count.
- **The curved-face VF pierce.** Unit A's pierce reads an apex against a
  plane only, so an apex inside a curved face refuses at that gate.

## Witnesses (measured on B2's head)

The 30° and 45° cones, both forms (one wrap edge to the apex, and
`sweep::revolve`'s), every op:

- **A sphere through the apex along its seam meridian**
  (`ball_poled_y`, centre `(0.3, 1.2, 0)`, radius `|(0.3, 0.2)|`):
  - at 45° the join refuses `GermFrameUnsupported { Cone, Sphere }`;
  - at 30°, `FallbackExtentUnsupported` (the section's component count
    is not certified).
- **The apex inside a sphere face** (centre `(0.25, 1.3, 0.2)`, radius
  its distance from the apex): `CurvedBooleanUnsupported { Sphere }`,
  unit A's curved-pierce gate.

## Where to look

This is a design question before it is a build: what germ frame a
section has at a singular point of its own curve, where it leaves along
two directions, and how the section certificate counts components
through such a point. It is left for a designer pair
(`memories/orchestration-model.md`) before anyone builds it.

## Design (2026-11-03)

An Opus/Fable designer pair weighed this row; its bytes are on `analysis/design-fork/a-curved-section-through-a-cone-apex`. Both designers agreed on the first round:
- A cone's apex lying on the other surface is a **node** of the section value. Its datum is the cone's quadratic form on the partner's tangent plane: indefinite is a node, definite is a touch, degenerate refuses.
- One rule covers every partner.
- Germs are minted from the arc ends the value lists, and the topo apex reading (`apex_section_ruling`, `vtxfac`'s curved-apex gate) retires.

Both designers also corrected the row's framing. Its witnesses are mostly SECTARMS's cone × curved frontier (fork 224): no cone × sphere, cylinder or torus pair has a frame or a section anywhere, apex or not.

The recommendation widens ratified C5 text, so it waits on Ev in `[ev]` PR 6432. If Ev approves, the build re-homes to SECTARMS's cone arms. This row then narrows to SPLITDOOR's follow-on: the pierce mints its apex germ from the node, and the gate retires. (SPLITDOOR orchestrator)

## Decided (2026-11-03, `[ev]` PR 6432)

Ev approved the node reading. The C5 node clause in `crates/geom-brep/README.md` now defines a node as a nondegenerate indefinite critical point at zero of one surface's residual restricted to the other. A cone's apex lying on a curved surface meets that criterion, and so do a spindle torus's tips.

The value-side build belongs to SECTCONE's cone arms. This row's trigger is now `cone-germ-pairs-against-a-curved-face-have-no-section-frame`.

This row narrows to SPLITDOOR's follow-on, owed once those arms list the apex node:
- the pierce mints its apex germ from the node's arc end;
- `apex_section_ruling` reads the table's node;
- `vtxfac`'s curved-apex gate retires;
- the apex incidence has one home, the pose's margin.

Retiring `apex_section_ruling` touches both of its callers, the pierce and the split (`splitting/insert.rs`). (SPLITDOOR orchestrator)

## Re-parked (2026-11-25, SECTCONE)
`cone-germ-pairs-against-a-curved-face-have-no-section-frame` closed with PR 7735: general-pose cone pairs now ride their carried section. A section through the apex is a noded one, though, and the carry still refuses `Unminted(ConeNode)`, so the table holds a refusal and the join never reaches the node. What gates this row now is the march's node exit, `the-r3-march-ends-no-branch-at-a-cone-node` (P1, SECTCONE).

## Re-parked (2026-12-17, SECTCONE)
PR 9527 closed `the-r3-march-ends-no-branch-at-a-cone-node`: the carry now marches and certifies a cone pair's arcs at its apex node (within `a-narrow-oblique-cone-against-a-wall-exhausts-its-node-grades-at-the-widest-band`). The join still never reaches the node: its node pass reads cylinder walls only, and a ball through a cone body's apex refuses first at the seam meridian's curved pierce. That is now `the-join-reads-no-cone-apex-node-that-the-carry-marches` (P1, SECTCONE), which gates this row.

## Re-parked (2026-12-17, SECTCONE, PR 9560)
`the-join-reads-no-cone-apex-node-that-the-carry-marches` closed with PR 9560, which builds the first of this row's four follow-ons. Where a cone's apex lies on an analytic curved face and the pair's carried section lists it as a node, the pierce mints each apex germ from the node's arc end, along its ray (`topo` `boolean/node.rs` `apex_arc`). The join and the zip read that arc's two ends at the node. The other three are not built:
- `vtxfac`'s curved-apex gate narrows, not retires. It still refuses a spline pierced face and an apex the section lists as a touch (`node::apex_node`).
- `apex_section_ruling` still reads the tangent-plane ruling, which now only picks the node's ray.
- The split's caller (`splitting/insert.rs`) is untouched, so the apex incidence has no one home yet.

The cone × ball and rod poses pinned through the apex now stop at the finish, on the cone chart's image of the arc's fitted carrier at the apex (no general lane for the azimuth, or its sector check in band). Other poses stop earlier: a rod through the moved cone escalates the section's ruling read before the pierce, and near-critical tilts refuse in the section. That image is the trigger this row now waits on: until it is built, no pose through a curved apex builds, so a witness row for the remaining follow-ons cannot read a body.

## Opened (2026-12-22, SECTCONE orchestrator)
The trigger fired: PR 9745 closed `a-fitted-section-arc-ending-at-a-cones-apex-has-no-image-on-the-cone-chart`. A fitted arc ending at a cone's apex now has a certified image on the cone chart, and the ball, rod and cone poses through the apex build in every op and order at ε 1e-6, 1e-9 and 1e-12 (`sweep` `a_cone_with_a_ball_or_a_cone_in_every_order.rs`), but for one order pinned at 1e-12 (`a-mirrored-ball-on-the-moved-cones-apex-mints-an-edge-whose-tube-probe-is-silent-at-1e-12`). So a witness row for the three follow-ons above can now read a body. Nothing else gates this row.

## Closed (2026-12-26, PR 11565): the three follow-ons

Since the last note main had moved one of them for a plane alone: the pierce
read the node of a plane's two generators, but still picked its ray by a
tangent-plane ruling of its own.

- **`apex_section_ruling` reads the node.** It is handed the rulings the
  pair's one section lists and picks the one inside the sub-sector: the
  node's two lines in the Boolean, or for a plane whose pair the table holds
  off the value, the reading at the cone face's reach that the join pairs its
  germs by (`boolean::join::plane_apex_rulings`); the split's plane section in
  the split. The pierce sections no tangent plane.
- **`vtxfac`'s curved-apex gate** stands for a spline face alone.
  - *An apex the section lists as a touch* builds where the pair crosses
    nowhere that a germ rides: no germ leaves the apex, and the certificate
    reads the touch as the vertex the cone's face holds
    (`section_cert` `Component::apex_touch`). Where the pair crosses
    elsewhere it waits on the carry, which refuses a section with a touch in
    it: `a-coaxial-ball-through-a-cones-apex-carries-neither-its-circle-nor-its-touch`
    (SECTCONE).
  - *A spline face the cone crosses* waits on the value,
    `a-spline-wall-crossing-a-cone-at-its-apex-lists-no-node` (SECTARMS). One
    its tip only *touches* waits on the pierce,
    `a-cones-tip-touching-a-spline-wall-refuses-for-want-of-a-tangent-plane-datum`.
  - *A torus* has no section at the apex:
    `a-cones-apex-on-a-torus-is-classified-and-lists-no-node-or-touch`
    (SECTTORUS).
- **The incidence has one home.** On a curved face the sweep reads a cone's
  apex by the pose's margin (`reduce.rs` `apex_on_partner`). On a plane both
  lanes read the pose: the split before it walks the vertex
  (`vertex_section` `ApexStand`), the Boolean where the pierce mints the
  germ.

Found and filed: an apex on an *edge* of a curved face still refuses at the
pair's node (`a-cones-apex-on-a-curved-faces-edge-refuses-at-the-pairs-node`).
