---
id: how-few-pieces-a-turn-the-angular-cap-can-allow
kind: issue
title: How few pieces a turn the angular cap can allow: 8 has no derived reason, and the least N the structure tolerates is not measured
status: open
opened: 2026-12-07
priority: P2
cost: M
design: true
refs: [8683]
---


Ev, on PR 8683 (2026-12-07), having asked what the reason for 8 was: "merging now and then looking to decrease N sounds good!" This row is the second half.

## What is known

- **8 has no derived reason.** The step was "capped at π/4" in the mesh crate's first commit (`b525c4e8bbf`, 2026-07-20) with none given. The constant's doc (`f9b4b4efe5a`, 2026-08-20) gave two: unwrapping a periodic chart by continuity along the boundary walk, and a closed rim of at least 8 chords. The number itself was never put to Ev.
- **What rests on a piece's width, as far as read (not measured):** unwrapping needed a step under half a turn, and its walk is deleted by unit 6; `join`'s foot read needs a side under half a turn and tests for it; a vertex seen at both ends of a period needs lattice columns between its copies (`trimmed::repeat_columns`); a closed rim has to be a polygon. Each of those is met at 3 or 4 pieces a turn.
- **`[mesh.sizing]` asks for the coarsest mesh the promises allow.** N is how coarse a round thing gets when δ asks for nothing: at 8 a cylinder under a huge δ is an octagonal prism, at 4 a square one.
- After the angular cap's unit, N is one constant (`sizing::PIECES_PER_TURN`), and the cap follows from it as turn·(N + 1)/N².

## What is not known

The least N the certificates (`cert.rs`), the sphere's cell-shape argument and the fold reads tolerate, and what a coarse-δ mesh at a smaller N looks like in the tour and the viewer.

## First step

Measure, do not argue: the `mesh` and `sweep` meshing suites and the tour at N = 6, 4 and 3, listing every failure that is not a count moving (a refusal, a certificate failure, a fold, a mesh not closed or not within δ), with what it rests on. The cap unit's lane was asked for a first pass at N = 6 and 4 on `mesh`; its section goes here. Then the value is Ev's: an `[ev]` PR with the measured floor and frames at the candidates.

## What rests on N (the cap unit's first pass, 2026-12-07)

On `tesslane/angular-cap` at 4112c97e6a (the cap applied once in `sizing::turn_step`), `PIECES_PER_TURN` edited locally to 6 and to 4 and reverted; `cargo nextest run -p mesh --profile ci` (the per-PR set: no slow rows, no D9 goldens), default ε. Not run: `sweep`, the tour, N = 3, other ε rows.

**By reading, `crates/mesh/src` outside tests**: what needs a piece of an angular window narrower than some width, and whether it tests or assumes.

