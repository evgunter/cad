# Review of PR 11138 at 18d0d02b (base c0b974f2): NOT-MERGEABLE-AS-IS

One MAJOR: a conic regression that makes a seeded row in the crate red for about one seed in ten. The line-wall and spiric bounds themselves held against everything I drew. Probes are on `review/clear-first` (323e214e64), described in `probe/review-11138/README.md`.

## MAJOR

**M1. A conic's closed box and its members record differently.** DEMONSTRATED, sure (sent early).
- `a_closed_box_reads_as_its_members::a_closed_box_of_an_edge_and_a_face_reads_as_its_members`, same 200 seeds per ε at effort 1: head red on 23 at 1e-9 and 17 at 1e-6; base red on 0 of 400.
- Replay: `CAD_FUZZ_SEED=0xfc44972baf50c57b`, red on the head and green on the base.
- Box and member both answer no meeting with nothing open. The box says `Clearance +`; the member keeps `SecondHarmonic +…` (also `TorusTilt +…`, `StoredFrameReach +…`).
- Cause, by reading, likely: `unrested` calls an `Isolated` with no meeting `Nowhere` (one verdict), but `Meets` (whole record) once the walk read a residual zero off the run. A box and its member can differ on that. On main only the pose's `Apart` was said once.
- So the leaf is refused with nothing open to split on, and CI goes red at random. The green hosted run does not cover it: that row draws a new seed each run.

## MINOR

**m1. Claim 2 is false for a line's `Tangent` with its touch past the run.** DEMONSTRATED, sure.
- The clearance speaks of the run and the touch of the carrier. The graze's reach over-covers (its π/2 factor), so a run standing about 2.2 `Kε` off can still be `Tangent`. A member is shown clear (`Apart`) while the box refuses `Unsettled(Tangency)` with nothing open.
- Row: `a_touch_past_the_run_does_not_speak_for_the_run` in `tests/review_clear_probe.rs`, red on the head at 1e-9 and 1e-6. On the base it is green, because box and member both refuse.
- Reach is narrow: the run crosses the axis by only a few `Kε`. About 4 to 9 mismatched members per million random boxes.
- Other arms, by reading: `Lies` and a found meeting put a point of the run within the zero. The conics' cull is the whole carrier's. A line through a cone's apex has no clearance. A spiric is never `Tangent` or `Through`.

**m2. The PR disarms a guard and leaves its doc claiming it.** DEMONSTRATED, sure.
- `a_box_is_left_open_where_a_member_rests_on_a_reading_of_the_cull` says it was found red under "`Apart` said once with a rung left open". With the empty-escalations check removed, it is red on the base and green on the head.
- That check in `clear_first` now has no red row: 596 `curve_face` tests and the written draws all pass without it. Only the seeded departures row caught it, on 2 of 150 seeds.

**m3. "`f64` answers changed: 0" does not hold generally.** DEMONSTRATED, sure.
- Over 60,000 poses of mine beside the wall, 202 go from refused to `Apart` (170 pose refusals, 32 tangency windows). I saw none go the other way, and each is an improvement. The body should say so.
- Also, 12,280 go from `Isolated` with no meeting to `Apart`.

**m4. The new fuzz row cannot see m1.** BY-INSPECTION, sure. `a_box_and_its_members_say_alike_of_a_run_beside_a_face` skips every box that refused, including one that refused with nothing open. Its poses also hold no tangent line.

## NOTE

- **n1. The spiric's convention gate has no row.** DEMONSTRATED, sure. With the `TwoOvals` check in `off_the_plane` removed, all `curve_face` tests pass.
- **n2. Ray lane (claim 7): the member whose drift is decided does not leave the same.** DEMONSTRATED at the reader, sure. For lean ±1e-5, half a metre off a unit wall: the box answers `Miss` with nothing recorded, the nominal member `AxisParallel` (Zero), and the end members `Two` with `AxisParallel +, Disc +`. By reading, this is harmless today: both callers sit under `ray_walk::walk`, whose reader door keeps only the side.
- **n3. Already on main:** a line's box can refuse on `Kappa` with nothing open where a member is `Tangent` with one meeting, or is itself open. The base shows it at a similar rate (336 mismatched members of the first kind in 548k boxes; head 276 in 771k). I found no open row for it but did not search `work/` thoroughly.
- **n4. `a_closed_boxs_departure_is_its_members`** can also go red on main (`CAD_FUZZ_SEED=0x53a620d8c0f34841`, both trees).

