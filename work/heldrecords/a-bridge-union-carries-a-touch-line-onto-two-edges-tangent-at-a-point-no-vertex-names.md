---
id: a-bridge-union-carries-a-touch-line-onto-two-edges-tangent-at-a-point-no-vertex-names
kind: issue
title: A bridge union carries a plate–rod touch line onto two edges tangent at a point no vertex names, so the gate cannot read the tie
status: open
opened: 2026-12-15
priority: P1
cost: M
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

- Decide where the vertex is minted: the union that builds the pinched face, or the carry that lands the record on the two edges. Either way, both edges are split at the touch's end and the record lands as a VV/VE tie the gate already reads.
- Pin both rows on main's gate, and on `embedgate/gate` once it merges.
- Related: `a-union-bridging-rods-or-a-slab-across-their-touch-line-leaves-the-tangent-line-unrecorded.md` (the same bodies' tangent line, under the flipped gate).

P1: EMBEDGATE's gate landing waits on it (its P1 row above).

## 2026-12-15 — no vertex; the carry decides the meeting

**Ruling** (HELDRECORDS' orchestrator, from ratified text). The point needs no vertex. It stays a meeting of two edge interiors, backed by its edge–edge record:

- the carry (`crates/topo/README.md`, "One carry", from `[ev]` PR 4749): two cells an op minted on a record's two cells that meet at a point take the record's landing, and the boolean's tool decides each such meeting at its door and cites that decision beside the record;
- D1: "a crossing of two edge interiors has no bound, and its edge–edge record backs it".

So the gate's reading of the meeting is EMBEDGATE's, under its crossing row (`the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid`).

**This row's part.** The carry did not treat the meeting as the text says. `Landing::minted` (`records::landings`) counted a minted pair as meeting at a point only where one cell is a vertex. So the landing on `EdgeEdge(31v3, 42v1)` cited the carried record alone, and two minted edges meeting at a point slipped past:

- `placed`'s `MintedMeeting` refusal;
- the boolean's door decision (`minted_meeting` in `ops.rs` had no edge–edge arm);
- the guards in the merge after the parting, the reduction's ring tie and `slit.rs`.

Two minted edges are now a minted meeting where they meet at a point. Point against span is the census's own reading of the pair (`RecordConfirm::edges_meet_at_a_point`, `census::edges_meet_at_a_point`): a line crossing (`Meeting::Cross`) or a curved meeting off one carrier (`Interior::overlap` false). Two edges along one line or one curve stay a plain landing. The door decision's margin is the one that reading decided the meeting by.

**Sweep.** I searched for `l.minted` / `landing.minted` and for every caller of `landings` and `carried_onto` / `carried_through`. All of them read the one predicate, so the fix covers each door.

**Blind spot.** A minted pair holding a conventional vertex already counted as a point meeting and keeps its old reading. Pairs of one edge and one face never count, because a division mints no face (`ops.rs` refuses one).
