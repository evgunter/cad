---
id: a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build
kind: issue
title: A ball's boolean with a cylinder spends 3–9 s per operation at the default ε and 19–69 s at 1e-12 in an optimized build with debug assertions off, before it refuses at the volume gate
status: parked
opened: 2026-11-02
priority: P1
cost: H
refs: [each-hole-of-a-curved-wall-is-placed-by-crossing-every-other-hole, a-loops-turn-is-read-off-an-area-taken-twice-at-sixteen-pieces-a-span, a-fitted-section-holds-a-span-for-every-step-of-its-march, tier3-lane-side-reading-costs-a-second-per-transversal-body, the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did, a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube]
blocked_on: [one-kind-for-the-square-root-curves-is-timed-beside-the-fit]
---


Filed by GREEN's slow-test census (2026-11-02), answering Ev's question
in chat whether the nightly's slow rows are the kernel being slow or a
pile of `debug_assert`s.

## Measured

It is the kernel. A unit ball (`sweep::test_support::ball_poled(1.0,
origin, +z)`) against an upright cylinder, each operation timed alone
by a throwaway example (not committed) on a 4-core dev box with nothing
else running, built at the nightly's opt-level 2 with **debug
assertions and overflow checks off**:

| operation | default ε | ε 1e-12 | stops at |
|---|---|---|---|
| ball ∪ tall bar (a brick, control) | 0.03 s | 0.02 s | a body |
| ball ∖ tall bar (control) | 0.02 s | 0.01 s | a body |
| ball ∪ rod (`cyl(0.1, 0, r 0.3, z −2..2)`) | 9.29 s | 69.06 s | refusal |
| ball ∖ rod | 5.08 s | 31.98 s | refusal |
| ball ∪ stub (`cyl(0.5, 0.2, r 0.4, z 0.3..2)`) | 5.99 s | 38.11 s | refusal |
| ball ∖ stub | 2.78 s | 18.56 s | refusal |

The shapes are `the_door_reads_seam_regions_as_tier_3_does.rs`'s `unit`,
`rod` and `stub`. Every curved operation refuses at the end, at the
result's volume (`VolumeUncomputable: QuadratureUnsupported`, a
projected image on an analytic chart, which that file pins and
`work/spiricarm/a-projected-boundary-on-an-analytic-chart-has-no-volume-lane.md`
owns). So today a user pays 3–9 s per click at the default ε for a
refusal, and once that volume lane lands the same seconds buy a body.
Against a brick the same ball costs 20–30 ms, so this is the curved
pair's pipeline, 100–300× the planar one, and it grows about 7× from the
default ε to 1e-12.

**Debug assertions are not the cost.** The same tests at the same
opt level with assertions on and off (`CARGO_PROFILE_{DEV,TEST}_DEBUG_ASSERTIONS`
and `_OVERFLOW_CHECKS` = false, the binary checked to lack a
`debug_assert!` message and the overflow panic string), each pair run
side by side on the idle box:

| test | ε | asserts on | asserts off |
|---|---|---|---|
| `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_in_two_loops` | 1e-12 | 291 s | 296 s |
| `the_door_reads_seam_regions_as_tier_3_does::…_against_the_stub` | 1e-12 | 202 s | 206 s |
| `germ_sphere_torus_placements::a_ball_against_a_donut_carries_onto_the_torus_and_stops_at_the_volume` | 1e-12 | 285 s | 285 s |
| `a_ringed_wall_divided_by_a_carried_chord::a_wall_holding_one_balls_ring_is_divided_by_the_others_chord` | 1e-12 | 198 s | 198 s |
| `germ_torus_components::two_donuts_in_general_pose_pass_the_germ_mint` | default | 121 s | 118 s |
| `germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs` | default | 217 s | 211 s |
| `germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs` | 1e-12 | 1 386 s | 1 388 s |

## Where the time goes (from SECT's profiles, not re-taken here)