## The claims

1. **Bounds: held.** Lines: about 2.2M boxes, up to 100 m long, turned frames, radii 0.01 to 30. Spirics: about 89,000 boxes. ε 1e-9 and 1e-6, widths to 1e-1. No clear reading had its run within 0.99 `Kε` of the surface.
2. **False:** m1.
3. **The answer held** in every line and spiric draw: nothing said clear met the surface. Record equality fails for conics (M1). By reading, no topo reader of `Pose::Apart` or of an empty `Crossings` takes it for a standoff (`face_crossings`, `covered_posture`, `factored_crossing`, the planar lane, `ring_path`, `census/point`, `offset_derive`, `slit`).
4. **Dropped verdicts:** I found no consumer, by reading and a grep of the predicate names. Likely, not exhaustive.
5. **`Miss` for `NoInterior`: the author's argument holds**, by reading, likely. The arms that part them need an end in the band's zero, and a clear run's bound is at most that end's distance. A windowed `Miss` is mapped back, and the straddle arm fails loud on both. The `f64` half is m3.
6. **Lines fail by m1, conics by M1.** Spirics had no mismatch.
7. n2.
8. **Mutants, over `curve_face`:**

| mutant | red |
|---|---|
| "said once" despite an open rung | 0 (m2) |
| undecided clearance kept beside a meeting | 1 |
| wall bound without `abs` | 3 |
| a quarter of the drift instead of half | 3 |
| wall bound asked past `Kε`, as the conics' is | 1 |
| spiric tilt halved | 8 |
| spiric convention gate dropped | 0 (n1) |
| ray lane answers `Miss` whenever clear | 1 |

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 and Q8 only in passing. The first two matter most.

- **Q1, sure.** `Clearance` is one name for two questions. `culled` takes a further `Kε` off its bound, and its doc argues at length why asking past zero is wrong for `Apart`. `off_the_wall` and `off_the_plane` ask past zero. `stands_off`'s doc ("by at least `by`") fits only the latter two.
- **Q7, likely.** `clear_first` takes three closures, and `cross` passes `touched` to the third through a `Cell`, because the answer does not carry it. `Answers` mixes facts about the run (`Nowhere`) with facts about the carrier (`Meets`); M1 and m1 both sit on that seam.
- **Q1, likely.** `line_wall_roots` is a second place that asks whether a run stands clear, in the other order: drift first, clearance only if the drift is open. So a clear ray with a decided lean answers `Two`.
- **Q1, sure.** The spiric arm reads its convention, cover ball and tilt twice where it is not shown clear (`off_the_plane`, then `spiric_plane`), and a line's `WallOffset` is built twice.
- **Q4, sure.** Text that still speaks of a conic-only cull: the "the cull" section header and `culled`'s first line in `pose.rs`, the `Clearance` variant's doc, and `CoveredPosture`'s doc in topo's `reduce.rs`.
- **Q2, likely.** `clear_first`'s doc says "no member of the box can have been shown clear" as a fact. Nothing enforces it, and m1 breaks it.
- **Q7, unsure.** `Answers` beside the workspace's many `Rung::Answers` reads badly in a grep.
- **Q6.** The leaning-wall deviation is filed as a row. Fine.

## Ran and only read

- **Ran:** geom-brep only. The probes at 1e-9 and 1e-6, head against base; the `curve_face` tests as a control (596 passed) and under eight mutants; the closed-box file over 400 seeds on both trees.
- **Only read:** topo, the docs and the tracker rows. I ran no topo, editor-core or sweep test and no clippy.
