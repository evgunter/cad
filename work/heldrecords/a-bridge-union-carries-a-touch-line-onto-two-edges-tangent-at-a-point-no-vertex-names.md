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

## 2026-12-15 — where the point is named: a fork, not settled by ratified text

Ratified text does not say a face pinched at a point, or a carried record's end, gets a vertex. What it does say points the other way:

- The carry (`crates/topo/README.md`, "One carry", from `[ev]` PR 4749, commit `a2090eeb4d`): two cells an op minted on a record's two cells that meet at a point take the record's landing, and the boolean's tool decides each such meeting at its door and cites that decision beside the record. The landing on `EdgeEdge(31v3, 42v1)` is that case. Nothing in the text mints a vertex there.
- D1's records (the same README): "a crossing of two edge interiors has no bound, and its edge–edge record backs it".
- The vertex case does not mint a vertex either. The touch line's other end, `(0, 2, 0.25)`, is the rod's bottom cap circle touching the plate face inside the circle's arc: an edge–face record, with no vertex. A vertex there would be `JoinableVertexAtRest` under maximal edges (tier 3): the circle's two halves carry one curve between the same two faces. So a rule that names every touch end by a vertex cannot hold for this sibling.

The options:

- **A. The gate reads a point meeting of two edge interiors that their record names.** This is EMBEDGATE's crossing row (`the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid`), widened to tangent meetings and curved edges. Each edge's rim would be cut at the meeting for the question alone, as the vertex-in-an-edge reading already does. The edge–face point end (`(0, 2, 0.25)`) needs the matching reading. The bodies stay as ratified text describes them. The open question is whether the record names the point well enough for the tie rule ("named by a record or a key, never by where it lies"), since the gate has to locate the meeting itself.
- **B. The boolean mints one shared vertex at the meeting.** It splits both minted edges there: four edges, which is not joinable. The pinched face either visits the vertex twice or splits into its two lobes. The record then lands as face–face plus structure. This is a new rule for the boolean. It does not reach the edge–face end, and it moves bodies that every door builds.
- **C. The carry mints the vertex where it lands the record.** The carry is ratified as placement only, so this changes what the carry is. It has B's edge–face gap too.

Recommended: A.

### A gap on the boolean side, whichever option is chosen

The landing on `EdgeEdge(31v3, 42v1)` cites the carried record alone (`Cites([Carried { .. }])`), not a door decision. The cause is `Landing::minted` in `records::landings` (`crates/topo/src/boolean/records.rs`), which is `(a_point || b_point) && a_minted && b_minted`: only a pair with a vertex counts as a minted meeting. Two minted edges meeting at a point do not count. So:

- the boolean's carry (`ops.rs`, the `l.minted` arm that calls `minted_meeting`) cites no decision for them;
- `CarryRefusals::placed` (split, shell and replace-face, the blend's naming) never refuses them `MintedMeeting` where the lineage is not one cut's;
- the guards in the merge after the parting, the reduction's ring tie and `slit.rs` never see them.

`minted_meeting` (`ops.rs`) has no edge–edge arm. This follows option A: under B the meeting becomes structure, and the gap goes away.

**Sweep.** I searched for `l.minted` / `landing.minted` and for every caller of `landings` and `carried_onto` / `carried_through`. All the doors read the one predicate.

**Blind spot.** The predicate reads the cells' dimensions, not how the cells meet. It cannot tell two minted edges meeting at a point from two meeting along a span. I could not search for this statically: telling them apart needs the census's reading of the pair.
