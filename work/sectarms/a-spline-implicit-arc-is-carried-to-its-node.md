---
id: a-spline-implicit-arc-is-carried-to-its-node
kind: unit
title: A NURBS x implicit arc is carried to its node, certified by limb 3's graded tube
status: review
opened: 2026-11-12
priority: P1
cost: H
branch: sectarms/spline-node-at-rest-osculating
pr: 9826
---


Split out of `the-join-reads-a-spline-implicit-section` by the SECTARMS
orchestrator (2026-11-12). Ev approved the design in PR 6829, fork row
262: "i'm not sure about the considerations here, but this sounds
broadly reasonable". It follows the join because both change the
carried component's pad (`CarriedComponent::pad`).

## What

Stage 3b (PR 6811) ends each arc's march on entering its node's grown
Krawczyk box (`Critical::region`, up to 1/16 of the patch wide) and names
the ray it leaves along. This unit carries every such arc on to its node,
as `crates/geom-brep/README.md` C2 (limb 3 at a node end) and C5 (the
spline × implicit node listing) state:

- the carrier's span ends at the node's point, with the named ray as
  its end tangent; samples inside the box are settled onto the section;
- limb 3's chart tube reads its radius per box, narrowing toward the
  node; its last box holds the node, with the node's own reading as
  its claim, re-read about the edge's end vertex at rest;
- the ray is the sector holding the chain's last boxes, checked against
  the end tangent, so `ray_of`'s chord-and-45° pick retires;
- the pad a site reads is per box; a site within about `√(εR)` of the
  node, and not at it, escalates.

Known costs: `chart_tube` (once `chart_tube_windows`) takes one uniform pad and `one_arc` has
no end arm for a chain ending at a node box; the per-box pad reaches
`SsiTube`, `Tube::of` and `CarriedComponent::pad`, and so the cylinder
and torus carried lanes' types. Add a named row for a nearly osculating
node (a 1 m sphere against a wall whose curvatures at the node are within
1% of the sphere's). If it fails on enclosure width, the remedy is `∇φ`
read through φ's Hessian (as `sweep/critical.rs::read` forms it) inside
the same test. Rows for `two-node-reading-arms-no-row-reaches.md` land
with this unit.

## Done when

Every arc of a spline × implicit node is carried to the node's point,
limb 3 certifies it at trace time and at rest, `ray_of`'s chord pick is
gone for spline nodes, and the nearly-osculating row is in.

## Where it stands (`sectarms/spline-node-carry`)

The trace half is built:
- **Carry to the node.** Every arc of a spline × implicit node is carried
  to the node's point (`ssi::ends::Ends::enter`). It is graded toward the
  node, finer within a few last chords of it (`NODE_GRADE_FINE`).
- **The node's box.** Limb 3's chart tube is graded per box and ends in
  the node's own box. That box is bound to the carrier's end by the
  node's reading, and to the node's settle reach
  (`ssi::node::node_box`).
- **The ray** is the sector holding the chain's last box, checked
  against the end tangent (`spline_implicit::ray_at`; `ray_of` is gone).
- **The pad** is read box by box (`CarriedComponent::boxes`), and a site
  in a node's box escalates.

The at-rest half is too. A chord of a node arc certifies at rest, its
node end read about the edge's end vertex: PR 7537 images the carrier
on its own graded knots
(`node_rows::a_carried_node_arcs_chord_certifies_at_rest`;
`a-node-arcs-chord-misses-its-at-rest-chart-image`, closed).

The nearly osculating row is in
(`node_rows::a_nearly_osculating_node_is_carried_to_and_certified_at_rest`):
a 1 m sphere on `z = 0.505x² + 0.495y²`. Two first-order readings failed
on enclosure width there, each following the surfaces' own curvatures
where the quantity read follows their relative one:

- limb 3's slope of `φ` across the arc straddled over every window, at
  every rung of either ladder and every node grade. It is now met with
  the slope read about the window's middle through `φ`'s Hessian
  (`ChartPhi::met_along`);
- the accounting's exclusion of a cell on the wall's box then ran out of
  cells. A cell is now also read about its middle to second order
  (`ChartPhi::clear_of_zero`).

At ε 1e-7 to 1e-11 the pair carries its four arcs and their chords
certify at rest. At 1e-6 it escalates in the band. At 3e-12 and 1e-12 it
refuses unaccounted
(`a-side-end-the-arithmetic-cannot-place-within-eps-refuses-after-every-rung`).

Neither reading is taken about a window on a crease
(`ChartPhi::about_middle` answers `None` there), so
`a-zero-width-window-on-a-crease-reads-its-derivative-from-one-side` is
not touched: such a window keeps its first-order reading.

The rows of `two-node-reading-arms-no-row-reaches` are in.