SECT sampled the seam-region ∪ and the torus rows' ops with gdb
(`work/secttorus/torus-germ-rows-march-for-an-hour-at-a-fine-band.md`,
"Where the time goes"; `work/sect/an-operation-retakes-each-carried-chords-rung-3-certificate-five-times.md`):
the cost is not the march (3–16 %) but the certificates of the fitted
chord edges, read at the join's edge door (`euler::certify_edge_spec` →
`geom_brep::analytic_rung3`, whose limb 2 composes the chord's whole
net in `pcurve_cache::limb2_offset_sup`), at the pcurve mint
(`pcurves::mint_pcurves` → `pcurve_cache::certify_projected`), and at
the result gate (`validate::validate_geometric_certificate`);
inclusive, `pcurve_cache::twin_span_hulls` and
`ssi::certify::certify_branch` (limb 3's tube). Each arc is certified
five times per operation on bit-identical input; the repeats are about
a fifth of the operation (that row's own fix). The first certificate of
an arc is 0.37 s at the default ε and 1.9 s at 1e-12, and a ball ×
cylinder union cuts about eight arcs.

## Why P1

A ball against a cylinder is everyday geometry, and a multi-second
boolean on it is a verb a user cannot work with interactively — Ev's
word for it was "unusable". The existing rows on this cost are framed
as the nightly's budget (`torus-germ-rows-march-for-an-hour-at-a-fine-band`,
P2, whose fix allows "rows sized for the nightly's budget") or as one
fifth of it (`an-operation-retakes-…-five-times`, P3); neither is the
per-operation latency, and shrinking the test rows does not fix it.
Not P0: the answers are right, and the refusal at the end is another
row's.

## What closing it takes

A per-operation budget the curved pair's pipeline meets, stated and
measured: e.g. a ball × cylinder boolean under ~0.5 s at the default ε
in an optimized build. The likely levers, largest first by SECT's
samples: certify each chord once per operation and carry the verdict
(the five-times row); make a chord's first rung-3 certificate cost
less than composing its whole net (limb 2's offset sup over a 265-point
fitted arc); and stop re-certifying at the result gate what the edge
door already certified. Measure first: one gdb- or perf-sampled ∪ at
the default ε in this build, split by those three stages.

## Reproduce

Build any sweep test or example at
`CARGO_PROFILE_DEV_OPT_LEVEL=2 CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false`
and time `topo::boolean::union(&unit, &rod, Tol::witness())` with the
shapes above; or run
`cargo nextest run -p sweep --test all -E 'test(=the_door_reads_seam_regions_as_tier_3_does::the_door_names_the_flipped_face_tier_3_names_against_the_rod)'`
(8 booleans; 157 s at 1e-12 on the nightly's runner on 2026-11-01).

Moved from SECTRUNG to SECT on 2026-11-02, by `git mv`, when SECTRUNG merged back into SECT: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so SECT and the three tracks cut from it (SECTTAIL, SECTRUNG, SECTSITE) came in under one budget.

## 2026-11-04: the march's 3-D sweeps retiring does not move it

The SECTARMS cylinder × sphere lane (branch
`sectarms/cylinder-sphere-ruling-sweep`) retired this pair's
`seed_r3`/`account_r3` from the section value's march. The pair now
marches from the ruling sweep's witnesses. The table's four operations
were timed on the branch and on its merge base (`aef1e58929`) one after
the other on the same 4-core box. Each was built at opt-level 2 with
debug assertions and overflow checks off and timed alone by a
throwaway example, not committed:

| operation | default ε, base → branch | ε 1e-12, base → branch |
|---|---|---|
| ball ∪ rod | 8.97 → 8.41 s | 60.23 → 59.52 s |
| ball ∖ rod | 3.54 → 3.72 s | 29.66 → 30.11 s |
| ball ∪ stub | 4.84 → 5.13 s | 35.28 → 33.66 s |
| ball ∖ stub | 2.10 → 2.09 s | 16.17 → 16.86 s |

Every one still stops at the same `VolumeUncomputable` on both. The
differences are within the box's noise. That fits the profile above:
the march is a small share of the time, and the certificates are the
cost.

## 2026-11-20: re-measured, and the tube lever (`sect/ball-cylinder-cost`)

Every operation now ends in a body (the volume lane has landed). On main
`d44f46d3`, 4 idle cores, opt-level 2, debug assertions and overflow
checks off, each op timed alone by a throwaway example:

| operation | default ε, main → branch | ε 1e-12, main → branch |
|---|---|---|
| ball ∪ rod | 4.34 → 2.43 s | 25.49 → 15.40 s |
| ball ∖ rod | 3.62 → 1.80 s | 21.00 → 11.12 s |
| ball ∪ stub | 2.47 → 1.70 s | 14.81 → 8.79 s |
| ball ∖ stub | 2.12 → 1.22 s | 12.98 → 6.64 s |

**Where the time went on main** (ball ∪ rod, 150 gdb samples of the
main thread): the chords' rung-3 certificate 53 %, and in it limb 2
(`limb2_offset_sup`) under 1 % (its memo serves it) while limb 3 was
all of it: `intersect::tube_bounds` 28 %, which composed the carrier's
control hulls and then refused the pair (`Unstated::Pair`: sphere ×
cylinder had no closed form), and the tube it left owed,
`ssi::certify::certify_branch`, 27 %. Counted: 40 rung-3 calls on 16
distinct inputs (8 arcs × 4 repeats + 8 once); the repeats were half of
the rung-3 time, 1.39 of 2.81 s. The rest: the result gate's volume
14 %, the pcurve mint 7 %, the site mint's pcurve rows 7 %.

**The lever** (`geom_brep::intersect::section_bounds`): sphere ×
cylinder states its crossing-angle floor in closed form, so the tube is
retired on every one of those calls; an unclassified pair is refused
before its hulls are composed; and each span is read whole first and
cut into its `PIECES` pieces (by de Casteljau, from one Bernstein row)
only where its whole box could lower the floors, so the floors are those
every span cut gives. `tube_bounds` in ball ∪ rod: 1.27 s of refusals →
0.15 s of certificates, and `certify_branch` no longer runs.

**Where the time goes now** (ball ∪ rod, 2.43 s, 150 samples): the
volume 22 % (`work/quad/a-ball-and-cylinder-results-volume-is-a-fifth-of-the-boolean.md`),
the projected pcurve certificates at three doors about 40 %
(`a-fitted-chords-projected-pcurve-certificate-is-taken-at-three-doors-per-operation.md`),
the rung-3 certificate 15 % (still 40 calls on 16 inputs: the
five-times row), the edge spec's speed meters 13 % (partly
`work/nurbs/a-curve-cloned-before-its-speed-meters-first-read-computes-them-again.md`),
the march 8 %. The target (under about 0.5 s) is not reached; the
largest remaining levers are certificates taken more than once, whose
sharing is the design question the five-times row names.

## 2026-11-21: re-measured after PRs 7173 and 7193

On main `afa8184d`, 4 cores with nothing else running (`top` 90 % idle
between rounds; the load average of 1.6–3.3 was these runs' own volume
workers and builds that had finished before timing began). Each op was
timed alone by a throwaway timer (not committed), each run in a fresh
process, because a second op in one process reads the first one's
session memos and comes in 20–30 % faster. Every op ends in a body.

**Build the timer outside the dev-dependencies.** An example under
`crates/sweep/examples/` links sweep's dev-dependency
`geom-brep/read-pins-testing`, whose pin derives every certificate read
by its support again to compare it (`locus_certificate::read_or_derive`).
That took 14 % of ball ∪ rod's samples (21 of 150) and 0.2–0.5 s per op. The
tables below come from a throwaway `src/bin/` target built with
`--features test-support` only, checked to lack the pin's panic string.
The viewer's own build doesn't link the pin either: viewer names it under
`[dev-dependencies]` only.

Median of three runs each, in seconds:

| operation | `--release` (opt 3, debug assertions on, as the viewer builds), default ε | same, ε 1e-12 | opt 2, assertions and overflow checks off, default ε | same, ε 1e-12 | 11-20 branch, opt 2, default → 1e-12 |
|---|---|---|---|---|---|
| ball ∪ rod | 2.05 (1.91–2.07) | 10.72 (10.68–11.03) | 2.35 (2.23–2.45) | 13.09 (12.68–13.81) | 2.43 → 15.40 |
| ball ∖ rod | 1.79 (1.67–1.99) | 10.22 (9.92–10.56) | 2.19 (2.16–2.58) | 12.41 (12.14–12.79) | 1.80 → 11.12 |
| ball ∪ stub | 1.12 (1.06–1.13) | 6.27 (6.11–6.31) | 1.49 (1.32–1.53) | 7.68 (7.39–7.82) | 1.70 → 8.79 |
| ball ∖ stub | 1.04 (1.03–1.11) | 6.34 (6.31–6.50) | 1.56 (1.53–1.69) | 7.79 (7.49–8.34) | 1.22 → 6.64 |

The unions moved a little (3–15 %). The two differences came back 20–30 %
slower than the 11-20 branch, which was not traced. The viewer's
build is about 0.85× the opt-2 one.

**Where the time goes** (ball ∪ rod, default ε, the opt-2 build with
line tables). There are 150 gdb samples, one per fresh process, each at a uniform
offset into the op. Each sample covers the main thread and the four
rayon workers. The workers run only in the volume, so the volume's main-thread
share below is its wall time. "Inclusive" is the main thread's share; seconds
are that share of 2.35 s. Timers and counts come from throwaway
`eprintln!` counters on the same build, two runs, since reverted.

| stage (main thread, exclusive) | inclusive | ≈ s | what is under it |
|---|---|---|---|
| the join's edge door (`chord_join::join` → `euler::mef` → `certify_edge_spec` → `run_checks`) | 45 % | 1.07 | below |
| · rung 3 (`edge_nurbs::analytic_rung3`) | 29 % | 0.58–0.68 timed | **12 calls**. Limb 2 (`limb2_offset_sup` → `twin_span_hulls` → `spans_of` → `piece_controls` → blossom `restrict`) is 26 %; the tube (`tube_bounds`, 12 calls, 0.06 s) is 3 % |
| · check 2's turn (`decide_turn` → the speed meters) | 13 % | 0.25 timed | 142 calls; `speed_pieces` is 11 % of it |
| · the rest of the door | 3 % | | |
| the pcurve mint (`mint_pcurves` → `certify_stated_image` → `certify_projected` → `run_projected_checks`) | 23 % | 0.48–0.53 timed | **8 calls**, one per kept row; check 4's terms 15 %, `projected_hull` 11 %, `frame_box_on` 9 % |
| the result gate's volume (`plus_v_by_sign` → `at_round_zero` → `decide_faces`, main waiting on rayon) | 22 % | 0.56 timed | about 3 of 4 workers busy. Of the workers' samples, `rotational_cut_face_rounds` is 83 %, `length_bound` 13 %, `projected_edge::of_image` 4 % |
| the section table's march (`germ_branch` → `SectionTable::carried` → `march_over_the_ball`) | 9 % | 0.22 timed | **1 march** |
| the rest of the result gate | < 1 % | | |

Cross-cutting, inclusive: `twin_span_hulls` 36 % (56 calls; under limb 2
and under the mint's check 4), the speed meters' `speed_pieces` 15 % (28
computes, 0.46 s timed, in the turn and the mint), `session_memo` 17 %.
Self (leaf) time is spread out. Main-thread futex wait is 22 %, the volume's
wait. The interval rounding kernels (`two_sum_err`, `upper_of`, `make`,
`from_bounds`, `add_lo`, `two_prod_witness`, `signed_corners`) are about
25 %, malloc/free about 11 %, the knot locate in `spline::locate` 5 %, and no
other leaf is over 3 %.

Counted: limb 2 is 40 calls, with 24 memo reads and 16 misses. Locus
certificates are 20 derived and 56 read by support. Row certificates are 56
derived and 8 read. Rung 3 is down from 40 calls on 16 inputs (11-20) to 12
(PR 7193), so what remains of it is first derivations, and limb 2's rounds are
now most of that cost. Its memo no longer serves repeats because none are left.

**Lever → row, and the saving if it landed** (ball ∪ rod, opt 2, 2.35 s):

| stage | share | owning row | estimated saving |
|---|---|---|---|
| rung 3's 12 derivations | 29 % | `work/sect/a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span.md` (P2, design): read the component's certificate instead of deriving again | ≈ 0.55–0.6 s, less option 1's cut charge (small). It removes the 12 rung-3 calls; it does not remove the 16 limb-2 calls outside rung 3 |
| the volume | 22 % | `work/quad/a-ball-and-cylinder-results-volume-is-a-fifth-of-the-boolean.md` (P2) | ≈ 0.25 s for half the rounds; at most ≈ 0.5 s |
| the speed meters | 11–15 % | `work/nurbs/a-curve-cloned-before-its-speed-meters-first-read-computes-them-again.md` (P3): the clones' recomputes only | ≈ 0.13 s (that row's 8 of 18 recomputes); the first computes stay |
| the march | 9 % | `work/sect/a-surface-pairs-section-is-carried-in-operand-order.md` | 0 within one op (already 1 march); ≈ 0.22 s on a later op on the same pair, only with a cross-operation cache |
| (no stage) | — | `work/sect/a-same-kind-pairs-canonical-order-reads-arena-keys.md` (P3) | ≈ 0: ball ∪ rod has no same-kind pair (sphere × cylinder, plane × cylinder) |
| the pcurve mint's 8 projected certificates | 23 % | **unowned**: three doors became one in `a-fitted-chords-projected-pcurve-certificate-is-taken-at-three-doors-per-operation` (closed), but no row owns the first certificate's cost | — |
| check 2's turn, apart from the clone recomputes | ≈ 8–10 % | **unowned** | — |
| the march itself, within one op | 9 % | **unowned** (its row shares marches; it does not make one cheaper) | — |

**Is the ~0.5 s target reachable through these rows? No.** Suppose all five
land at their best: −0.6 (locus), −0.5 (volume), −0.13 (meters),
0 (march), 0 (order). That leaves ball ∪ rod at about 1.1 s at opt 2, or about
0.95 s in the viewer's build. What would remain is mostly unowned: the mint's
projected certificates (0.5 s), the turn's first speed-meter computes
(≈ 0.2 s) and the march (0.22 s). Getting under 0.5 s also needs one
of those three made cheaper, and the largest is check 4 on a fitted
carrier's row. At 1e-12 the ops are 4.5–5.5× the default ε and the
target is out of sight on any of these levers.

## 2026-11-29: now dominated by the PR 7801 regression (by QUAD)

On main `20dc54cd`, ball ∪ rod costs 19.8–22.3 s (opt 2, `CARGO_INCREMENTAL=0`). About 18 s is check 7's side reader and the structural pass's ray walks, evidence on INSIDE's P0 `main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours`; the volume is 0.61–0.69 s. (QUAD ball-cylinder lane)

## 2026-12-23: re-measured (`sect/ball-cylinder-reprofile`)

Measured on main `e2082bc52`, which holds PR 9203 and PR 9514 and neither
one's fix. The **fixed build** below is that main with PR 9957 (SCALAR's
fix, at `c7e039144`; it has since merged) and PR 9707 (EMBEDSMOOTH's, an
open draft, at `b31f624df`) merged in locally. The shapes and builds are
the 11-21 section's: a throwaway `src/bin` timer, one fresh process an
op, no read pins in the binary or in `cargo tree -e no-dev`.

