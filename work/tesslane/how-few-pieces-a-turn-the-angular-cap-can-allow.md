---
id: how-few-pieces-a-turn-the-angular-cap-can-allow
kind: issue
title: How few pieces a turn the angular cap can allow: 8 has no derived reason, and the least N the structure tolerates is not measured
status: open
opened: 2026-12-07
priority: P2
cost: M
design: true
refs: [8683, 8752]
---


Ev, on PR 8683 (2026-12-07), having asked what the reason for 8 was: "merging now and then looking to decrease N sounds good!" This row is the second half.

## What is known

- **8 has no derived reason.** The step was "capped at π/4" in the mesh crate's first commit (`b525c4e8bbf`, 2026-07-20) with none given. The constant's doc (`f9b4b4efe5a`, 2026-08-20) gave two: unwrapping a periodic chart by continuity along the boundary walk, and a closed rim of at least 8 chords. The number itself was never put to Ev.
- **`[mesh.sizing]` asks for the coarsest mesh the promises allow.** N is how coarse a round thing gets when δ asks for nothing: at 8 a cylinder under a huge δ is an octagonal prism, at 4 a square one.
- After the angular cap's unit, N is one constant (`sizing::PIECES_PER_TURN`), and the cap follows from it as turn·(N + 1)/N².

## What reads a piece's width in `crates/mesh/src` (read 2026-12-08 by the two designers, not run)

The cap unit's first pass listed sites in `walk.rs` and `curved.rs`; both files are gone since unit 6, and that list with them (it is in this file's history). What is live:

- `trimmed::walk_face` (a walked face, laid by `ruled_walk::Rows::walk`): every triangle lies within one chord of one row, and a fold is refused (`FoldedTriangle`) with no cure. On a cylinder a triangle with a short side on one rim and its third corner on the other is wound into the face once that corner is a quarter turn round from the short side's middle (its normal's dot with the outward normal there is h·2·sin(w/2)·cos(φ − w/2)). So a walked cylinder face assumes a piece under a quarter turn, and nothing states it.
- `TrimmedFace::attempt` (every other chart face): a fold is cured by adding a point inside (`inside_point`), up to `MAX_FOLD_ROUNDS` times. It assumes no width.
- `join::point_at`, the foot of a side's midpoint: tests its range, and a side failing it keeps the chart midpoint. Its doc says the rectangle and walked lanes lay no side wider than a quarter turn, which holds only while N ≥ 5.
- `trimmed::repeat_columns`: tests (it searches for the least count that clears); its doc spells 8 where any N ≥ 3 serves.
- `trimmed::reach_graded`: exempts a cone face whose `u` span is at most a quarter turn from grading.
- `cert::cone_scale`: assumes `|u|·Δu ≤ 32π`; past it a triangle at δ reads as exceeded, a refusal and never a pass.
- A closed rim has to be a polygon, and a vertex seen at both ends of a period needs lattice lines between its copies: 3.

## Measured at N = 6, 5, 4 and 3 (2026-12-07 and 12-08, on the landed cap)

Hosted probes (`probe.yml`, slow set, default ε), each tree one commit changing only `sizing::PIECES_PER_TURN`: N = 6, 4, 3 on `9c267bd06d` (the cap unit's lane), N = 5 on main `68635fc5a7` (the orchestrator). Baselines: `mesh` has no red at N = 8 (601 of 601 on main `2dbfe226e5`, run 47938821813); `sweep` has 27 reds on main (run 47926387714), the same 27 by name on the cap's tree and with the cap put back at π/4 (runs 47904696080, 47916421456), so below a `sweep` red counts only if it is not one of those. Every line is read from a panic message; no cause is traced. This supersedes the first pass above where they differ (that pass ran before unit 6 landed, on the fast set only).

**When N is read at all** (arithmetic, for a circle of radius r): the cap is turn·(N + 1)/N², and it is the step only where δ's own step is wider, δ > r·(1 − cos(cap/2)).

| N | cap | a whole turn | binds when δ/r exceeds |
|---|---|---|---|
| 8 | 50.6° | 8 pieces | 0.096 |
| 6 | 70° | 6 | 0.181 |
| 5 | 86.4° | 5 | 0.271 |
| 4 | 112.5° | 4 | 0.444 |
| 3 | 160° | 3 | 0.826 |

**`mesh` (601 rows).** Rows that only count (a triangle or column count, a D9 digest, a pin that spells 8 or 9/64) are 15 at N = 6, 15 at N = 5, 14 at N = 4, 14 at N = 3. What is not a count:

| N | run | not a count |
|---|---|---|
| 6 | 47922529184 | `split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit`: the bored ball (sign 1, unsplit, placed) at δ 3 encloses 1.105 of the body's volume (the row's bound of 1 is, by its doc, a relation measured on these cells, not a promise) |
| 5 | 47951948028 | the same row at 1.359; `join::tests::every_lane_reads_the_pieces_of_its_split` at δ 1e9 refuses `FoldedTriangle` (face 5v1) |
| 4 | 47922539202 | `FoldedTriangle` (face 3v1) on the bored ball in three rows (`join::tests::every_lane_reads_the_pieces_of_its_split` at δ 1e9, `split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit` and `split_rulings::a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge` at δ 3); `the_one_slit_band::a_filleted_holes_one_slit_band_meshes_with_its_slit_points_on_its_row`: "the band lays a lattice: rows [], 0 columns" |
| 3 | 47928327726 | the same four, and `join::tests::a_natural_body_holds_every_piece_its_split_makes` at δ 1e9: "the split made 0 pieces on the sphere and held 0" |

