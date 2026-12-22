---
id: a-rest-parted-from-the-other-face-only-through-its-trim-spends-its-cuts-beside-the-head
kind: issue
title: A rest parted from the other face only through its trim spends its cuts beside the head, where it stands ε past the band
status: closed
opened: 2026-12-20
priority: P1
closed: 2026-12-20
---

Found by `embed/rest-of-an-edge` while it wired the rest ask beside the
part ask in `ask` (`crates/topo/src/clearance/part_distance.rs`, `ask`,
:1796; unwired there). The rest is read as a part, by
`distance_to_face` (:639), and on that branch only by the test door
`rest_reads` (`crates/topo/src/clearance.rs`, :471).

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
  - 4 of its 144 rests: the edges from the apex to `(3, ±s, 0)`. The
    same 4 read `Undecided(Cuts)` at `s = 1e-5` with the projection
    off (PR 9713's first review).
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

Built on the one placement that row
`a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim`
decided (its item 2; this row is its item 4). It is not a predicate of
its own.

- **The placement.** `cell_region::near_region_lifted` places a set of
  a face's carrier read about a piece (`cell_region::Near`): the
  carrier points within a reach of the piece.
  - Step 1 clears every stop of the trim past its certified error, by
    the piece's own distance to the stop from below (a `NearRun` per
    stop) less the reach. This is the same comparison
    (`cell_region::stop_clear`) a cell's ball is cleared by.
  - Step 2 places one station of the set.
  - The outcomes are `Inside`, `Outside` and `Undecided`.
  - A cell is still read by its ball (`cell_region_lifted`).
- **This row's reading.** `part_distance::by_projection` asks the
  placement whether a straight part's feet on a plane face lie off the
  face. The feet are its projection, a segment of the plane read at no
  reach. It is asked where the part's trim distance is past the band.
  On `Outside`, every point's nearest point of the face lies on its
  boundary, so the part's distance to the face is its trim distance:
  `Clear`. Any other answer leaves the cells to read.

**What it reads.** B is a new means under `docs/DESIGN.md`
`[topology.tiers]`'s sentence on the bound from below (EMBED
orchestrator, 2026-12-20: no change to the text, and not Ev's): "That
distance is bounded from below over the face's surface less what is
decided outside its trim". The placement decides the part's feet
`Outside`, so the face as trimmed is reached only at its trim, to
within the stop's certified error. The trim distance less that error
is then a bound from below over that same set.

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

**Not reached at the ε sweep's 1e-12, at `Interval` (2026-12-20).**
Two rests of the slotted pyramid at `s = 1e-4` read `Undecided Floor`.
Both are edge `9v1` from `(-1, -1, 0)` to the apex, read against face
`6v1` from faces `1v1` and `3v1`.
- Their head reaches 1.14e-11 from the apex. There the carrier distance
  is 8.8e-12, inside the band (1e-11), and the trim distance, to the
  apex, is a tenth of a band past it.
- From a head at two bands both clear.
- At `f64`, and at `Interval` at 1e-9 and 1e-6, every rest clears.
- **Traced (2026-12-20).** The guess that the stops carry no certified
  error at `Interval` was wrong: face `6v1`'s stops carry `Certified`
  ≈ 1.0017e-12 there.
  - The rests' trim distance (1.09998e-11) passes the band, and the
    projection placement is asked. It answers `Undecided`.
  - The projection's distance to the failing stops is 4.49e-12, against
    the set's reach of 3.8e-12 to 6.3e-12 plus the stop's error.
  - That reach is the station's distance from the projection. It is not
    a loose reading: refining the near run, or reading it against the
    projection's own middle, leaves it where it is.
  - It is the projection's own width. The part's ends are tight (at most
    3e-15), but their projections onto `6v1`'s plane are 4.4e-12 to
    6.4e-12 wide.
  - The projection runs through the `Interval` plane's frame, where the
    normal's width, times the lever from the frame's origin, comes to
    about the margin these rests have past the error.
  - So at ε = 1e-12 the carrier is resolved only to about that width at
    `Interval`. A first report called this a station-offset defect,
    which it is not.
  - A projection taken about a point of the plane near the part would
    shorten the lever, but it needs that point decided on the plane.
    That is a means question, not settled here: filed as
    `the-projection-onto-an-interval-plane-is-as-wide-as-its-normals-width-times-the-lever`
    (P3).
- `rest_rows::every_rest_of_the_slotted_pyramid_clears_at_every_slot_width`
  stands down, at `Interval` only, each half-width whose `s·ε` is under
  1e-15, and says why. The limit goes as `s·ε`, not as one ε (the
  projection row records the sweep).
