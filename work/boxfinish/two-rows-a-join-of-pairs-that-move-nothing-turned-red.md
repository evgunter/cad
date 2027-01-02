---
id: two-rows-a-join-of-pairs-that-move-nothing-turned-red
kind: issue
title: Since PR 11156 a sector off a rod's rim and a brick through a cut loft's corner refuse where their rows build
status: open
opened: 2026-12-28
priority: P2
---

Two rows of `sweep::all` turned red with **BOXFINISH's PR 11156**
(`bd104e0bf97`, "a join compares no two pairs whose order moves nothing"):
each passes on the merge before (`0baf723a35c`, #11362) and fails on the
merge, run alone at ε 1e-6 (GREEN, lane A, round 13). Main `8f146354bcb`
reads the same.

- `a_body_on_a_rods_cap_glues_as_its_rim_reads::a_sector_with_its_corner_off_the_rim_refuses_a_half_ball_off_it_the_other_way`,
  at every ε: `Escalated` on `Coincidence(VertexOnCoveredFace, Spent(Junction))`,
  its margin twice the corner's offset off the rim, where the row wants the
  refusal it names.
- `a_brick_through_what_a_cut_took_from_a_loft::an_upright_edge_through_the_corner_meets_it_where_it_is_still_there`,
  at the default ε and 1e-6: `Join(BooleanJoin(RingIslandUnread { .., kind: Nurbs }))`
  at `Kept { x: 9.0, z: 9.0 }`, where the row builds. **It builds again** with
  PR 11975, which reads that ring, and its pin is out (PR 11582, which carries
  11975 to main).

PR 11156's body counts what it builds and refuses on the same documents, and
neither row is among them. Not traced: which of its readings (the island's
paths aimed at the closing chord, `on_one_segment`'s fold) each row meets.

What is left is the first. GREEN pinned both at main's stop
(`work/green/main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa.md`).

**Done when** the first reads as it did before PR 11156, or the new refusal is
shown right and the row re-pinned to it, and its pin comes out.

**Band.** P2: two refusals where a body built, on rows of the suite; no wrong
body.

## A third row, at 1e-6 (GREEN, lane B, round 14)

`bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order` (`crates/sweep/tests/bisector_nodes.rs:549`, slow set) turned red at 1e-6 with the same merge. It passes at `0baf723a35c` and at ONEROUND's PR 11608 (`dca04290bb6`), which last greened it, and fails at `bd104e0bf97`. Bisected locally over the 213 merges from PR 11608 to the 12-27 nightly's `654cfd53fa`. The 12-27, 12-28 and 12-29 nightlies have it red at 1e-6.

At *one cap past*, `0.03·√escalate` off the node (94.87 zeros), the six cells no longer answer alike:

```text
OneCapPast, 94.86832980505139 zeros off: every operation and order answers alike:
[ArcTangent, ArcInBand, ArcTangent, ArcInBand, ArcTangent, ArcInBand]
```

Each cell refuses typed, but `A`-first cells read the arc beside the node as tangent and `B`-first cells read it as in band. So the answer follows the operand order where the row wants one answer. No body is built in any cell, so no wrong body. GREEN pins it at 1e-6 on this row. At the default and least ε the same test stops at another pose, since EMBEDCORNER's PR 11495 (`embedcorner/a-rim-near-a-node-at-root-escalate-refuses-a-less-b-on-its-into-corner-bend-since-pr-11495`).