| site | needs | tests or assumes |
|---|---|---|
| `walk::loop_polygon`, unwrapping chord points by `Period::near` | consecutive points under half a turn: N ≥ 3 | assumes |
| `join` (the foot of a side's midpoint) | a side under half a turn in each angle, and on a torus its foot under a quarter turn round the tube | tests; a side failing it keeps the chart midpoint |
| `trimmed::repeat_columns` (#678's one-column shape) | no span between two copies of one vertex with exactly one column inside | tests: searches for the least clearing count whatever N gives |
| `curved::pole_columns`, a full revolve's seam | a 2π span never at `nu = 2`: N ≥ 3 | assumes (`the_full_2pi_seam_never_reaches_the_two_column_shape` pins it at N) |
| a torus face's copies a `v` period apart | rows between them (`work/tesslane/a-torus-faces-v-period-copies-are-held-off-678-by-the-row-cap-alone.md`): N ≥ 3 | assumes |
| `curved::grid_counts`, the sphere's wrap strip (π in `v`) | at least 2 rows: any N ≥ 2, and `meridian_rows` floors it at 2 | debug-asserts the floor has nothing to do; true at 8, 6, 4 and 3 |
| `geom_core::sym::manifest`, the horn cusp's copysign | the next point at `|v| ≥ π − cap`, away from 0: cap under π, N ≥ 2 | assumes |
| `cert.rs`, every certificate | nothing: each bound is exact or a sup over the triangle's own window at any width | n/a |
| `cert::cone_scale`, the rounding allowance | `|u|·Δu ≤ 32π`: a chart of 18 turns at N = 8, 8 at N = 4 | assumes; past it a triangle at δ reads as exceeded (a refusal, never a pass) |
| `sizing::sphere_grid_steps`' aspect lemma | none on N: the cap keeps `min(a, c)/min(b, c) ≤ max(1, a/b)` | n/a |

**By running.** Count pins that name 8 go red at both (`the_full_2pi_seam_never_reaches_the_two_column_shape`, `a_whole_eighth_of_a_turn_counts_alike_however_it_was_read`, `a_poisoned_step_refuses_through_the_angular_count`, `repeat_columns_answers_the_least_count_that_clears`) and three triangle counts move (`a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`, `a_cut_sphere_wedge_meshes_at_the_least_column_count` 8 → 6 at N = 6, `a_tube_thinner_than_its_sag_meshes_on_the_chart_lane` 64 → 36). Failures that are not a count:

- **N = 6, one, a measured relation**: `split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit`, the bored ball (sign 1, unsplit, placed) at δ 3 encloses 1.105 of the body's volume, past the row's bound of 1 (the row's doc calls the bound "a relation measured on these cells, not a promise"). Its cause is not measured.
- **N = 4, a mesh not closed**: a chord segment that is an edge of one face triangle, not two, in seven rows: `review_m2_pr6_checkmesh_audit::survives_washer_at_very_coarse_delta` (segment (0, 4)), `survives_concentric_slit_annuli`, `r2_mesh2_probes::r2_slit_annulus_at_several_proportions`, `review_m2_pr6_cert_oracle::survives_chordal_hunt_stock_bodies_coarse_and_fine`, `review_m2_pr6_errors::survives_certificate_exceeded_unreachable_over_body_sweep`, `mesh10r1_digest::r1_d9_digest_over_a_reviewer_corpus`, `join::tests::a_side_from_a_cones_apex_splits_on_the_rectangle_lane`.
- **N = 4, a refusal**: `Triangulation { face }` in `review_m2_pr6_cert_oracle::survives_chordal_hunt_mirror_nappe_cones`; `UnsupportedCurvedDomain` (the rectangle lane's spatial check, a point off its box by 0.325) in `join::tests::every_lane_reads_the_pieces_of_its_split` at δ 1e9 and in `a_shell_thinner_than_delta_meshes_split_or_unsplit` at δ 3.

None of the failures at N = 4 is read past its message, and no site above predicts them: the reading says 3 or 4 pieces a turn, and the running says the lanes have premises at 4 that the reading did not find (a planar face emitting no triangle along a 90°-plus chord is the likeliest shape of the first kind; not measured).

### Added from the cap's review (2026-12-07)

- `walk::unwrap_tie` and `walk::band_columns` read a QUARTER turn: a column within a quarter turn of its reference is taken as its copy, and one farther is a tie zone or a refusal (`LiftedColumnOff`). A piece passes a quarter turn at N = 4 (112.5°) and not at N = 5 (86.4°): a candidate for the N = 4 failures above. Read, not run.
- `trimmed::reach_graded` exempts a cone face whose `u` span is at most a quarter turn from grading (`a-cone-faces-row-grading-turns-on-a-quarter-turn-window-read-to-its-last-bit`): its premise is a triangle reaching no further than a quarter turn, which a column wider than a quarter turn breaks at N ≤ 4. Read, not run.
- `curved::pole_columns` and `trimmed::repeat_columns`: a quarter turn is 2 pieces at every cap in (¼, ½) of a turn, so at N = 8 (and any N from 5 to 8) the commonest window, a quarter turn whose step is vacuous, always arrives at the `nu == 2` shape and is lifted to 3. Read, and measured once: the needle funnel's half below its cut (2 counted, 3 laid).