**The box** is a shared 4-vCPU cloud machine, and its speed wanders: a
fixed Python loop took 0.71 to 1.68 s with nothing of this lane's
running beside it. So the stages are compared by **instructions**
(callgrind, main thread and workers apart), and the seconds are given
with their spread. It is also not the 11-21 section's box, so the two
sections' seconds are not compared; `afa8184d` was built again here.

### The four operations on main, default ε

Median of three fresh processes (range), in seconds. Every op ends in a
body.

| operation | `--release` (opt 3) | opt 2, assertions and overflow checks off |
|---|---|---|
| ball ∪ rod | 28.8 (22.4–30.5) | 26.8 (21.9–31.8) |
| ball ∖ rod | 27.6 (23.7–29.7) | 27.4 (25.7–30.6) |
| ball ∪ stub | 21.8 (19.0–25.5) | 19.4 (15.9–20.9) |
| ball ∖ stub | 17.9 (17.7–20.2) | 19.2 (13.5–23.8) |

The two builds do not separate in this noise. **ε 1e-12 was not
measured**: one ball ∪ rod at opt 3 had not finished after five minutes.

### ball ∪ rod against 11-21, on one box

Default ε, `--release` for every tree, three rounds of fresh processes
taken in alternation with nothing else of this lane's running:

