---
id: a-bridge-union-carries-a-touch-line-onto-two-edges-tangent-at-a-point-no-vertex-names
kind: issue
title: A bridge union carries a plate–rod touch line onto two edges tangent at a point no vertex names, so the gate cannot read the tie
status: closed
opened: 2026-12-15
priority: P1
cost: M
closed: 2026-12-16
---


Reported by EMBEDGATE's orchestrator (2026-12-15). Its diagnosis is in `work/embedgate/the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid.md` on `embedgate/edge-curve-ties` (`a8adddcf0c`), section "What the two landing-census bodies hold".

## What

`crates/sweep/tests/face_face_touch.rs`:
- `a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it` (the bridge union at `:277`);
- `a_cut_reads_the_records_its_tools_solids_hold` (its tool's `bridged_rod(0.0, true, true)`, `:957`).

Both are valid on main: the volume matches the closed form to 1e-9, and tier 3′ passes with the record. Both are refused on `embedgate/gate` with `SelfContactUnread { solid: 1v1, cells: [Edge(31v3), Edge(42v1)], kind: EdgeCurve }`.

The bridge union carries the first union's plate/rod face–face record (`Cites([Carried { input: 0, record: 0 }])`) onto `EdgeEdge(31v3, 42v1)`:
- `31v3` is a line, the bridge's bottom `z = 0.6` against the plate `y = 2`.
- `42v1` is a half circle, r 0.5, the bridge's bottom against the rod wall.
- They touch, tangent, at `(0, 2, 0.6)`, inside both edges. That point is where the touch line ends under the bridge, and no vertex names it.
- The bridge's bottom face `19v1` is pinched into two lobes there.

The at-rest gate names tie points only by records or keys (the tie rule, `[ev]` PR 8574). So a door that leaves a carried contact on two edges meeting at an interior point no vertex names hands the gate a meeting it cannot read.

## Owed

- No vertex is minted (the ruling below). The meeting stays a point meeting of two edge interiors, backed by its edge–edge record and the boolean's door decision.
- The carry reads the pair through the census's one reading, which names the point and each edge's parameter, and the door cites its decision. EMBEDGATE's gate re-derives the point through that same reading.
- Pin both rows on main, and on `embedgate/gate` once its crossing reading lands.
- Related: `a-union-bridging-rods-or-a-slab-across-their-touch-line-leaves-the-tangent-line-unrecorded.md` (the same bodies' tangent line, under the flipped gate).

P1: EMBEDGATE's gate landing waits on it (its P1 row above).

## 2026-12-15 — no vertex; the carry decides the meeting

**Ruling** (HELDRECORDS' orchestrator, from ratified text). The point needs no vertex. It stays a meeting of two edge interiors, backed by its edge–edge record:

- the carry (`crates/topo/README.md`, "One carry", from `[ev]` PR 4749): two cells an op minted on a record's two cells that meet at a point take the record's landing, and the boolean's tool decides each such meeting at its door and cites that decision beside the record;
- D1: "a crossing of two edge interiors has no bound, and its edge–edge record backs it".

So the gate's reading of the meeting is EMBEDGATE's, under its crossing row (`the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid`).

**This row's part.** The carry did not treat the meeting as the text says. `Landing::minted` (`records::landings`) counted a minted pair as meeting at a point only where one cell is a vertex. So the landing on `EdgeEdge(31v3, 42v1)` cited the carried record alone.

Now there is one reading of how two edges' interiors meet: `census::edges_meet`, reached through `RecordConfirm::edges_meet`.
- **What it returns.** `Nowhere`, `Along` (a run of one line or curve), or `Point`. `Point` carries the meeting point, the parameter on each edge's carrier, and the margin. The reading names exactly one point or refuses typed (`EdgesUnread::NotOne`).
- **Pair order.** It reads the pair in key order, whatever order it is asked in.
- **Who reads through it.** The record's confirm (`confirm_edge_edge`) dispatches through it. The carry reads every pair of two minted edges through it, a conventional vertex read as its closed edge among them, and lands the meeting it names. The boolean's door cites a `MintedEdgesMeet` decision with the margin the reading decided. Nothing re-derives the reading. No parameter is stored on the row: EMBEDGATE's gate re-derives the point through the same reading.
- **What refuses.**
  - A pair meeting at more than one point refuses `CarryRefusal::Unread`.
  - An op with no one cut refuses a point meeting `MintedMeeting`, the slit's parting re-read included.

**Sweep.** I searched for `l.minted` / `landing.minted` and for every caller of `landings` and `carried_onto` / `carried_through`. All of them read the one predicate.
- The merge after the parting mints nothing, so its guard cannot fire.
- The reduction's ring tie divides one side only, so its guard cannot fire either.
- The slit's re-read can reach the guard. It now refuses typed.

**Blind spot.** An edge–face pair never counts as a minted meeting, because a division mints no face.

**Can two minted edges meet more than once, with the decision about one?**
- **Now:** no. The reading refuses `NotOne` before any decision.
- **Before:** the first meeting was taken.
- **Bodies.** Two lines meet at most once. A line or curve on a face–face record along a line (a plane against a cylinder, two cylinders) meets a cut once per edge pair. A record along a circle cut by a secant plane is the shape that could meet twice: a torus on a plate, cut by a box face at `x = c` with `R − r < c < R`. Every pose of that body I tried refuses `Unread` at the torus section's edge–face pair before the carry reaches the edge–edge pair.
