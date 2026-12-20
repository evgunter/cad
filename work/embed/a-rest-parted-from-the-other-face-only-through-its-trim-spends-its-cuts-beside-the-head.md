---
id: a-rest-parted-from-the-other-face-only-through-its-trim-spends-its-cuts-beside-the-head
kind: issue
title: A rest parted from the other face only through its trim spends its cuts beside the head, where it stands ε past the band
status: open
opened: 2026-12-20
priority: P1
---

Found by `embed/rest-of-an-edge` while it wired the rest ask beside the
part ask in `ask` (`crates/topo/src/clearance/part_distance.rs`, `ask`,
:1799; unwired there). The rest is read as a part, by
`distance_to_face` (:639), and on that branch only by the test door
`rest_reads` (`crates/topo/src/clearance.rs`, :469).

**What it blocks.** With the rest ask wired, `topo::all`'s
`the_fin_crown_winds_as_a_solid::the_fin_crown_is_embedded_at_the_gates_budgets`
goes red at every pose. The valid fin crown refuses
`Budget { stop: RunCuts }` (at rest, faces 2v1 and 6v1). Main passes
it.

**The shapes.**
- **The fin crown's slit**
  (`crates/topo/src/test_support_meeting.rs:1145`, `posed_fin_crown`).
  - Edges 9 and 12 leave the vertex `(1.5, 1, 0.4)` about 1e-6 rad
    apart. Each is read against the face across the other.
  - Over the rest's first stretch, the edge's carrier distance starts
    at `9.28e-9`, inside the band, and grows at `8.2e-7` per unit.
  - Its distance to the face as trimmed is the head's level, reached
    through the trim.
  - Every cut lands in the trim's fringe near the head (`[0, 0, 0,
    4096]` or `[0, 0, 4090, 6]`).
  - Count and cost: 4 rests at rest, 8 at each other pose, about
    0.8 s each (opt-level 1).
- **The slotted pyramid at `s = 1e-6`**
  (`crates/topo/src/rest_rows/mod.rs`, `slotted_base`, :11).
  - 4 of its 144 rests: the edges from the apex to `(3, ±s, 0)`.
  - Each is coplanar with the face it is read against: carrier
    distance `[-7.8e-16, 6.7e-16]`.
  - 17 810 fringe cuts land near the head, against 1 460 at
    `s = 1e-3`.

**Why.** The head is within the band to ε (DESIGN `[topology.tiers]`,
today's means `K·ε + ε`), so a rest starts ε past the band. Some rests
have a carrier distance inside the band, or zero. For those, the
carrier reading cannot lift the rest's low end past the band; only
cells decided outside the face's trim can. Along the stretch where the
distance is within a few ε of the band, deciding that at a margin of ε
takes cells about ε across. That is past `RUN_CUTS`
(`crates/topo/src/injective/near_run.rs:34`), so the pair refuses on
its budget. Read from a head at two bands, every one of these rests
clears, in about 10 µs each at the fin crown.

**A reading that would decide them.** Take a point whose foot on a
plane face's carrier lies outside the face. Its distance to the face
is its distance to the face's boundary, because the nearest point of a
planar region to such a point lies on the region's boundary. So take a
straight piece whose projection is decided wholly outside a plane face.
Its low end is the least segment-to-segment distance to the face's
boundary edges; curved edges are read by their pieces' enclosures.
- This bound is exact in any pose.
- At the slit, it decides the rest at its start.
- It is a new means beside "the face's surface less what is decided
  outside its trim", not a new principle.