| tree | seconds, median (range) | main-thread instructions |
|---|---|---|
| `afa8184d` (11-21) | 2.99 (2.76–3.38) | 13.5 × 10⁹ |
| `78165e506` (12-14, before PR 9203) | 6.65 (4.83–7.31) | 29.5 × 10⁹ |
| main `e2082bc52` | 24.9 (22.6–29.2) | 147.7 × 10⁹ |
| the fixed build (with the stage timers in) | 8.31 (8.18–9.11) | 36.6 × 10⁹ |

The operation is **about eight times slower than on 11-21** on one box,
and the fixed build still about 2.8 times. (Main's seconds here over the
11-21 section's, from another box, would read eleven to fourteen. An
earlier figure of about six from this lane set main at opt 2 against
`afa8184d` at opt 3 in runs that were not alternated.) The two fixes take
out 111 of the 134 × 10⁹ main-thread instructions added since.

### By stage, all at opt 3

ball ∪ rod, default ε. Main-thread instructions in 10⁹, inclusive, with
calls where they moved. "8921" is that PR's merge `efcb52e29a`, "12-14"
is `78165e506`. Rows nest or overlap where the text says so, so they do
not add up.

| stage | 11-21 | 8921 | 12-14 | main | fixed build | share of fixed |
|---|---|---|---|---|---|---|
| whole process, main thread | 13.54 | 25.30 | 29.46 | 147.65 | 36.63 | |
| the four volume workers, summed | 11.51 | 5.95 | 5.96 | 5.92 | 5.91 | |
| the section's march (1 call) | 1.64 | 2.91 | 6.11 | 9.98 | 9.97 | 27 % |
| · the one-arc walk (`one_arc_r3`) | 0.47 (2) | 0.47 (2) | 2.23 (4) | 6.16 (4) | 6.16 (4) | 17 % |
| · the narrow rung (`narrow_rung`, 2 of those 4 walks) | absent | absent | 1.74 | 3.96 | 3.96 | 11 % |
| · limb 2 of its two branches | 0.67 | 1.89 | 1.89 | 1.81 | 1.81 | 5 % |
| locus certificates (`analytic_edge_limbs`, 16 calls, 12 of them rung 3 at the join) | 4.31 | 6.63 | 6.66 | 6.41 | 6.41 | 17 % |
| check 6's side reading (`quad_lane::material_sign`, 5 calls) | absent | 5.92 | 5.92 | 5.89 | 5.88 | 16 % |
| the mint's projected certificates (8 calls) | 3.87 | 4.08 | 4.08 | 3.70 | 4.07 | 11 % |
| the edge contact reader (`edge_contact`) | absent | absent | absent | 41.60 | 2.41 | 7 % |
| the foot search (`settle_foot`, 4,784 calls) | < 0.1 | < 0.1 | < 0.2 | 71.26 | 1.58 | 4 % |
| check 2's turn (`decide_turn`) | 2.21 | ~0 | ~0 | ~0 | ~0 | |

