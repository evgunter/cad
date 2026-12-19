---
id: tier-3-hands-a-coincident-tie-to-the-gate
kind: issue
title: Tier 3 hands a coincident tie (two edges along one carrier at a vertex) to the at-rest gate instead of passing or refusing it
status: closed
opened: 2026-12-04
priority: P1
cost: M
refs: [the-edge-edge-and-point-record-confirms-read-no-material-sides, 8222]
branch: embedcorner/coincident-tie-to-gate
closed: 2026-12-10
pr: 8844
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

## Closed (2026-12-10, `embedcorner/coincident-tie-to-gate`)

- **Tier 3.** `tied_vertex::settle` keeps one `Coincident` arm for a pair
  that curves alike and reads as one carrier:
  - two straight sides decided to leave the vertex the same way
    (`same_way`), which pass 5's reading
    (`census::line_overlap`, `parallel_overlap` in key order) reads
    overlapping along a length;
  - two arcs that the census's one-curve reading (`census::curved_overlap`)
    reads as one curve.

  Tier 3 keeps no fact of the pair and refuses nothing for it. It returns
  the pair beside its facts (`rest_facts::Coincidences`); the at-rest gate
  takes it and every other reader says it leaves it. A straight pair alike
  that is not read as one line passes, neither kept nor refused, as on
  main (`Settled::StraightNotOneLine`; its legality is
  `a-short-arm-straight-pair-passes-tier-3-silently-though-its-sense-is-undecided`).
  Two curves that agree to second order but are not one still refuse
  `CurveAlike`.
- **The gate.** `AtRestBody::validate` takes what tier 3 handed on.
  `census::unbacked` refuses each pair that no edge–edge record backs,
  as `UnrecordedContact { EdgeEdgeOverlap }`. A pair a record backs has
  its sides read where the record is confirmed (PR 8222). A `⊔`'s gate
  takes the list and leaves it: its census finds the overlap and reports it at `Bar::Tier3` without refusing it.
- **The shared-bounds exemption.** It was already retired on main (PR
  8721, merged 2026-12-07), so lines need a record too, as arcs do.
- **Witnesses.**
  - The keel: the split's slit half finishes at tier 3′ on its lips'
    record. Grafted reversed, it refuses `CoincidentWedgesOverlap` when
    recorded and `UnrecordedContact` when not.
  - The straight one-end slit: with its record withheld, it refuses
    `UnrecordedContact`; it no longer passes silently.
  - The bar: a wrong-side tied line pair beside a confirmed record now
    refuses `UnrecordedContact`. Before, the gate finished it at
    `Tier3Prime` with its sides unread.
- **What stays open.** An untied coincidence that nothing records still
  finishes unread. For example, the unequal-bricks pinch grafted as a
  cavity, whose two edges sit on two vertices sharing one point key,
  finishes `Tier3Prime` beside a confirmed record. That case is the gate
  search's
  (`work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).
