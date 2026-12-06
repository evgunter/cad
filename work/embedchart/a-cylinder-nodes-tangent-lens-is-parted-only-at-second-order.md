---
id: a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order
kind: issue
title: At a cylinder node where both ellipses are shared, the two faces are a lens pinched to the vertex, coincident to first order: only a second-order reading parts them
status: closed
closed: 2026-12-05
pr: 8236
opened: 2026-12-03
priority: P1
cost: H
refs: [a-cylinder-node-reads-no-corner-of-its-two-ellipses, 8052, 8097]
---


## Finding

Split by the orchestrator from `a-cylinder-node-reads-no-corner-of-its-two-ellipses` when node-corner (PR 8052, head `325be1e81c`) read that row's other two corner kinds and left this one refused.

The case: two equal cylinders with meeting axes, tangent at a node, both ellipses shared at the corner. Each face is the wedge of its cylinder between the same two arcs, a lens pinched to the vertex and coincident to first order there. On node-corner's census door it accounts for 280 asks that still refuse (`bisector_nodes`, `verbs_germarms2`, `node_probe_rows`).

What node-corner's implementer found:
- The trace's `f₁ − f₂` (`y² − z²`) does **not** part the lens: it has the same sign on both faces.
- `s₁f₁ + s₂f₂`, with each sign read off its face, does part it, wherever each carrier has one strict sign on the other face's part of the cell. That separator vanishes on both arcs and quadratically at the vertex, so reading it needs a wedge presentation and a product (or Hessian) reading.

## The question

Either:
- build that second-order arm, which changes the `injective.rs` module doc's "second order … is not built"; or
- refuse the lens under a reason of its own, so it is typed rather than falling to `beside_curve`'s unread corner.

The orchestrator weighs this with designers before any unit is dispatched.

## Decided (Ev, PR 8077, 2026-12-03)

The lens rests on PR 8059's `[topology.tiers]` sentence: a contact leaving along one tangent ray is read one order up, at edges and vertices, and the lens node is such a tied vertex. "The two curvatures decided apart" is read off what the faces share: the relative curvature vanishes along both shared arcs and is decided strictly between them. Ev: "the proposal sounds good! and i have no strong opinion on decision 2, so that is fine."

Build the pencil product (both designers): on one cylinder's face, the other's carrier equals μ·P₊·P₋ + R, with R enclosed over the face's image and decided within the band; each plane is signed at first order. The second-derivative rule waits for a witness. Interim, built by node-corner's fix pass on PR 8052: `Uncertified { shared: Vertex(V), arm: SecondOrder }`. Implementer notes from the designers (`analysis/design-fork/node-lens`, round2-A/B): `corner_of`'s both-shared case must admit the one-arc presentation; the cone needs its quadratic form on one nappe; `turn_read` per arc; separator 1 runs only under `two && creased`, so check tier 3's classes on the node arcs first; `parts`'s doc needs one sentence on a carrier moved by ε. Build after PR 8052 lands, and coordinate with EMBEDCORNER, which builds 8059's arm.

## Typed (node-corner fix pass, 2026-12-03)

Both designers of the lens fork (PR 8077) agree on the remainder
whichever way it goes: the lens refuses typed, not as an unread corner.
PR 8052 does that and builds no reading. `injective::lens` names a pair
already stuck together at a vertex `V` where both faces share two
crease edges whose chart curves lean apart at `V` by a decided amount
(`curves_lean`): `departure` then refuses
`Uncertified { shared: Vertex(V), arm: SecondOrder }` instead of
`Departure` at the shared edge. The existing types say it: no new
variant (`CertificateArm::SecondOrder`'s doc now names a lens's vertex
beside a wedge-0/2π edge). Pinned by
`self_intersection_proves_injectivity::a_nodes_lens_refuses_at_second_order`
(`∖`, every pose, both scalars: `Uncertified SecondOrder at a vertex`).
The arm itself is the pencil product above, built after PR 8052 lands.

## Sequencing (EMBEDCHART orchestrator, 2026-12-03)

PR 8052 has merged. The pencil arm is dispatched after EMBEDCORNER's PR 8097 (`embedcorner/tied-vertex`, this row's 8059 arm) lands: 8097 keeps a tied vertex in the verdict as a fact of the vertex, and the embedding question reads "a tied vertex" from there, so the lens arm reads that fact rather than deciding the tie a second time.

## Built (embedchart/lens-pencil, 2026-12-04)

`injective::pencil`, read at `departure`'s both-stuck return where `lens`
names the node, under separator 1's guard (`two && creased`; the node arcs
are tier 3's `Crease(Convex)`). On one cylinder face the other's quadric is
`λ·Q + μ·P_e·P_f + R`, `R` a quadratic about the node enclosed over each
one-arc presentation's image and decided within the band in metres; each
plane signed on the face presented against its one arc (`present` with that
arc alone shared); the sagitta `κ·run²/2` past the band; tier 3's turn per
arc. It splits while a cell reaches more than the node's corner or a one-arc
presentation is `Local`, and refuses `SecondOrder` otherwise. Tier 3 keeps no
tie at the node (`work/embedcorner/tier-3-keeps-no-tie-at-a-lens-node.md`), so
the parting is the pencil's own reading. The pin is
`a_nodes_lens_is_parted_by_its_pencil`.

## Landed; closed (EMBEDCHART, 2026-12-05)

PR 8236 (`embedchart/lens-pencil`) merged at head `c20e6d0cfd`, after a
dual review (both APPROVE-WITH-FIXES at `1837d86ada`) and an 11-item fix
pass. The census door now reads `SecondOrder` at a node 343 → 14, and
Embedded 1342 → 1630, with nothing moving from `Crosses`. Follow-ups are
filed in the PR body.

The PR raised two design questions:
- **Tier 3 keeps no tie at a lens.** Both reviewers judged it Ev's call
  and non-blocking. It is recorded on
  `work/embedcorner/tier-3-keeps-no-tie-at-a-lens-node.md`.
- **What a carrier separator concedes.** `parts`' doc says a carrier
  moved within the band reads as on it, set against `[topology.tiers]`'
  "the verdict then holds for the whole family". Not raised separately:
  Ev's ruling on PR 8077 decides R within the band, and the same clause
  says the band decides at every scalar (`16ddc09a483`), so the doc
  describes a ratified reading rather than adding one. Both reviewers
  agreed it is non-blocking.