"Absent" is a function not in that build's symbols. Feet on the older trees
are `foot_held`'s. The level matters little to
these counts: the same two builds at opt 2 read 141.3 and 35.3.

Limb 2 over the whole op is 3.84 → 5.46 (32 → 46 calls), and the span
hulls under it and under check 4 (`spans_of`) are 5.16 → 7.04 (40 → 34
calls). The speed and acceleration meters' first computes are 7.2 of the
fixed build: 2.05 the lower bounds, 2.11 the upper, 2.01 the `Interval`
upper bounds, every one of those in check 6's side reading, and 1.06 the
acceleration. They sit inside the stages above, wherever a carrier's
meter is first asked.

### In seconds

Timers and counters on the opt-2 instrumented builds, since thrown away.
Three fresh runs of each, alternated, idle box.

| stage | main (21 s) | fixed build (6 s) |
|---|---|---|
| foot search | 36–43 % (4,784 feet, 860 distinct, 7 carriers) | 0.24 s |
| edge contact and its wedge walks | 31–38 % (52 calls, 16 distinct inputs) | 0.27 s |
| march | 5.5–7.6 % | 1.37 s, 23 % |
| rung 3 at the join, **12 calls on 8 distinct inputs** | ~0.86 s, 4 % | 0.86 s, 14 % (limb 2 0.48, speed meters 0.16, tube 0.06) |
| check 6's side reading, the rotational lane's half alone | not timed | 0.53 s, 9 % |
| the result gate's volume (main waiting on its workers) | 0.71–0.85 s, 4 % | 0.65 s, 12 % |
| the mint's projected certificates, **8 calls, 8 distinct** | 0.47–0.83 s, 2–4 % | 0.55 s, 9 % |
| check 2's turn, 79 calls, 26 distinct | < 1 ms | < 1 ms |

