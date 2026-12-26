---
id: a-carried-cylinder-pair-marches-for-minutes-before-the-volume-lane-refuses
kind: issue
title: A skew or unequal-radius cylinder boolean took 2.0 to 2.8 s per operation in release when last measured; say whether that closes it
status: open
opened: 2026-11-02
priority: P2
cost: E
refs: [a-projected-boundary-on-an-analytic-chart-has-no-volume-lane, the-chord-joins-island-winding-crosses-every-span-of-a-chord, check-4s-projected-door-reads-every-span-of-a-chord-in-eight-parts]
---


Filed by the cylinder × cylinder stage 3 lane (branch
`sectarms/cylinder-join-reads-value`, 2026-11-02).

## What

A skew or unequal-radius cylinder pose no longer refuses
`GermFrameUnsupported` at the frame: the join reads the pair on the
section value, carries its marched components and cuts its chords, and
since SPIRICARM's rotational lane (stage 1, branch
`spiricarm/rotational-lane-cylinder`) the result gate measures the
chorded walls, so the operations build. The rows that pinned the
refusal are held SOUND against a sliced oracle now
(`sweep/tests/common/crossed_cylinders.rs`). What is left is the cost:
the march and the carry, which the join pays before it builds, plus the
lane's own reading of the chords.

Measured locally in the debug profile, before the lane, when each run
refused at the volume lane:

| row | time | before |
|---|---|---|
| `sweep::verbs_germarms2::a_rod_through_a_drum_wall_builds_at_its_sliced_volume` (four ops) | 187 s | under a second |
| `verbs_germarms2::the_fenced_poses_keep_their_own_outcomes` | 264 s | |
| `tang_circle_cylinder::a_tilted_rod_through_a_rim_builds_at_its_sliced_volume` | 35 s | |
| `verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_refuses_typed_or_answers_correctly` | 216 s | |

The rows are in the slow set. With the lane, the tilted rod's ∪ alone
took 17 s in debug, of which the measurement is 3.6 s (its chords hold
39–213 Bézier spans each). PR 6478's reviewers measured the drum and
fenced rows at 426 s and 619 s in debug with the lane landed.

Measured in release with the lane landed (PR 6478's fix pass,
2026-11-04, a timing probe beside
`verbs_germarms2::the_fenced_poses_keep_their_own_outcomes`, reverted:
one `topo::union`/`intersect`/`subtract` call each, the unit cylinder
`z ∈ [−2, 2]` against the fenced row's partner, each building):

| pose | ∪ | ∩ | ∖ |
|---|---|---|---|
| unequal radii (`r = 0.6` across, axes meeting) | 11.9 s | 7.6 s | 5.5 s |
| skew axes (`r = 1` across, `0.35` apart) | 11.7 s | 8.4 s | 7.4 s |

## Why it matters

Both reviewers of PR 6373 measured about 6–7 s per operation in release
for every skew or unequal-radius cylinder boolean, a pose that used to
refuse instantly, and with the lane landed an operation takes 5–12 s in
release (above): a user-visible cost on ordinary geometry, so P1. The
work now buys a body, so the cost is no longer thrown away, but it is the
same march and carry cost the cylinder × sphere row measured
(`work/sectrung/a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build.md`).

## What a fix could be

Measure the split between march, carry, chord and measurement, in
release, and cheapen the dominant step. The earlier fix, deciding before
marching that no volume lane can take the result, retires: the lane
takes it.

## Dispatched (2026-11-10)

Branch `spiricarm/cylinder-pair-cost`.

**Phase 0 measures** the release split for one skew and one unequal-radius op: march, carry, chord, result gate (tier 3′), volume lane. Use a profiler (`perf`, or `cargo flamegraph` if installed) or timing spans, not guesses.

**Then cheapen the dominant step**, if it is on SPIRICARM's ground (the volume lane, `quad/rotational.rs`, `quad_lane.rs`). If it is on another program's ground (SECT's march, SPLICE's carry), file a row on that slate with the measured split, and fix what is ours.

**Review tier:** single FULL review. A speed change to certification code can certify less soundly while reading as faster. Containment rows must stay green, and any changed bound needs a mutant row.

## Partly done (2026-11-11)

PR 6805. SPIRICARM's own share of the cost is gone. The volume lane now gives each span the fewest pieces on which the azimuth turns through at most τ/16 (`span_schedule`), so a 625-span chord reads one piece a span. A span's count depends on that span alone, however the boundary is cut into edges. The release volume read fell from 1.6–3.4 s to 0.4–0.8 s per op, and no fixture refuses where main measured. The ops still take 11.5–13.5 s, on other programs' ground. The edge certification (5–6 s, PCERT, P1) dominates, and this row is parked on it. The island winding (up to 2.8 s, ONEHOME) is tracked at P2 by `the-chord-joins-island-winding-crosses-every-span-of-a-chord`; reopen this row when PCERT's lands and re-measure.

## Re-measured (2026-11-11)

PCERT's `a-chorded-edges-certification-hulls-every-span-of-a-625-span-chord`
closed (branch `pcert/chord-hulls-by-span-geometry`). Release, one op a
process, `cylinder_pair_cost_probe`: the four ops take 9.9–11.5 s (from
11.4–14.3 s on the same box), with `certify_edge_spec` 2.2–3.2 s (from
5.4–6.3 s). Of what is left there, check 4's projected door is the larger
part: `check-4s-projected-door-reads-every-span-of-a-chord-in-eight-parts`
(PCERT, P2), beside ONEHOME's island winding
(`the-chord-joins-island-winding-crosses-every-span-of-a-chord`, P2).

## Parked (2026-11-11)
SPIRICARM's share is gone (PR 6805), and PCERT's chord hulls have landed. What remains of the 9.9–11.5 s is check 4's projected door (PCERT) and the island winding (ONEHOME), so the row is parked on both. Per the blocker rule (`work/README.md`, Priority), both are raised to P1, because fixing them as described is what unblocks this row. Reopen it and re-measure once both close.

## Re-measured (2026-11-12)
PCERT's `check-4s-projected-door-reads-every-span-of-a-chord-in-eight-parts`
closed (branch `pcert/check4-parts-by-turn`): check 4 reads a chord's
spans first in the parts their turn needs, and every chord of the pair
passes on that reading. Release, one op a process,
`cylinder_pair_cost_probe`, two runs each on the same box: the six ops
take 4.7–7.3 s, from 6.1–8.7 s on main (unequal 6.5–7.3 s, skew
4.7–5.4 s), and check 4's projected envelope 0.36–0.46 s per op, from
1.75–2.15 s (10,024–10,640 parts read, from 80,192–85,120). Volumes are
identical. The row stays parked on ONEHOME's island winding.

## Unparked (2026-11-21)

Its blocker (chord-join winding) closed by 7298: the operation is 2.0–2.8 s on main 6abbae4ae5; whether the minutes-long march remains is spiricarm's to re-measure.

(2026-12-24) Re-banded P1 to P2 and re-priced M to E: the minutes, and then
the 5 to 12 s, that this row was ranked for are gone, and what is left is
one re-measurement and a decision on whether 2 to 3 s is worth a unit.