The first pass's seven N = 4 rows with a chord segment on one triangle (a mesh not closed) are green at N = 4 on the landed tree.

**`sweep` (4,325 rows).** The same three rows are red beyond main's 27 at N = 6, 4 and 3 (runs 47922534014, 47922543984, 47933682648); N = 5 is running (47951951380).

| row | N = 6 | N = 4 | N = 3 |
|---|---|---|---|
| `spheres_crossing_off_every_edge::a_circle_beside_a_pole_meshes_across_the_delta_sweep_where_the_fold_cure_converges` (1e-7 from the pole, a ∪ b, δ 0.2) | refuses `FoldedTriangle` (face 5v1) | the same | the same |
| `snowman::a_cap_thinner_than_delta_encloses_its_volume` (bound: at least 0.5 of the body's volume, a measured relation by its doc) | a cap of height 0.05 at δ 1 encloses 0.236 | a cap of height 0.001 at δ 1e9 encloses 0.424 | that cap encloses 0: a mesh of no volume |
| `the_football_revolves::a_thin_lemon_meshes_closed_wound_and_within_delta` (a count pin: one row of seven points, sixteen triangles) | (5, 12) | (3, 8) | (2, 6) |

**The tour** (the lane's local release build of `demo-tour`, each exported STL's triangle count against N = 8; frames not rendered): at N = 6, 82 of 83 STLs have the same count and `sheave.stl` goes 588 → 584. N = 4 and N = 3 are running.

**What the measurement says and does not.** No N below 8 passes clean: 6 has one refusal (a sphere face with a circle 1e-7 from its pole, at δ 0.2) and two thin bodies whose coarse mesh encloses a volume far from the body's; 5 adds a refusal on the bored ball at δ 1e9; at 4 and 3 a face lays no lattice and a split makes no pieces. Whether each is the lanes holding a premise at 8 that could be lifted, or a floor, is not known: none is read past its message. The tour says N is barely read at the δ a picture is made at.

## Weighed (2026-12-08): N is computed, and 5 is expected

Two designers weighed it (three rounds; the record is PR 8752's body and `docs/DESIGN-FORK-LOG.md`) and agree:

- **N is computed, not chosen, and is not a look.** `[tolerance.chordal]` gives the certified mesher no angular criterion, so the only reading of N the text allows is the fewest pieces the lanes are correct at.
- **The rule for what holds N up.** A lane states a width, as a named constant beside it, only where a wider piece gives a wrong mesh or a refusal the lane cannot cure. A fold a lane cures by adding a point is a corrected first guess, as `[mesh.sizing]` treats a step. N is the least count, three or more, whose piece is under every stated width.
- **The width that binds:** the walked cylinder face's quarter turn (above). The cap is 86.4° at N = 5 and 112.5° at 4, so **5 is expected** (likely, by reading), and it does not move with `trimmed::BOUNDARY_CLEARANCE`.
- Nobody rewrites a lane only to bring N down.

Ev's two questions are on PR 8752: whether a coarse mesh owes anyone a look, and the rule above.

**Owed before the number moves** (each a trace; none run yet):

1. A forced walked cylinder with a short chord on one rim opposite a full piece on the other folds at N = 4 and not at N = 5.
2. Whether `trimmed::walkable` keeps shallow frustums, which fold at smaller angles, off the walk. If it does not, that is a defect reachable at N = 8, to be filed, and not a width.
3. Which function raises the natural `FoldedTriangle` on the bored ball at N = 4 (δ 3, face 3v1): `walk_face` or `join::held`.
4. `sweep` at N = 5 (run 47951951380). A fold new against main's 27 and the three rows above, off the pole-circle class, raised by `walk_face` or `join::held` or by the chart arm at the end of its fold budget, restores 6. Fold rounds and points added per face at N = 8, 6 and 5.
5. All 72 cells of the pole-circle row at N = 8, 6 and 5 (the row panics at its first red cell, so 71 are unread at each).

**Owed whatever the value:**

- The count pins compute from N (about 15 rows in `mesh`, the football's in `sweep`).
- The two volume rows assert what is promised (`a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it`): `split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit`'s upper bound of 1 is not a relation a body with a bore has, and `snowman::a_cap_thinner_than_delta_encloses_its_volume`'s 0.5 is by its own doc a measurement.
- `join::point_at`'s doc and `repeat_columns`' doc (above).
- The N = 5 refusal on the bored ball at δ 1e9 runs under the test-only switch that splits every inside side (`a-side-the-join-could-split-has-a-piece-that-would-fold-or-fall-under-winding-resolution` records such forced folds at N = 8 on other bodies); the natural refusals begin at 4. "The split made 0 pieces" at N = 3 may be the test's setup assuming a side to split; check that first.