(The counts here are inside the operation. Callgrind's above are the
whole process's: `edge_contact` is 64 there, the operands' finish
included.)

**The projected certificate, split** (fixed build, 0.55 s): check 4 is
0.33 s, nearly all of it `projected_hull`, and 0.21 s of that is
`twin_span_hulls`. The fitted lane's by-turn reading (0.06 s) passes on
all eight, so the eight-part reading never runs. Outside check 4, the
swept box is 0.11–0.15 s and the parameter rate 0.05 s. The schedule, the
fidelity, the net's incidence and the apex cuts are each under 1 ms.

### What grew, and whose it is

- **The foot search**: SCALAR's
  `every-foot-read-rebuilds-its-carriers-whole-cover-so-spline-sections-cost-doubled`
  (PR 9203), fixed by PR 9957.
- **The edge contact reader**: EMBEDSMOOTH's
  `the-whole-edge-contact-readers-turn-bound-runs-curved-cuts-three-times-slower`
  (PR 9514). Its fix PR 9707 is open. That these two merges are the
  causes is those rows' measurement; what is read here is that the two
  fixes take the two stages out.
- **Check 6's side reading**: LATHE's
  `tier3-lane-side-reading-costs-a-second-per-transversal-body`. It came
  with PR 7736 by history (commit `c0dac4ada2`); neither side of that
  merge was built.
