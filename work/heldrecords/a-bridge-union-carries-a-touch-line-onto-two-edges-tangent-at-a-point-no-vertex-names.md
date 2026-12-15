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
