---
id: a-rest-parted-from-the-other-face-only-through-its-trim-spends-its-cuts-beside-the-head
kind: issue
title: A rest parted from the other face only through its trim spends its cuts beside the head, where it stands ε past the band
status: closed
opened: 2026-12-20
priority: P1
closed: 2026-12-20
---

Found by `embed/rest-of-an-edge` while it wired the rest ask
(`crates/topo/src/clearance/part_distance.rs:1774`, `ask`). The rest is
read at `:1821` by `distance_to_face` (`:640`).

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
  (`crates/topo/src/rest_rows/rows.rs:138`, `base`).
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

## Built (2026-12-20, `embed/rest-trim-bound`)

`part_distance::by_projection` (`crates/topo/src/clearance/part_distance.rs`)
reads a straight part, or a point, beside a plane face by projecting it
onto the face's plane.
- **When it is asked.** Where the part's distance to the trim is past
  the band (`trim_low`, which the caller already reads), it is asked
  ahead of `by_placement`.
- **Deciding the side.** The projection `S′`'s distance to the trim is
  read by `NearRun`. Where it is decided above zero, `S′` meets no
  boundary of the face, so it lies wholly on the face or wholly off it.
  One station, placed within that distance of `S′`'s middle, says which.
- **Off the face.** Every point's nearest point of the face is then on
  its boundary, so the part's distance to the face is its trim
  distance: `Clear`.
- **On the face**, or not decided: `None`, and the cells read as before.
- **Scope.** It serves the part ask today and the rest ask once wired.

Measured with the rest ask wired locally (not committed), f64, opt
level 1:
- `topo::all` `the_fin_crown_is_embedded_at_the_gates_budgets`: green,
  1.9 s.
- `clearance::vertex_alone_rows` (the pyramid at `s = 1e-5`): green,
  1.9 s.
- The hand-over table:

| Body | Rests | Rests' time, before → after |
|---|---|---|
| pyramid s=1e-6 | 144/144 Clear (was 140 + 4 Undecided Cuts) | 4.54 s → 0.009 s |
| pyramid s=1e-3 | 144/144 Clear | 1.77 s → 0.013 s |
| tongue | 84/84 Clear | 1.11 s → 0.002 s |
| neck 0.5 band | still 8 `InBand` (the pinch) | — |

Unwired, on `embed/rest-trim-bound`: topo ci 5465/5465, sweep ci
3051/3051, and the diff's slow set 66/66, all at opt-level 1.