- **The one-arc walk**: SSIARITH's
  `the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did`, with
  this pair's counts added there. Three steps, each side built:
  0.47 → 2.23 at PR 7776, 2.23 → 4.51 at PR 9325, and 4.52 → 6.16 at PR 9541.
- **The narrow rung**, the larger half of that walk, had no row. Filed:
  `work/ssi/a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube.md`.
- **The volume** fell by half on its workers between 11-21 and PR 8921's
  merge. PR 7873 lies in that interval and was not built apart. What is
  left on the critical path is QUAD's
  `a-rotational-faces-projected-edges-are-entered-one-after-another`.

No other stage over a tenth of the fixed build is without a row.

### The three rows this one waits on

- `a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span`:
  **the premise holds.** 12 rung-3 derivations at the join, on 8 distinct
  inputs. 4 % of main, 14 % (0.86 s) of the fixed build; 29 % on 11-21.
- `a-fitted-rows-first-projected-certificate-costs-a-quarter-of-a-ball-cylinder-boolean`:
  **the count holds** (8, each once) and the cost is about what it was
  (3.87 → 4.07). The share does not: 2–4 % of main, 9 % of the fixed build.
- `check-twos-turn-reads-first-speed-meters-at-a-tenth-of-a-ball-cylinder-boolean`:
  **the premise no longer holds as written.** The turn takes under 1 ms,
  because its carriers' speed meters are already held when it asks. The
  first computes still happen, in the stages that now ask first.

## 2026-12-23: what it waits on now

The target is ~0.5 s and the fixed build takes 6 to 8 s, so no one stage
reaches it. The row waits on every stage over a tenth of that build that
has a row, and on PR 9707. Check 2's turn leaves the list (closed) and
the repeated meter computes take its place. After those land the
operation is measured again, and what is then left decides whether the
target needs a design and not another lever. (SECT orchestrator)

## 2026-12-24: check 7 no longer assembles what check 6 did

`tier3-lane-side-reading-costs-a-second-per-transversal-body` is closed: the
result gate's volume reads the faces that check 6 entered. In the whole
process (ball ∪ rod, default ε, `--release`, callgrind, the operation and
three validations of its result), the volume's workers fell from 25.8 to
0.04 × 10⁹ instructions, of 135.1 in all. Check 6's own reading costs what
it did, and is now the face's one assembly. (LATHE side-reading lane)

## 2026-12-24: re-measured with every SECT lever in

The tree is main `692f8136c6` with PR 10528 (`828f1204d3`) merged in, so it
holds PRs 9707, 9957, 10138, 10303, 10297 and LATHE's side-reading fix.
`--release`, default ε, a throwaway `src/bin` timer built with
`--features test-support` alone, one fresh process an operation, five
rounds, no other build running. It is another cloud box than 12-23's, so
the seconds are not compared with that section's; the instructions are.

