---
id: tier-3-hands-a-coincident-tie-to-the-gate
kind: issue
title: Tier 3 hands a coincident tie (two edges along one carrier at a vertex) to the at-rest gate instead of passing or refusing it
status: dispatched
opened: 2026-12-04
priority: P1
cost: M
refs: [the-edge-edge-and-point-record-confirms-read-no-material-sides, 8222]
branch: embedcorner/coincident-tie-to-gate
---


Filed 2026-12-04 by the EMBEDCORNER orchestrator, from Ev's ruling on PR 8208: DESIGN `[topology.tiers]` item 3, "two edges leaving a vertex along one carrier … are not a tie but a coincidence".

## What

`tied_vertex::settle` handles a `HigherOrder` tie on one carrier two ways today:
- two lines pass silently (`Settled::StraightPair`, `crates/topo/src/tied_vertex.rs`);
- two arcs of one curve refuse `TiedVertexUnread { HigherOrder }`.

Under the ruling, both are a **coincidence**. Tier 3 finds it, keeps no fact of it, and hands it to the at-rest gate. The gate reads its two material wedges with the census's one wedge test (`wedges_overlap_at`). It refuses one that no record backs (`UnrecordedContact { EdgeEdgeOverlap }`). For lines, shared bounds still back the pair until PR 5967's interim exemption retires, in the order 5967 set.

## Blocked on

- **PR 7481** (`heldrecords/split-on`): the split records the coincident edges it mints. Without it, the keel half moves from a `HigherOrder` refusal to an `UnrecordedContact` refusal.
- ~~The edge–edge confirm reading sides~~: landed in PR 8222 (2026-12-04), so the gate now reads a recorded edge–edge overlap's wedges. The censusread row stays open for the point, edge–face, crossing and vertex lanes, which a coincidence does not need.

## Witnesses

- **The keel** (`crates/sweep/tests/a_curved_keel_in_the_plane.rs`): the split's slit half finishes, and its reversed graft refuses.
- **The straight one-end slit** (`crates/topo/tests/a_doubled_line_does_not_revert.rs`): its sides are read, where today they pass unread.

The designers' sequence and their probe (59 topo/sweep tests reach a tied coincidence) are in PR 8208's body, along with `design/tied-arc-sides-tier.md` on `embedcorner/design-tied-arc-sides-tier-a|b`.

## 2026-12-04: the bar names tier 3′ beside an unread wrong-side pair (PR 8222's review)

Found by the review of `embedcorner/confirm-reads-sides` (PR 8222,
`review/confirm-reads-sides.md` on `embedcorner/review-confirm-reads-sides`,
Claim 4). The gate's bar (`Bar::of_gate`, `crates/topo/src/validate.rs`)
names `Tier3Prime` whenever the body holds a record and every record
confirms. It says nothing of a coincidence the body holds no record of.
So a wrong-side pair the shared-bounds exemption leaves unrecorded (the
slit keel reverted, whose two edges share both bounds) beside any one
confirmed record finishes `Tier3Prime`, though the gate read no side of
it. PR 8222 has the gate read the sides of every recorded overlap; this
pair is unrecorded, so it is this row's and the exemption's: the bar is
true once tier 3 hands every coincidence it finds to the gate.
