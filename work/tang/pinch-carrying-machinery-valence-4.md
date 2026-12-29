---
id: pinch-carrying-machinery-valence-4
kind: issue
title: design - pinch-carrying machinery to support the intersecting equal-radius boolean family (valence-4 section vertices)
status: closed
opened: 2026-08-31
refs: [1353, 1372]
priority: P1
cost: H
design: true
closed: 2026-12-10
---

## From GitHub issue 1377

Opened 2026-08-31; 0 comments.

## Ruling (Ev, in-chat 2026-08-31)

"we definitely need to support that geometry at some point." The typed refusal shipped by VERBS-GERMARMS PR-2 (#1353, `GermFrameCylinderPinch`) is the honest **interim** state, not the permanent answer.

## What this is

The intersecting equal-radius cyl×cyl family's section is two bisector-plane ellipses that always cross at `p ± r·(â₁×â₂)` — self-intersections of the section curve, physically the two sharp points of a Steinmetz solid where the walls are mutually tangent. Producing the union/intersection body requires building **valence-4 vertices** (four arc branches meeting at a point). The at-rest vocabulary already admits them; what is missing is the Boolean's minting of the node (Ev's decision below).

## The measured inventory of what must widen (from PR-1/PR-2; the ordinal-109 dual is re-verifying — fold its findings in before speccing)

- **Vertex factory**: a split vertex currently joins exactly two fragments; the pinch joins four. PR-2's enabling correction already landed one adjacent premise fix (`vertex_on_curved_face` no longer assumes vertices are never interior to a face — falsified by PR-1's own pierce vertex).
- **Chord pairing / join**: runs are paired two at a time; at a pinch, four arcs must be distributed into loops with the correct crossing structure (branch selection is point-dependent — see the chord-lane widening below).
- **Loop walking / containment**: section traversal assumes simple loops; the pinch is a branch point.
- **Tier-3 validation / census**: valence expectations; the result body's census carries two valence-4 vertices.
- **Tangency honesty**: at the pinch the walls are mutually tangent — PR-1's sagitta charge (`bool_pierce_sector_side_curved`) is on the critical path; the second-order sector trilean is the open technical question for definite side-verdicts near the pinch.

## Prerequisites and sequencing

1. **#1372 first** — the family cannot even be *recognized* without the parameter-identity (declared radius equality) channel; that design conversation gates this one.
2. The **chord-lane widening** (PR-2's pre-registered STOP: `SectionCtx` generalized from one-plane-one-conic to a carrier set + point-resolved branch selection, under a bit-identity fence on the plane×wall path — Ev leans widen-in-place over a parallel variant, in-chat 2026-08-31) is naturally the first implementation unit; it is needed for ANY cyl×cyl join, pinch or not.
3. Pinch machinery proper (this issue) builds on both.

Fenced out deliberately (spec, ratified): NURBS-fitting/approximating around the pinch — a plausible body whose census and metering lie near the tangency.

Spec to be drafted as a design doc for ratification after the ordinal-109 dual and its union fix pass land; until then the typed refusal stands.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_016pYMaeU4woYZN8YGdTLfSK

## Home

VERBS: this is the cyl×cyl germ lane's geometry-side acceptance — Wave 2's curved boolean breadth over analytic pairs, VERBS' charter and its `crates/geom-brep/src/ssi*` / `intersect.rs` territory — and the issue names itself as VERBS-GERMARMS' successor.

**VERBS closed** (exit walk ratified, PR #1793); re-homed to
`work/issues/` awaiting an owner.

**Adopted by CURVED** at its opening for dispatch (2026-09-04, Ev's
in-chat direction): the plan's lane that carries this item is in
`work/curved/plan.md`.

## Trigger fired (SEAT, 2026-09-05)

`parameter-identity-channel-to-boolean` closed as delivered by SEAT-6
(PR 1593): the channel exists and `RadiusEvidence` has its production
caller at `germ_section_frame`. Re-opened here by the SEAT orchestrator
because lint refuses a row parked on a fired trigger; CURVED schedules
it. Note for the pinch design: the channel carries stored SCALAR
fields only — axis-flavoured declarations are
`work/wire/axis-flavoured-declarations-have-no-channel.md`.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: the equal-radius family is recognised by ParamSource tokens and RadiusEvidence::Declared; stage 4 replaces that with canonical-form identity at the door. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Released by INTENT stage 4 E (`intent/s4-e-glue-on-zero`) (2026-10-09)

E retires the prerequisite's channel. Equal radii are decided by their margin, and `RadiusEvidence` and `ParamSource` are deleted, so the family is recognised without a declaration. The pinch machinery itself is unbuilt: the intersecting equal-radius pair still refuses `GermFrameCylinderPinch` (`crates/topo/src/boolean/join.rs:2088`). The design and its sequencing stand, less item 1.

## Ev's decision (PR 5020, 2026-10-14)

Approved by Ev. Weighed by a designer pair over two reconciliation rounds (row 137 of
`docs/DESIGN-FORK-LOG.md`); both hold one recommendation. The August
inventory is stale: nothing caps valence, and since PRs 4057 and 4728
the boolean splits a pinch into one vertex per cone and holds several
runs in one ring. What is missing is one event, a point where one face
pair's section crosses itself with no operand edge there (a *node*).

- Mint each node from the section table, a ring of four struts in each
  wall with the sectors' sides fixed by construction (a sibling of
  `vtxfac`'s `RingPlan`); every germ carries the ellipse it rides; each
  ellipse joins as a plane section against its bisector plane, as
  sphere pairs ride their radical plane; the zip's one-vertex-per-cone
  split finishes the body. One new margined read: where each node lies
  in each face.
- At rest: ∩ is V2 E4 F4 (node valence 4), ∪ has valence-4 nodes (6
  where a seam passes), ∖ is two solids on one point key at each node.
  No tier-3 change; ∖'s census touch is a witness for
  `census-cross-solid-curved-pairs-undecidable-on-shell-results`.
- Ratified text: D2's `Intersection` clause, the witness selecting the
  branch (Ev's words, 9f0bb4d915). `GermFrameCylinderPinch` retires; its
  unequal-radius arm is the skew pair's unbuilt quartic class.
- Units: U1 the node (bisector lane first), U2 a node on an operand
  edge, the rename alone.

## Built: U1 and the rename (2026-10-14)

- **The rename** (PR 5072): the intersecting unequal-radius pair refuses as the skew pair's class, `GermFrameUnsupported`.
- **U1, the node**:
  - **PR 5092, the bisector-plane lane.** A branch datum is decided on each germ at mint. Each ellipse joins against its own bisector plane.
  - **PR 5111, the node.** Each node inside a face of both walls is minted as a ring in each wall (`topo/src/boolean/node.rs`, `vtxfac::mint_node`), with the runs' sides fixed by the walls' senses.
  - **What builds:** ∪, ∩ and ∖ for two rods, two bores, and a rod against a bore, at the closed forms (`sweep/tests/bisector_nodes.rs`). A slanted bore's difference is one solid pinched to itself at both nodes, which D1 admits.
  - **The retired refusal:** `GermFrameCylinderPinch` is gone. A node not built refuses `NodeUnbuilt { why }`.
  - **∖'s census touch:** filed on `census-cross-solid-curved-pairs-undecidable-on-shell-results`.

## Ev's decision on U2 (PR 5178, 2026-10-15)

Approved by Ev after four reconciliation rounds (row 147 of
`docs/DESIGN-FORK-LOG.md`); both designers hold the design below.

## Built: U2a, U-lever and U2p (2026-10-16)

U2a (the factored crossing, PR 5192), U-lever
(`u-lever-the-wedge-is-levered-at-the-faces-extent`, PR 5204) and U2p
(the pair reading at the pierce, PR 5203) are on main. The near-node
seam and cap poses build at their closed forms in every op; the √band
ring's one open row is its pcert item.

## Built: U2b (2026-11-30)

Branch `tang/pinch-u2b-node-split`. A seam through a node builds.

- **The sweep** (`boolean/factored_crossing.rs`, `reduce.rs`). Two
  bisector-plane roots Zero apart are one crossing at a node: the edge is
  split once, onto the point the section value lists
  (`split_edge_onto`), and the contact is tagged with the node
  (`node::NodeTag`: the face pair and the side of the axes' meeting
  point, `bool_node_side`). An end on both planes is recorded by the
  endpoint posture and tagged where the face holds it. In band the
  separation escalates `VertexOnVertex`, as before.
- **The node pass** (`boolean/node.rs`, `vtxfac::mint_node`). It claims
  every tagged vertex ahead of the vertex-on-face loop, which skips it
  as the vertex-pair pass does, and mints each node with a site per operand: the
  claimed vertex and its fan, or a ring vertex where the node lies
  inside the face. Each edge through the node takes its sector's side
  (`bool_node_edge_sector`, two reads levered at the radius). An untagged
  node is placed by the containment door's interior walk
  (`contain::interior_placement_on_carrier`).
- **A wall is several faces.** An extruded circle's wall is two
  half-cylinder faces, its two seams half a turn apart, so the
  as-extruded pipe cross puts both operands' seams through both nodes
  (the row's "both seams through one node and none through the
  other" is not what the extruder makes), and a seam's vertex has two
  faces of its wall round it. A tag is per face pair; the tags one
  vertex carries are gathered into one node, and each arc is read on
  the face pair it leaves between.
- **What builds** (`sweep/tests/bisector_nodes.rs`,
  `the_pipe_cross_builds_with_its_seams_through_the_nodes`): the pipe
  cross as extruded and with either rod turned, ∪, ∩ and ∖, both
  operand orders, re-posed, at the closed forms, at ε 1e-9, 1e-6 and
  1e-12. ∪ valence 8 as extruded and 6 with one rod turned, ∩ V2 E4
  F4, ∖ valence 3 where the minuend's seam passes and 2 where it does
  not. The certified scalar builds the Steinmetz pose too.
- **What still refuses.** A rim through a node (`NodeUnbuilt`,
  `OnBoundary`): the vertex has its cap's face round it, U2c's.
  `NodeWhy::OnBoundary` and `GermOnNode` stand until U2c; an edge along a
  branch refuses `EdgeAlongBranch`, pinned on a mitred rod, its in-band
  arm unreached
  (`a-nodes-edge-along-a-branch-refusal-has-no-row-that-reaches-it`).
- **One owner per fact.** Whether an edge passes through a node is that
  edge's own plane-root separation, in either sweep direction
  (`factored_crossing::node_landing`). Where the door lands a node
  crossing on the partner's edge, that edge's separation is read; where
  the door escalates in band of the boundary, every edge of the face
  is. Zero lands on the edge, in band escalates `VertexOnVertex`,
  definite lands by the interior walk. A seam `δ` off a node therefore
  builds in both operand orders or refuses in both, with one kind of
  refusal (`a_seam_near_a_node_answers_alike_in_either_operand_order`,
  at `θ = π/2`, 1, 0.2 and 0.05, ∪, ∩ and ∖). Listed apart there: at
  `θ = 0.05` an offset up to the zero
  (`three-crossings-in-band-along-one-seam-refuse-by-sweep-order`), and
  the cells past the band, which end in the chord's transversality
  fault
  (`work/sectarms/an-edge-within-root-band-of-a-tangency-node-has-its-transversality-escalate.md`).
  Two seams near a node of a shallow pair, neither through it, fault
  in one order
  (`a-seam-pair-near-a-node-at-a-shallow-angle-faults-at-the-split-edges-end`).
- **A rod in a bore as extruded** builds, and its union passes tier 3′: its
  self-touches at the nodes are read across the seam since 2026-12-23.

## Built: U2c (2026-11-30)

Branch `tang/pinch-u2c-rims`. A rim through a node builds.

- **The one-sided fan** (`boolean/vtxfac.rs`, `read_site`, `site_fan`,
  `mint_node`). The sweep already splits a rim at a node and tags the
  vertex (U2b). The node pass now reads that vertex's star in two
  steps. Each operand's star is read on its own: every edge's sector,
  and what follows it round the orbit, a face of the wall or, once, the
  plane cap across a convex rim (`bool_node_rim_wedge`). The rim's
  halves leave into opposite sectors, the wall reaches the sector
  between them on its side, and the sector beyond is the rim's gap.
  Then each star is classed against the partner's material, which ends
  at the partner's rim. A ray in a gap gets no germ and no strut.
- **One run is left.** With every ray live the runs are the node's two.
  A rim leaves two germs and one run between them, the same run on both
  walls: each ray keeps the end of its run it is, the start or the end,
  and the other end goes to the other run's ray, or to the caps' line.
- **Two caps cross in a line** from node to node, minted as the run's
  other germ on the caps' face pair, its direction the planes' line
  signed into both caps (`bool_node_cap_line`).
- **The cap stands where the rim's halves do.** A rim builds where the
  partner's wall keeps out of its cap, so the cap meets that wall at
  the node alone and takes the rim's side of it (`rim_clear`). No read
  is made of it: it is the node's own sector sides, as the value lists
  them. A rod's square end passes; so does a bore's mouth cut steeper
  than the ellipses (`a_bores_steep_mouth_through_the_nodes_builds`).
- **What builds** (`sweep/tests/bisector_nodes.rs`,
  `the_tee_and_the_capped_cross_build_with_a_rim_through_the_nodes`,
  `a_rim_through_the_nodes_builds_at_an_oblique_angle`): the tee and two
  rods both capped at the meeting point, seams off the nodes and at
  them, ∪, ∩ and ∖, both operand orders, re-posed, at the closed forms
  with tiers 3 and 3′, at ε 1e-9, 1e-6 and 1e-12. The tee: ∪ valence 2,
  ∩ V2 E4 F4 valence 4, main ∖ branch valence 4, branch ∖ main valence
  2. Both capped: ∩ V2 E4 F4 valence 4 with the caps' line, at
  `4(1 + cos θ)/(3 sin θ)`. Also at 60° and 120°.
- **Near a node** (`a_rim_near_a_node_answers_alike_in_either_operand_order`):
  a cap or a rim's vertex off a node, from within the zero out to
  `2·√escalate`, answers as the row's `Owes` says: alike in every order, or
  each by a margin where the pose is in band of more than one decision, or
  by what the cell keeps of a lune. None faults but the two caps below. At
  the band's three edges each cell builds or refuses typed.
  - *The rim's vertex beside the node.* Past the band the capped rod's
    seam crosses the partner wall beside the node, and the arc from
    there to the node is described by two walls tangent at it. The join
    refuses it as itself, `JoinError::SectionArcTangent`, or
    `SectionArcEscalated` where their angle reads in band, naming the
    chord's face and ends: the arc's own limit, raised where its
    certification refuses, at any node and beside any edge, and no
    refusal of the rim's node
    (`an_arc_beside_a_far_node_refuses_as_itself`;
    `work/sectarms/an-edge-within-root-band-of-a-tangency-node-has-its-transversality-escalate.md`).
    U2b's seam cells refuse the same way, where they ended in the
    certification's refusal carried as an operator's, a fault to a
    caller.
  - *In band of two decisions*
    (`a-seam-near-a-node-on-a-rim-refuses-by-sweep-order`): a partner's
    seam near a node that a rim passes through, and a rim's vertex
    beyond the partner's cap. In the band the orders name different
    decisions, each by its margin. Past it every cell builds.
  - *Faults past the band:* two caps, one at the station and one
    short of it, which mint no node and at right angles end in a join
    desync in every cell
    (`two-caps-one-off-the-station-desync-the-join`).
- **What still refuses, and the two reasons that do not retire.**
  - `NodeWhy::OnBoundary` stands. A rim whose cap the partner's wall
    crosses refuses it: a bore's square mouth, where the rod's wall
    cuts the brick's face in a curve tangent to the mouth at the node,
    two more germs tied with the rim's; and a rod's foot on a plate, a
    reflex rim. Both are pinned, naming the rimmed operand in either
    order
    (`a_bores_square_mouth_and_a_rods_foot_through_the_nodes_refuse_typed`),
    and scheduled
    (`a-rim-through-a-node-whose-cap-the-partner-wall-crosses-is-unbuilt`).
    So do two rims that leave the walls no ray in common, and the
    untagged node on an edge along a branch
    (`an_edge_along_a_branch_through_a_node_refuses_typed`).
  - `NodeWhy::GermOnNode` stands, and no row reaches it, as before U2c
    (`work/sectarms/two-node-reading-arms-no-row-reaches.md`). Every
    vertex on a wall's boundary at a node is now claimed, so what could
    still reach it is a pierce that reads a third equal wall's node, or
    a germ of a ring in the piercing body's own face there. Neither is
    shown unreachable, so the refusal is kept.

## Built: U2d (2026-12-09)

Branch `tang/pinch-u2d-star`. A rim through a node builds whatever its
cap, convex or reflex, clear or crossed (Ev's design, PR 8818).

- **The star** (`boolean/vtxfac.rs`: `read_site`, `site_fan`,
  `fan_runs`, `mint_node`). Each site's edges and face corners are
  classed against the partner's material: an edge or a face of the
  wall by its sector, a cap by its side of the tangent plane, a rim's
  material its faces' sides joined by "and" (convex) or "or" (reflex).
  A germ is minted at each change of class, the section of one face
  pair: a ray (wall × wall), a trace (cap × partner wall, riding that
  pair's component through the node), or the caps' line. The runs are
  the fan's arcs between germs. The caps' line's one read
  (`bool_node_cap_line`) also gives each rim half's side of the
  partner's cap (`rim_half_in_cap`): no read is added.
- **No germ is a point touch.** The pass mints nothing; the rims join
  back across the node where their vertices stand in different solids,
  and the union records the two rims' edge–edge touch.
- **Retired:** `rim_clear`, the reflex-rim refusal, the "no two germs"
  refusal, and `NodeWhy::OnBoundary`. What still refuses has its own
  reason: `CurvedNeighbour`, `TangentNeighbour`, `Corner`,
  `CoplanarCaps`, `TangentRims`, `EdgesInOneSector`, `TwoVertices` and
  `ContactsPastNode` (the claim pass's), `UntaggedBoundary` (the
  untagged edge along a branch), beside `Unplaced`, `EdgeAlongBranch`
  and `GermOnNode`, which is untouched. No row reaches four of them
  (`four-node-refusals-no-row-reaches`).
- **The class as extruded** (U2e, branch `tang/pinch-u2e-seam`). A
  seam at the node beside a rim builds: two edges in one sector have no
  ray between them (the orbit's turn), and a seam in a sector the
  partner's rim cuts takes the side of the partner's cap the sweep read
  where it split the seam at the node (`reduce::LineSides`). The steep
  end, the steep foot, the steep mouth's two rims and the mouth and foot
  at `z = y/2` answer as with the seams off.
- **A seam along the partner's trace** (U2f, branch
  `tang/pinch-u2f-trace`). A line the sweep read lying in the partner's
  cap is on its bound: it folds (`sectors::fold_on_bound`), and the
  germ beside it names it (`Locus::OnEdge`), so the trace is the seam's
  own piece. The square mouth and the foot as extruded answer every op
  as with the seams off, against a rod about `y` through and capped
  either side, a foot about `y` and the obliquely capped rod. Several
  struts of a node site's fan in one corner hang in their arcs' order,
  as a ring's root struts do. `EdgeAlongBranch` keeps its refusal.
- **What builds** (`sweep/tests/rim_star_nodes.rs`), seams off the
  nodes, and at them where the bullet above says: the square mouth,
  the foot, the steep end and the steep foot against a rod through and
  capped either side; two rims with opposite gaps; the mouth against a
  foot and against an obliquely capped rod. Every op, both orders, as
  built and re-posed, at the closed forms, at ε 1e-9, 1e-6 and 1e-12.
  A touch at a node is two vertices on one point key with no record
  (the row's table as amended). Two-solid results' tier 3′ is the
  cross-solid frontier
  (`census-cross-solid-curved-pairs-undecidable-on-shell-results`).

## Remaining

U2's units are built: U2d, U2e (PR 8839) and U2f (PR 8905) with them. The row closes, 2026-12-10. What is left sits on its own rows, none above P2:

- the node refusals no row reaches
  (`four-node-refusals-no-row-reaches`, P3);
- the refusals that follow the sweep's order
  (`three-crossings-in-band-along-one-seam-refuse-by-sweep-order`, P3;
  `a-seam-near-a-node-on-a-rim-refuses-by-sweep-order`, P2;
  `a-seam-pair-near-a-node-at-a-shallow-angle-faults-at-the-split-edges-end`, P2);
- two caps with one off the station
  (`two-caps-one-off-the-station-desync-the-join`, P2);
- the in-band arm of the edge along a branch
  (`a-nodes-edge-along-a-branch-refusal-has-no-row-that-reaches-it`, P3).

## 2026-11-02: a cited site retired (SECTARMS stage 3)

`boolean::join::crossing_cylinder_reading`, cited above, is gone (branch
`sectarms/cylinder-join-reads-value`). The node pass, the factored
crossing and the vertex-on-face classifier read the bisector pose from
the operation's section table: `CylinderCylinderPose::bisector_planes`
(the axes' meeting point and the two planes' normals) and
`PairSection::nodes`. The node's arc tangents are those normals, and no
fresh decision of their turn toward an axis is read. The crossing
through the bisector planes this row describes is unchanged.