| operation | seconds, median (range) |
|---|---|
| ball ∪ rod | 2.94 (2.79–3.06) |
| ball ∖ rod | 2.72 (2.33–3.58) |
| ball ∪ stub | 2.46 (1.76–2.78) |
| ball ∖ stub | 2.18 (1.87–3.25) |

Every operation ends in a body.

**Where ball ∪ rod's 27.1 × 10⁹ instructions go** (callgrind). All but
0.01 are on the main thread: the volume's workers have nothing left to do
since check 7 reads what check 6 entered. The first four rows are
exclusive and are 96 % of it; the others lie inside them, or across them.

| stage | 10⁹ | share |
|---|---|---|
| the reduction (`boolean_reduce_declared_strategy`), nearly all of it the carried section | 10.6 | 39 % |
| the result gate | 10.1 | 37 % |
| the join (`bool_connect`) | 4.6 | 17 % |
| zip, graft and finish | 1.7 | 6 % |
| · the march (`march_over_the_ball`), in the reduction | 8.9 | 33 % |
| · · the one-arc walk (`one_arc_r3`) | 6.2 | 23 % |
| · · · the narrow rung with its walk (`narrow_rung`) | 4.0 | 15 % |
| · check 6's side reading (`material_sign`, 5 calls), in the gate | 5.5 | 20 % |
| · an edge's contact (`contact_over`), across the join and the gate | 3.4 | 13 % |
| · the foot search (`settle_foot`), across stages | 2.7 | 10 % |
| · the projected certificates (`run_projected_checks`) | 1.5 | 6 % |

**The target is not reached by the rows that are left.** 0.5 s at this
box's rate is about 4.6 × 10⁹ on one thread. With the whole one-arc walk
gone, which is more than SSIARITH's two rows promise, 20.9 are left, or
about 2.3 s. No stage left is a repeat of another: what costs is the first
certificate of each thing. So the target needs a design and not another
lever, as the 12-23 section left open, and this row waits on nothing for
that. SSIARITH's two rows stay the largest single lever, and are in
`refs`. (SECT orchestrator)

**What the design has to settle:** which of these certificates a boolean
owes before it answers, at what precision each is owed, and which of
them can run at the same time, so that a ball × cylinder boolean answers
in about 0.5 s without a claim that it has not proved. Or what the target
should be instead, with the reason.

## The design is settled (2026-12-26, PR 10856)

No certificate is dropped or put off: what a boolean certifies is made
small. A fitted section keeps only the spans that its certificate needs
(PR 11224), its readers' two defects are repaired, and whether the class
of square-root sections is worth a kind is then timed. By C1
(`crates/geom-brep/README.md`) a curve has a kind where the kind is worth
its cost. This row closes on the figures of those two. (SECT orchestrator)

## 2026-12-26: the two one-arc rows, cured (`ssi/walk-cost`)

ball ∪ rod, callgrind, `--release`, one process, 10⁹ instructions of the
operation alone, on PR 11224's head (`0d616aa129`) and with `ssi/walk-cost`
on it. Since 2026-11-02 a run at 1e-12 is below the least ε admitted
(1.37e-12), so which ε the later "1e-12" figures above had is not known.

| ε | PR 11224 | with `ssi/walk-cost` | · the march | · · the narrow rung |
|---|---|---|---|---|
| 1e-6 | 3.68 | 2.01 | 0.96 | 0.41 |
| 1e-9 | 5.90 | 3.80 | 1.93 | 1.21 |
| 1.37e-12 | 12.61 | 9.92 | 3.49 | 1.40 |

On main of 2027-01-02 (`841e33cdc5`), the same operation is 4.68, 8.66 and
15.40, and with `ssi/walk-cost` merged 2.99, 6.42 and 12.66. So main gained
about a half again in a week, in the march and outside it, and why was not
looked for.

Of what this row named, `the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did`
is closed. `a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube`
stays open on one question, how long that rung's links should be, which is
worth at most 0.6 × 10⁹ here.

**What is left.** By the 12-24 section's rate, 0.5 s is about 4.6 × 10⁹ on
one thread, so ball ∪ rod at the default ε is still past this row's target
by instructions, by two fifths. At the merged head the march is 2.30 of its
6.42. It has not been timed on a quiet machine, and only this one of the
row's four operations was counted. (SSI walk-cost lane)
