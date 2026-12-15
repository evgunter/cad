---
id: how-few-pieces-a-turn-the-angular-cap-can-allow
kind: issue
title: How few pieces a turn the angular cap can allow: 8 has no derived reason, and the least N the structure tolerates is not measured
status: parked
opened: 2026-12-07
priority: P2
cost: M
refs: [8683, 8752]
blocked_on: [a-shallow-frustum-walks-into-a-fold, a-thin-torus-less-a-box-folds-past-its-rim-chord]
---


Ev, on PR 8683 (2026-12-07), having asked what the reason for 8 was: "merging now and then looking to decrease N sounds good!" This row is the second half.

## Decided (Ev, PR 8752, 2026-12-09 and 2026-12-15)

Both questions are answered as recommended, with one N for the whole mesh.

- **How round a thing looks, where δ asks nothing of it, is no concern of the certified mesher.** Ev, 2026-12-09: "agreed, no: as with eps, the only guarantee is that it's within delta of the surface (as represented up to eps)".
- **N is computed from the widths the lanes state, and a refusal some body reaches at every N is a defect, not a width.** Ev, 2026-12-09: "this broadly makes sense, but which lanes need different values of N?"; told that one lane states a width today (the walk's quarter turn, which gives 5), that it is one N and not one a lane, and that a per-lane N had not been weighed, Ev, 2026-12-15: "ok cool, 5 works; 8 or whatever is also fine if there's a specific reason it needs to be increased". So a count above 5 is acceptable where a stated width, with its reason, asks for it, which is the rule; a per-lane N is not wanted.

**What is left is the unit**: state the walk's width as a named constant beside `trimmed::walk_face`, compute `PIECES_PER_TURN` as the least count of three or more whose piece is under every stated width, make the count pins follow N, and re-word the docs that spell 8 (the list is in "What reads a piece's width" below). `crates/mesh/README.md`'s `MAX_ANGULAR_TURNS` clause is written and rides PR 8752, which stays open to carry it until the unit's code lands with it. The unit waits on the two rim-chord fold cures this row is parked on, since a smaller N meets both folds more often: the chord lens cut (PR 9312, landing through PR 8761) and the one division of the turn (PR 9335).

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

**`sweep` (4,325 rows).** The same three rows are red beyond main's 27 at N = 6, 5, 4 and 3 (runs 47922534014, 47951951380, 47922543984, 47933682648); at N = 5 the run's 30 reds are main's 27 and these three, compared by name.

| row | N = 6 | N = 5 | N = 4 | N = 3 |
|---|---|---|---|---|
| `spheres_crossing_off_every_edge::a_circle_beside_a_pole_meshes_across_the_delta_sweep_where_the_fold_cure_converges` (1e-7 from the pole, a ∪ b, δ 0.2) | refuses `FoldedTriangle` (face 5v1) | the same | the same | the same |
| `snowman::a_cap_thinner_than_delta_encloses_its_volume` (bound: at least 0.5 of the body's volume, a measured relation by its doc) | a cap of height 0.05 at δ 1 encloses 0.236 | a three-face cap of height 0.05 toward latitude 70, azimuth 20, at δ 1 encloses 0.257 | a cap of height 0.001 at δ 1e9 encloses 0.424 | that cap encloses 0: a mesh of no volume |
| `the_football_revolves::a_thin_lemon_meshes_closed_wound_and_within_delta` (a count pin: one row of seven points, sixteen triangles) | (5, 12) | (4, 10) | (3, 8) | (2, 6) |

**The tour** (the lane's local release build of `demo-tour`, each exported STL's triangle count against N = 8; frames not rendered): at N = 6, 82 of 83 STLs have the same count and `sheave.stl` goes 588 → 584. N = 4 and N = 3 (reported 2026-12-08T02:49Z): the tour runs to its end at both, and the same 82 keep their counts, with `sheave.stl` at 584 as at 6. Why the sheave moves is not read.

**What the measurement says and does not.** No N below 8 passes clean: 6 has one refusal (a sphere face with a circle 1e-7 from its pole, at δ 0.2) and two thin bodies whose coarse mesh encloses a volume far from the body's; 5 adds a refusal on the bored ball at δ 1e9; at 4 and 3 a face lays no lattice and a split makes no pieces. Whether each is the lanes holding a premise at 8 that could be lifted, or a floor, is not known: none is read past its message. The tour says N is barely read at the δ a picture is made at.

## Weighed (2026-12-08): N is computed, and 5 is expected once two fold defects are cured

Two designers weighed it (three rounds; the record is PR 8752's body and `docs/DESIGN-FORK-LOG.md`) and agree:

- **N is computed, not chosen, and is not a look.** `[tolerance.chordal]` gives the certified mesher no angular criterion, so the only reading of N the text allows is the fewest pieces the lanes are correct at.
- **The rule for what holds N up.** A lane states a width, as a named constant beside it, only where a wider piece gives a wrong mesh or a refusal the lane cannot cure. A fold a lane cures by adding a point is a corrected first guess, as `[mesh.sizing]` treats a step. N is the least count, three or more, whose piece is under every stated width.
- **The width that binds:** the walked cylinder face's quarter turn (above). The cap is 86.4° at N = 5 and 112.5° at 4, so 5 is expected. The traces confirm that width; the refusal they found at 5, a torus face whose fold cure runs out, is a defect that 8 reaches too (trace 6) and states none.
- Nobody rewrites a lane only to bring N down.

Ev's two questions are on PR 8752: whether a coarse mesh owes anyone a look, and the rule above.

**The five traces the designers asked for are run** ("Traces", below). What is still owed before the number moves:

- The rim-chord fold cured in both lanes: `a-shallow-frustum-walks-into-a-fold` (the walk, no cure) and `a-thin-torus-less-a-box-folds-past-its-rim-chord` (the chart arm, whose cure walks onto the rim). The torus face's refusal at N = 5 is the second of these arriving sooner (trace 6: a thin torus reaches it at 8 once the box's plane moves), so it states no width, and by the designers' condition the expected value is 5. A smaller N meets both more often, so they are mended first.
- Why a coarser lattice beside a sphere's pole turns a two-round cure into one that does not converge (the pole-circle cell at δ 0.2, at 6 and 5).

**Owed whatever the value:**

- The count pins compute from N (about 15 rows in `mesh`, the football's in `sweep`).
- The two volume rows assert what is promised (`a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it`): `split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit`'s upper bound of 1 is not a relation a body with a bore has, and `snowman::a_cap_thinner_than_delta_encloses_its_volume`'s 0.5 is by its own doc a measurement.
- `join::point_at`'s doc and `repeat_columns`' doc (above).
- "The split made 0 pieces" at N = 3 may be the test's setup assuming a side to split; check that first.
- `a-shallow-frustum-walks-into-a-fold`: a walked frustum folds at N = 8, with no cure, at a width that goes to 0 as its rims near each other. A smaller N only reaches it more often, so it is mended before N moves.

## Traces (2026-12-08)

Every trace ran locally on main `eaeb695ce` with `sizing::PIECES_PER_TURN` edited in a detached worktree (never committed) and `eprintln!` at each `FoldedTriangle` raising site: `trimmed::walk_face`'s own return, `TrimmedFace::attempt` at the end of its fold budget, `trimmed::mid_cure` (the cure's debris renamed as the fold), and `join::held`; plus, per chart face, the fold rounds and points the cure spent (`Rounds`). Debug build, `cargo nextest run -p mesh`.

### 1. Where the natural refusals are raised

**N = 4, the bored ball at δ 3** (`--test all -E 'test(a_shell_thinner_than_delta_meshes_split_or_unsplit) | test(a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge)'`). Measured: both rows refuse face 3v1 from **`join::held`**, not `walk_face`. Face 3v1 is the ball's **torus** face (ring (2, 1.05), the bore of radius 1 walked as face 4v1), meshed by the chart arm with no fold round. The walked cylinder 4v1 laid four pieces a turn, each a full quarter turn (rim points at u = 0, π/2, π, 3π/2 on both rims), and none of its triangles folded. The join split five sides of the torus patch (the census, unforced), each at the foot of its straight midpoint on the torus's inner equator (v = π, `join::point_at`): three ruling sides (u fixed, v 2.83 → 3.45) and two diagonals a quarter turn wide in u. Two pieces fold, e.g. chart corners (π, 2.832), (3π/4, π), (π/2, π): against the body's outward normal their corners read −0.50, −0.50, +0.06, while their unsplit parents read +0.67 at every corner (computed from the trace's chart points, `numpy`). The reach in azimuth is a quarter turn: the piece spans u π/2 → π, the side the parent split. *Shows:* at N = 4 the binding site on this body is the join's split of a quarter-turn side on a torus, the case `join::point_at`'s doc says the lanes do not lay; the walked cylinder at a full quarter turn opposite a full quarter turn does not fold. *Does not show:* that `walk_face` cannot fold at N = 4 (its trigger is a short chord opposite a full piece, which this walk does not have; trace 2).

**N = 5, `join::tests::every_lane_reads_the_pieces_of_its_split` at δ 1e9** (`--lib -E 'test(every_lane_reads_the_pieces_of_its_split)'`). Measured: face 5v1 is **not the bored ball**. The bored ball, the rod sliver and the ball less a box all pass; the refusal is the fourth body, **a torus (R 1, r 0.25) less the box x ≥ 0.5**, its inner torus face (v from π/2 to 3π/2). Raised by **`mid_cure`**: the chart arm's fold cure spent 31 rounds and 62 points, and the 32nd attempt met `UnresolvedWinding` on the face, renamed `FoldedTriangle`. The first folded triangles have a side on the rim v = π/2 (the tube's top circle, radius 1) 80° wide in u (−2.443 → −3.840) and a third corner at u = −π, v = 2.618; corner dots +0.79 at the third corner, −0.14 at both rim corners. Each round's point lands nearer the rim side (v 1.920, then 1.5707963267949119, then …017: by the last rounds within 1e-14 of it) and the fold stands again beside it.

**That refusal is natural, not the switch's.** A local scratch test (not committed) meshing the same body with plain `crate::tessellate`, no `FORCED`: measured at N = 5, δ 1e9 and δ 1 refuse `FoldedTriangle` (face 5v1, 31 rounds, 62 points), δ 0.3 and 0.1 mesh. At N = 6 and N = 8 all four δ mesh and **neither torus face takes a single fold round**. *Shows:* the row's "the N = 5 refusal on the bored ball at δ 1e9 runs under the test-only switch … the natural refusals begin at 4" is wrong on both counts: the body is the torus less a box, and it refuses at N = 5 without the switch. A chart face reaches the end of its fold cure at 5 and takes no round at 6 or 8. *Does not show:* the width at which this torus arm's rim side stops curing (a triangle on a rim side of any width folds when its third corner is near enough the rim, computed: least corner dot −0.25 at 50.6°, −0.59 at 80°, so it is the lattice's placement at N = 5, not a width read off the side alone), nor which of the body's torus faces' sides `[mesh.sizing]` makes 80° wide at N = 5 and how wide at 6.

### 2. A forced walked cylinder

A scratch test in `crates/mesh/tests/split_rulings.rs` (worktree only, not committed): the tube made by revolving the rectangle x 0.5 → 1, y 0 → 1 about y (`turned`, `Revolution::Full`), its outer cylinder's rims split with `Body::split_edge` (a public door; no boolean was found that places rim vertices at chosen azimuths, so the construction is the split, not a natural body), meshed by `mesh::tessellate` at δ 1e9 and δ 1, `check_mesh` on success. Top rim split at a and a + 1° to 4° (a short chord), bottom rim at b just past it, so the walk's triangle on the short chord takes its third corner at the bottom rim's u = 0, a single piece b wide. Measured (`walk_face enter` printed each face's polygon to confirm the pieces):

| top splits | bottom split | reach from the short side's middle | N = 4 | N = 5 |
|---|---|---|---|---|
| 105°, 109° | 110° | 107° | `FoldedTriangle`, raised by `walk_face` | meshes, closed (the 110° arc is two pieces) |
| 90.5°, 91.5° | 92° | 91° | `FoldedTriangle`, `walk_face` | meshes, closed |
| 87.5°, 88.5° | 89° | 88° | meshes, closed | meshes, closed |
| 84°, 85.5° | 86° | 84.75° | meshes, closed | meshes, closed (86° is one piece under 86.4°) |

The same at both δ. The folded triangle at 107°: chart corners (1.902, 0), (1.833, 0), (0, −1). *Shows:* the designers' reading holds: a walked cylinder triangle folds once its third corner is past a quarter turn from the middle of the opposite short side, the walk reaches it at N = 4 (a piece up to 112.5°) and cannot at N = 5 (read from `ruled_walk::Rows::walk`, not run: the walk's third corner and the short side lie in one piece of the opposite rim, so the reach is under that piece's width, at most 86.4°). The falsifier did not fire. *Does not show:* that the walked cylinder is the binding width; trace 1's torus at N = 5 binds first.

### 3. `trimmed::walkable` and shallow frustums

Read: `walkable` admits any cylinder or cone face with no ring whose outer lift is straight rows in one or two rim runs. It reads no half-angle and no rim ratio, so shallow frustums are walked. Measured at **N = 8** on main (scratch test, not committed: a tube revolved from (0.5, 0), (r₁, 0), (1, h), (1, 0.5), (0.5, 0.5), meshed by `mesh::tessellate`):

- With `Body::split_edge` (h 0.02, r₁ 0.9; small rim split at 40° and 42°, large rim at 44°): `FoldedTriangle` raised by `walk_face`, δ 1e9 and 0.1.
- **With no split** (h 0.01, r₁ 0.95; a 40-point δ sweep from 1e-3 to 2): `FoldedTriangle` raised by `walk_face` at δ 0.0728, and at 0.075 when re-run. The large rim takes 9 chords of 40° and the small rim 8 of 45°. The folded triangle has its side on the large rim (200° → 240°) and its third corner on the small rim at 225°. Four other (h, r₁) shapes mesh at every δ.

This is not the brief's shape: the brief had a short chord on the small rim. Here the small rim's point lies past the large rim's chord in the development, which happens once r₁/r₂ > cos(w·sin α / 2) (computed: 37.1° for this cone). Filed as `a-shallow-frustum-walks-into-a-fold`; `a-ruling-split-a-hair-from-its-end-folds-a-triangle` (closed, the chart lane) and `a-needle-funnel-cut-at-its-apex-refuses-folded` (the chart lane at the apex) are not it. *Shows:* a walked face can fold with no cure at N = 8, at a width that goes to 0 as the frustum flattens: a defect, not a width that holds N up. *Does not show:* how often a smaller N reaches it (a wider piece meets the bound sooner, so it can only get more frequent).

### 4. What the fold cure costs

`cargo nextest run -p mesh --profile ci -E 'not test(/trace_/)'` (the fast set, 495 rows, debug) at N = 8, 6 and 5 on main. Each chart-arm face meshing appended its fold rounds, fold points, correction rounds and outcome to a file. A face meshed twice counts twice. Measured:

| N | rows red | chart-face meshings | with any fold round | rounds taken (count of meshings) | most rounds / points |
|---|---|---|---|---|---|
| 8 | 0 | 1008 | 12 | 1 (4), 2 (6), 5 (2) | 5 / 18 |
| 6 | 13 | 896 | 12 | the same | 5 / 18 |
| 5 | 14 | 892 | 13 | the same, and **31 (1)** | **31 / 62** |

The 12 at every N are 10 sphere faces and 2 cone faces (the most is `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`'s cone, 5 rounds). The one face new at N = 5 is trace 1's torus less a box (`join::tests::every_lane_reads_the_pieces_of_its_split`, face 5v1): 31 rounds and 62 points, then the cure's own debris, refused. The rows red at 6 and 5 are the count pins the row already lists, the volume row, and at 5 the join row. *Shows:* below 8 the cure's work does not grow (no face nearer the budget of 32 at 6 than at 8), until one face at N = 5 exhausts it. That face takes no round at 8 or 6. *Does not show:* the slow set or `sweep` (the hosted N = 5 `sweep` run is the orchestrator's), nor torus bodies the fast set does not build.

### 5. The pole-circle map

`spheres_crossing_off_every_edge::a_circle_beside_a_pole_meshes_across_the_delta_sweep_where_the_fold_cure_converges` was edited locally to record every cell and not stop at the first red (not committed). Each cell is one off × op × δ: the mesh, `check_mesh` and `assert_meshed_geometry` under `catch_unwind`, or the refusal. Run with `cargo nextest run -p sweep --test all -E 'test(…)' --no-capture` at N = 8, 6 and 5 on main. Measured: of the 72 cells, the 24 at 1e-5 from the pole refuse the boolean at every N (as the row asserts through `refuses_its_departure`). Of the other 48:

| N | as the row expects | otherwise |
|---|---|---|
| 8 | 48 (39 mesh with their geometry held, the 9 at 1e-7 × δ 5e-2, 2e-2, 5e-3 refuse `FoldedTriangle`) | none |
| 6 | 45 | 1e-7 × {a ∪ b, b ∪ a, a ∖ b} × δ 0.2: `FoldedTriangle` (faces 5v1, 3v3, 5v1) |
| 5 | 45 | the same three cells, the same answers |

**The diff:** 6 and 5 agree cell for cell, and differ from 8 only at δ 0.2 at 1e-7 from the pole, in all three ops. The 1e-3 row is green at every N. Raising site, from the instrumented log: those three cells end in **`TrimmedFace::attempt` at the end of its fold budget** (32 rounds; the folds left are at chart (3.1466, 1.5697), beside the pole at v = π/2). The nine cells refused at 8 end in that budget (δ 2e-2) or in `mid_cure` (δ 5e-2, 5e-3), the same at all three N. *Shows:* the pole-circle class's one new red below 8 is the sphere arm's fold cure at δ 0.2, the coarse cell joining the three that refuse at 8 already. It arrives at 6, and 5 adds nothing to this row. **Rounds at N = 8** (measured, the per-face counter with each cell's label written beside it): the δ 0.2 cell at 1e-7 takes 2 rounds and 4 points in all three ops, so it is far from the budget at 8 and exhausts it at 6. The nine cells red at 8 take 28 (δ 5e-2, 750 points), 32 (δ 2e-2, 1937) and 31 (δ 5e-3, 866). At 1e-3 the most is 12 rounds (δ 5e-2). *Does not show:* why a coarser lattice beside the pole turns a 2-round cure into one that does not converge.

**6a. The box's face swept finely** (the orchestrator's second reading, which predicted a fold near c = 0.574). The torus of ring 1 was built with `crates/sweep/tests/a_thin_tube_cut_by_a_brick_meshes.rs`'s `torus`, less the brick x ≥ c, with c from 0.30 to 0.70 in steps of 0.02, at N = 8, δ 1e9, on main `c8db2d2be` (scratch test, not committed). Measured:
- r = 0.1 refuses `FoldedTriangle` (inner face 5v1) at c = 0.54, 0.56 and 0.58, each by `mid_cure` after 18 rounds and 108 points, not at the end of the budget.
- r = 0.05 refuses at c = 0.58 only (18 rounds, 248 points).
- Every other cell meshes with no fold round.
- At r = 0.1, c = 0.56, the first attempt's rim chords are 49.6° wide, one centred at u = −180°, and a lattice node sits under its middle at v 135° and 225°: ρ·cos φ = 0.929 against R·cos(w/2) = 0.908. The rim triangles 6.8° off their chord's middle also cross (0.923); those 13.6° off do not (0.903). The projected test agreed with the fold read on 10 of 10 rim triangles in every refusing cell.
- By round 18 the cure's points stand on the rims (v within 1e-8 of π/2 and 3π/2).

*Shows:* the claimant's arithmetic holds where it predicted (five chords of about 50° with a node under the middle one), and the refusal is the rim-chord class at N = 8. *Does not show:* whether `repeat_columns` or the clearance ever moves that node (in these cells it did not).

**6b. `a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta`.** Its body was built with that row's own construction: the `sweep` test's `torus(10, 0.5)`, less `brick((0.2, 50), (−0.115, 50), (0.065, 50))`, both `finished`. On main `c8db2d2be` at N = 8 it meshes at δ 30, 3 and 1, with no fold round on either torus face (measured, instrumented). That row's refusal does not reproduce on main, so its class cannot be read from it here. Noted on that row.

### 7. A flat shoulder ring, the N = 5 torus's columns, the frustum's three points

All runs at N = 8 on main `72fd64ee6` unless stated, through a scratch test (not committed) with the planar lane's `Triangulation` sites, `walk_face` and the chart arm's window, column count and rows instrumented.

**7a. A flat shoulder ring.** The polygon (0.5, 0), (0.95, 0), (0.95, 0.3), (1, 0.3), (1, 0.5), (0.5, 0.5) was revolved a full turn about `y` (`split_rulings::turned`): a tube whose outer wall steps out at y 0.3 through a flat annulus (face 6v1) between a rim of radius 0.95 (shared with the cylinder below) and one of radius 1 (shared with the cylinder above). `mesh::tessellate` ran over the frustum's 40-point δ sweep plus δ 0.0728 and 0.075. Measured:
- 39 of 42 cells mesh closed.
- δ 0.0728 (both copies) and δ 0.075 refuse **`Triangulation { face: 6v1 }`**. It is raised in `planar::triangulate_chart` where `try_add_constraint` answers empty: a boundary segment crosses another constraint.
- At those δ the annulus's loops are 9 points on the large rim (every 40°) and 8 on the small (every 45°). Three small-rim points lie outside the large rim's 9-gon (a point-in-polygon test on the traced loop): one at the middle of a large-rim chord and two 5° off a chord's middle. 0.95·cos 0° and 0.95·cos 5° = 0.9464 both exceed the chord's 1·cos 20° = 0.9397.
- The two rims' counts differ at 15 other δ (71/69 down to 10/9), and none crosses or refuses. Computed: an n-chord large rim reaches inside the small one only when cos(π/n) < 0.95, so n ≤ 9.

*Shows:* the prediction holds. The planar lane refuses this boundary typed, and it is the boundary that folds the frustum's walk at the same δ. *Does not show:* any other ratio of rim radii.

**7b. The N = 5 torus's columns** (R 1, r 0.25, less x ≥ 0.5, built with the `sweep` test's `torus`; N = 5, δ 1e9). Measured:
- On the inner face 5v1 the u window is 50.34° to 309.66° (span 259.31°).
- `axis_count` gives **4 columns** and `repeat_columns` leaves 4, so they are **64.83° wide**, with interior nodes at 115.17°, 180° and 244.83°.
- The rim's points are at 60°, 140°, 220° and 300° (three chords of 80°, middles at 100°, 180° and 260°).
- The lattice rows are v 150° and 210°.
- So the outer nodes are **15.17° off** their chords' middles. Trace 6's "25.2° off" was an arithmetic slip of mine: the traced third corner −115.2° against the chord middle −100° is 15.2°, with ρ·cos φ = 0.756 < 0.766 (corrected above). The fold test's 6-of-6 agreement was computed from the chart points and stands.

Why 50.34° and not the reader's 48.2°: the window is read from the trim polygon's points (`trimmed`, the `(u0, u1)` extent), not from the curve. The box's section curve reaches its least u (48.19°, where ρ = 0.75 at v 180°) between chord points. Its points stand at v 150° and 210°, where ρ = 0.7835 and acos(0.5/0.7835) = 50.35°. The window is neither 48.2° nor 70.4°.

**7c. The frustum at δ 0.0728** (trace 3's body: (0.5, 0), (0.95, 0), (1, 0.01), (1, 0.5), (0.5, 0.5)). From the walk's traced polygon: large-rim points every 40° (0° to 360°), small-rim points every 45°. In the development (sin α = 0.981, s₁/s₂ = 0.95, computed), a small-rim point at φ from a large chord's middle lies past it when 0.95·cos(0.981·φ) > cos(0.981·20°) = 0.9420:
- the points at 180° (φ 0, 0.950) and at 135° and 225° (φ 5°, 0.9465) are past their chords: three folds;
- 90° and 270° (φ 10°, 0.936) are not, and 0° and 45°/315° are not (0° is shared; 315° is 15° off).

`walk_face` returns at its first fold, the one at 225° (chord 200° → 240°), so the other two are computed, not raised. The other faces: the outer cylinder wall (5v1) and the inner bore (3v1) entered the walk, and both planar annuli entered the planar lane (4v1 with loops of 9 and 8, 7v1 with 8 and 8). None raised an instrumented refusal before the cone's fold ended the call. Whether each would have completed is not read: the faces are meshed in an order the log does not fix, and the call returns at the first refusal.

**7d. The fold read across a tube** (measured: a scratch lib test calling `validate::folded` and `validate::normal_bound` directly on `join::tests::less_box`'s torus faces; tubes 0.25, 0.1 and 0.01, ring 1, N irrelevant).
- Triangle: A and B are the ends of a top-rim chord (v = π/2, u 156° and 204°), and C is a bottom-rim point (v = −π/2). The two windings read are A, B, C and B, A, C. Both torus faces, of sense `true`, read the same: the rims are shared, so the outward normals at the corners are ±y.
- **C inside the chord's span (u 180°):** the corner dots (unnormalized normal · outward unit normal) are −0.0703, −0.0703, +0.0703 in one winding and the negatives in the other, against a bound of 1.5e-15. **Folded in both windings.**
- **C at the chord's end (u 204°):** the dots are 0, 1.65e-16, 1.65e-16 against a bound of 1.7e-15: a tie, and `folded` reads a tie as folded. **Folded in both windings.**
- The dots are the same at every tube thickness. The normal's y component is the cross product of the triangle's horizontal sides, which r does not enter.

*Shows:* the prediction holds. A triangle across the tube from a top-rim chord to a bottom-rim point is read folded whichever way it is wound, at any thickness, and at the chord's end it is a tie read as a fold.

**7f. The frustum with its large rim split at the folding azimuths** (trace 3's body, the large rim split by `Body::split_edge` at 135°, 180° and 225°, `mesh::tessellate`; measured).
- At δ 0.0728 and 0.075 it **meshes**: `check_mesh` (closed, wound) passes, and so do `reach_probes::geometry_but_the_volume` and `geometry_enclosing` against the unsplit body.
- The large rim is chorded per arc into **12 chords**: 0°–135° in four of 33.75°, 135°–225° in four of 22.5°, 225°–360° in four of 33.75°.
- The outer cylinder wall (5v1) holds the same 13 points on that rim (and 9 on its top rim, every 40°) and meshes. The cone's small rim keeps its 8 points every 45°, so each small-rim point at 135°, 180° and 225° stands at a large-rim chord's end.
- The other small-rim points (45°, 90°, …) are 5.6° off the middles of 33.75° chords. Computed: 0.95·cos(0.981·5.6°) = 0.9455 < cos(0.981·16.9°) = 0.958, so they are not past them.

*Shows:* the prediction holds: once the small rim's points are the large rim's chord ends, the walk writes no fold and the body meshes closed.

**7e. Dropping the folded lattice nodes** (a local hack in `TrimmedFace::emit`/`attempt`, not committed). A folded triangle with one lattice node and two boundary corners has its node removed from the candidates instead of a centre point added, and the face is triangulated again. Any other fold still takes the centre cure. On the `sweep` test's `torus(1, r)` less the brick x ≥ c, δ 1e9 and δ 1 alike:
- **Variant A: drop only where the two boundary corners are one constrained chord.** At N = 8, tube 0.1, c 0.85, the first round drops all 12 nodes of the rows next to the rims (v 135°, 225°). Four folds then remain, each joining a middle-row node (v 180°) to a rim point and a section-curve point with no constraint between them. They take the centre cure, its points then fold on rim chords and are dropped, and the two alternate until the face's rounds run out (the hack loops; 20 drop rounds, 88 drops). **No mesh.**
- **Variant B: drop the node of any folded triangle with exactly two boundary corners.** At N = 8, tube 0.1, c 0.85: **meshes, closed and outward-wound** (`check_mesh`, `differential::assert_outward`). 14 nodes dropped in 2 rounds (12 beside rim chords, then 2 middle-row nodes), with no centre cure.
- **N = 5, tube 0.25, c 0.5, both variants:** meshes closed and outward-wound. One round drops 2 nodes (u 180° at v 150° and 210°, four chord folds).
- No fold of boundary points alone appeared in any of these cells.

*Shows:* on both traced cells, leaving the folded nodes out meshes the face where the centre cure does not converge, provided the drop also takes a node folded against two boundary points that are not one chord. *Does not show:* the certificate's margin after the drops (the mesh passed the face's δ verdict at δ 1e9 and 1 only), any other body, or the cost on the suites.

**7d, as the face winds** (the sharpened read; measured on main `a4eed2641`, a scratch lib test). On `less_box`'s tube-0.25 inner face (5v1, sense `true`), a small chart-counter-clockwise triangle at (180°, 180°) faces outward, so the face winds chart-counter-clockwise. The triangle is A (156°, 90°) and B (204°, 90°) on the top rim, and C on the bottom rim's circle (v 270°), evaluated on the surface with no body changed, taken in chart-counter-clockwise order (A, B, C).
- **C at the chord's middle azimuth (180°):** dots −0.0703 (A), −0.0703 (B), +0.0703 (C), bound 1.5e-15: **folded.** The designers' −2·s·R·(cos φ − cos(w/2)), with s = sin(w/2), R 1, φ 0 and w 48°, gives −0.0703.
- **C at the chord's end azimuth (204°):** 0, 1.65e-16, 1.65e-16, bound 1.7e-15: **a tie, read as folded.**
- The outer face (8v1) reads the same triangle the same way.

**7g. A small hole wholly inside an outer chord's lens** (measured, main `a4eed2641`, N = 8). Built by extruding by 0.1 (`sweep::extrude`) a profile of the unit circle (`bulge_loop` through (±1, 0)) and a hole of radius 0.01 centred 0.97 from the axis at azimuth 22.5°. That is the middle of the outer rim's chord 0°–45°, whose octagon passes 0.924 from the axis, so the hole's polygon lies wholly outside the octagon and no chords cross.
- **δ 1e9, 1 and 0.1: `mesh::tessellate` returns `Ok`, and the mesh is wrong.** `validate::check_mesh` answers `MismatchedWinding { edge: (2, 14) }`.
- Both planar faces (1v1 at z 0.1, 2v1 at z 0) are 12 triangles of area 2.82871: the outer octagon's 2.82843 **plus** the hole's octagon, 0.00028. Two triangles of each cover the hole's centre. **The hole is filled**, while its wall faces (5v1, 6v1, 8 triangles each) are meshed. The outer rim's points are every 45°.
- **δ 0.01:** the rim takes 24 points (every 15°), the mesh is closed, no triangle covers the hole's centre, and the area is 3.10555.
- **Contrast, δ 1e9:** a hole centred 0.90 from the axis (inside the octagon) meshes closed, 16 triangles a face, area 2.82814 (the octagon less the hole), hole open. Centred 0.924 (straddling the chord), it refuses `Triangulation` on face 1v1.

*Shows:* the planar lane's fill takes a hole that lies outside its outer polygon as material: the octagon is filled, and so is the hole. It returns a mesh that is not closed, with no refusal. A hole straddling the chord refuses, and one inside meshes right. Not filed here (the orchestrator files it). `a-thin-arc-bounded-face-refuses-as-corrupt-geometry-at-a-coarse-delta` is the crossing case (7a, and the 0.924 hole), not this one.

**7h. Variant B over the faces that fold today** (measured, main `1b411d1d3`, N = 8, debug; the 7e hack, not committed, logging each face's rounds and each fold's corners). Two spellings were run:
- **B:** the node of any folded triangle with exactly two boundary corners is dropped, whatever put it there.
- **B′:** only the face's own lattice nodes are dropped, so a point the centre cure or the δ correction added never is, and any other fold keeps the centre cure.

**Changed outcomes first.**
- **B′: none.** The 48 meshed cells of the pole-circle map have the same outcome as main (39 meshes, 9 `FoldedTriangle` at 1e-7, δ 5e-2, 2e-2, 5e-3). The node drop ran in 21 of the cells that mesh in both. The `mesh` ci fast set: 495 of 495 pass, as on main.
- **B: 21 of the 48 map cells change.**
  - At 1e-3, δ 0.2 and 0.1 (all three ops), meshes becomes `CertificateExceeded` (bound 0.288, 0.188) after 7 drop rounds and 14 nodes.
  - At 1e-7, δ 0.2, 0.1 and 2e-4, meshes becomes `FoldedTriangle`: 64 drop rounds, then the fold budget.
  - At 1e-7, δ 5e-2 and 2e-2, `FoldedTriangle` becomes `CertificateExceeded`.
  - On the ci set, B turns `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice` red: "the quarter funnel, above: meshes, got FoldedTriangle { face: 6v3 }", 32 drops and 32 fold rounds.
  - In each, B drops the cure's or the correction's own points, and they come back: a drop-and-cure cycle, not the rule. So the rule has to name lattice nodes.

**The 12 face meshings that take fold rounds on main** (ci set: the sphere faces of `a_first_guess_four_times_coarse_meshes_under_the_rule`, `a_pole_triangle_through_the_axis_is_a_fold_the_cure_meets`, `an_over_delta_first_guess_is_corrected_and_refuses_typed`, `route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes`, and the funnel's cone).
- Their folds, every attempt counted, by lattice-or-added corners: 70 of boundary points alone, 8 with one, 20 with two, 4 with three.
- The 8 with one (exactly two boundary corners) are all on points the cure added. B′ dropped none, and every one of the 12 meshes as on main.
- Six of them fold on boundary points alone; the centre cure clears them, on main and under B′ alike.

**On the map under B′,** the faces that fold at 1e-3 fold first with one lattice corner (5 of 5 at δ 0.2, 3 of 3 at 7e-2). Their nodes are dropped, the face meshes, and it passes the cell's geometry check. The 1e-7 faces also fold on boundary points alone (2 or 3 a face) and keep the centre cure, with the same outcomes as main.

*Shows:* the wider rule costs nothing on these runs once it is confined to the lattice's own nodes: no changed outcome on the map or the ci set. Spelled over every point the lane holds, it turns 21 map cells and one ci row red. *Does not show:* the slow set, `sweep`'s other modules, or a release build.

**7h, boundary-only folds** (read from 7h's logs, no new run). A fold is boundary-only when all three corners are polygon points, with no lattice node and no added point. As the designers worded it, the answer refuses such a fold at once. Under both main and B′ the centre cure takes these folds instead.
- **The pole-circle map, at 1e-7 only:** every cell's sphere face (5v1 or 3v3) has 2 or 3 boundary-only folds on main (B′: 2 to 9). Each has one corner on the pole vertex (chart (2π, π/2)) and two points of the circle 1e-7 from the pole, e.g. (6.27849, 1.5707350), (6.27750, 1.5707043).
  - **15 cells mesh only because the centre cure mends them:** δ 0.2, 0.1 and 7e-2 (2 rounds), 1e-3 (3) and 2e-4 (6; 7 under B′), in each of the three ops.
  - The other 9 at 1e-7 refuse on main and under B′ alike.
  - No cell at 1e-3 has one.
- **The ci set, two tests** that mesh only because the centre cure mends boundary-only folds:
  - `route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes`: sphere face 4v1, 17 a meshing (four meshings), 2 rounds. Its points are on a small circle near the pole (v about −1.53).
  - `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`: cone face 6v3, one beside the apex (slant about 1e-3 at u 0, 1.048, π/2), cleared within the face's 5 rounds (two meshings).
  - Under the answer as written, both would refuse.

*Shows:* refusing a boundary-only fold at once would turn 15 map cells and 2 ci rows from meshes to refuses. All are folds beside a sphere's pole or a cone's apex, where today the centre cure mends them in 2 to 6 rounds.

**7i. Counting T0, T1, T2 before any cut is built** (measured, main `1fb72c0d4`, N = 8, debug). A throwaway hook (not pushed) runs right after `compute_chords`. For every face of kind plane, cylinder or cone, it reads every pair (a chord of an edge of that face, a boundary point of that face that is not the chord's end). The chord is wound in loop order, so the face is on its left. The tests:
- **T0:** `validate::folded` on (chord start, chord end, point), with a tie read as folded.
- **T1:** T0, and the foot of the point on the whole curve (a conic over its full turn; any other curve over three times the chord's span) lies strictly inside the chord's span and strictly nearer than both chord ends.
- **T2:** T0, and the foot on the chord's own arc is strictly inside the arc (strictly nearer than both ends), and the point is on the face's side of the arc there (`outward × tangent`).
- **Straight edges:** T0 and T1, with the foot on the line.

A first pass counted feet at a chord's end as inside (a sampled foot lands a hair inside the span) and chords under 1e-9 long. Those are corrected, and the numbers below are the second pass's.

| body (δ) | meshes today | faces | curved pairs | T0 | T1 | T2 | straight pairs, T0, T1 |
|---|---|---|---|---|---|---|---|
| P1 frustum (0.0728, 0.075) | `FoldedTriangle` 6v1 | 5 | 1246 | 679 | 3 | 3 | 90, 48, 0 |
| 7a shoulder ring (0.0728, 0.075) | `Triangulation` 6v1 | 6 | 1470 | 839 | 3 | 3 | 88, 48, 0 |
| 7g disc, hole at 0.97 (1e9, 1, 0.1) | Ok, `check_mesh` `MismatchedWinding` | 6 | 704 | 320 | 16 | 16 | 64, 16, 0 |
| the same (0.01) | Ok, clean | 6 | 3200 | 1056 | 0 | 0 | 128, 16, 0 |
| 7g disc, hole at 0.90 (1e9) | Ok, clean | 6 | 704 | 304 | 0 | 0 | 64, 16, 0 |
| plain cylinder (1e9, 0.1: 8 chords; 0.03: 13; 0.01: 23, computed) | Ok, clean | 3 | 320 to 2990 | 160 to 1472 | 0 | 0 | 28 to 88, 16 to 44, 0 |
| plate with a round hole (1e9, 0.1, 0.01) | Ok, clean | 8 | 288 to 1088 | 200 to 832 | 0 | 0 | 144 to 240, 8, 0 |
| dovetail plate (1e9, 0.1) | Ok, clean | 10 | 0 | 0 | 0 | 0 | 160, 32, **8** |

- **The firing pairs.** The frustum and the ring fire on the three small-rim points 7c and 7a named (on the frustum, e.g. chord (−0.5, 0.01, 0.866) → (−0.940, 0.01, 0.342), point (−0.672, 0, 0.672), arc foot (−0.707, 0.01, 0.707)). The filled hole fires on all 8 hole points against the chord (1, 0) → (0.707, 0.707), on both flat faces.
- **The dovetail plate** (the plate x 0–3, y 0–1, a slot from y 0.5 at x 1–2 to its mouth at y 1, x 1.3–1.7, extruded 1) meshes clean, and T1 fires on its straight sides, 4 a flat face. The slot's bottom (2, 0.5) → (1, 0.5) fires against the mouth corners (1.7, 1) and (1.3, 1), with feet (1.7, 0.5) and (1.3, 0.5). Each flank fires against the far bottom corner, e.g. (1.7, 1) → (2, 0.5) against (1, 0.5), foot (1.735, 0.941). The claim holds: T1 fires on a right face.
- **(b) The 48 pole-map cells:** 48 tessellate calls and 0 faces read. The bodies are spheres, which this count does not read.
- **(c) The `mesh` ci set:** 2018 tessellate calls in 223 tests, 7418 faces, 20.85 M curved pairs.
  - T0 9,709,926; **T1 157; T2 4**. Straight edges: 239,094 pairs, T0 82,590, T1 6,214 in 63 tests.
  - **T2's four are all in `split_rulings::a_thin_d_prism_split_on_every_line_edge_refuses_as_its_split_caps_do`**, a body its test holds to a refusal. There a split point of the D's straight side stands between the arc's chord and the arc (point (0.898, −0.459, 5.792) against chord (0.423, −0.449, 5.947) → (1.374, −0.469, 5.637), arc foot (0.895, −0.521, 5.786)).
  - Curved T1 fires in seven tests, among them bodies that mesh right: `reach_probes::a_pipe_notched_on_its_seam_meshes_at_every_delta` 78, `mesh10r1_digest::r1_d9_digest_over_a_reviewer_corpus` 10, `patch_memo::the_trimmed_lane_misses_when_only_the_sense_flips` 4. The others are refusal rows (`errors::two_faces_refusing_differently_report_the_first_in_arena_order` 45, `m5_pr11_trimmed::a_wall_wound_against_its_sense_refuses_typed` 11, `iso_rectangle_door::a_zero_width_slit_passes_the_door_and_refuses_at_its_complement` 5) and the D prism (4).
  - Every T1-only firing sampled is 7d's shape: a chord of one rim of a cylinder against a point of the other rim within the chord's span (e.g. pipe: chord (0.999, 0.039, 0.5) → (0.997, 0.079, 0.5), point (0.999, 0.040, −2), foot (0.999, 0.040, 0.5)). T2 does not take it: its arc foot is the point's own azimuth, and the point is not between the chord and the arc.
  - One ci row fails under the hook, `the_eps_inventory_is_pinned`: the hook's own tolerance literals, not a kernel change.

*Shows:* the designers' expectation holds on every body read. T2 is zero on every face that meshes right today and nonzero on the frustum, the ring and the filled hole (and on the thin D prism, which refuses today). T1 and T0 alone do not separate them: T1 fires on right cylinders (7d's cross-tube triangle) and on right plates' straight sides (the dovetail), and T0 fires on about half of all pairs. *Does not show:* the slow set, `sweep`, faces of other kinds, or a non-conic curved edge in quantity (192 non-conic pairs in the ci set, none firing).

**7i, further** (measured, main `653174760`, debug; the same hook with the fold dots logged, a torus pass, and scratch tests, none committed).

*The read.* `validate::folded` itself, ties included, on (chord start, chord end, point), with the chord in its own loop direction on the face (the face on its left). A corner with no finite outward normal (a cone's apex) is passed as having no normal. **"Nearest" and "the face's side" are taken in 3-space, not in the unrolling.** The foot is the 3-D curve's nearest point, and the side is the sign of (P − F)·(outward(F) × tangent(F)).

- **The frustum by height** (radii 0.95 and 1, δ 0.0728: 40° chords on the large rim, 45° on the small, N = 8):
  - h 0.0225: T2 1 (the point at 180°), main refuses `FoldedTriangle` on the cone.
  - h 0.0231: T2 1, main refuses `FoldedTriangle`.
  - h 0.0240: T2 0, main meshes clean.
  - At 0.0231 the fold read is strict, not a tie: dots −1.73e-4, −1.73e-4 at the chord's corners and +2.27e-4 at the point, bound 1.2e-15.
  - Computed, not run: the unrolled chords cross only while 0.95 > cos(20°·sin α), that is h < 0.0228. **So at h 0.0231 an unrolled lens would not fire while main refuses. The 3-space T2 fires there, consistent with the designers' 0.0234 for the read in space.**
- **T2's firings on walked faces are strict folds, never ties.** The frustum cone (P1, h 0.01) reads chord-corner dots −0.0032 to −0.0057, h 0.0225 reads −4.9e-4, h 0.0231 reads −1.7e-4; bounds about 1.2e-15. All other T2 firings in this batch are on planes.
- **The crowned dovetail** (the slot's bottom an arc of bulge ±0.1; +0.1 adds material, the arc rising into the slot, signed volume 2.680 against the plain slot's 2.650 at δ 0.01): T1 4, **T2 0**, at δ 1e9 and 0.01, both bulge signs, N = 8 and N = 5. Main meshes clean at all of them. The plain dovetail: T1 8 (straight sides), T2 0, meshes clean.
- **A hole tangent to the outer loop (a pinch).**
  - The extrude door refuses both pinches (`profile` `NonSimple`, `Touch`).
  - Through a boolean: the disc of radius 1 less a rod of radius 0.2 centred at (0.8, 0), tangent inside the rim at (1, 0).
    - At N = 8, δ 1e9 and 0.1: **T2 4, all exact ties.** Two hole points lie on the outer chords' lines, e.g. (0.941, 0.141) on (1, 0) → (0.707, 0.707). Dots about 1e-17 against a bound of 1.4e-15. Main refuses `UnresolvedWinding` on the top face.
    - At δ 0.01: T2 0, and main returns a mesh that fails `check_mesh` with `NonManifoldEdge { count: 4 }`. The body itself has an edge four faces meet at the tangent line, so whether that mesh is wrong is not settled here.
    - At N = 5: δ 1e9 refuses `Triangulation` (T2 4, ties at (0.9, ±0.173) on the 72° chords); δ 0.1 and 0.01 return the same non-manifold mesh, with T2 0.
  - The square plate less a rod tangent to its side refuses at the boolean (`EdgeInFace`, `Tangent`).
- **Hand splits** (`Body::split_edge`, as 7f did for the frustum, N = 8):
  - **The 7g disc (hole at 0.97)**, its two outer circles split at 22.5°: at δ 1e9, 1 and 0.1 it meshes clean, signed volume 0.2920, no triangle covering the hole's centre, T2 0. **The hole is present.**
  - **The 7a ring**, its outer rim split at 135°, 180° and 225°: at δ 0.0728 and 0.075 it meshes clean, signed volume 1.0066, T2 0.
- **N = 5** (the constant changed locally):

| body | N = 8: T2, main | N = 5: T2, main |
|---|---|---|
| P1 frustum, δ 0.0728 and 0.075 | 3, `FoldedTriangle` | 3, `FoldedTriangle` |
| 7a ring, δ 0.0728 and 0.075 | 3, `Triangulation` | 3, `Triangulation` |
| 7g disc, hole 0.97, δ 1e9 and 1 | 16, wrong (`MismatchedWinding`) | 12, wrong |
| the same, δ 0.1 | 16, wrong | 12, wrong |
| the same, δ 0.01 | 0, clean | 0, clean |
| 7g disc, **hole 0.90**, δ 1e9 | 0, clean | **12, wrong** (`MismatchedWinding`: the pentagon's chord passes 0.809 from the axis) |
| plain cylinder, δ 1e9, 0.1, 0.03, 0.01 | 0, clean (8, 8, 13, 23 chords) | 0, clean (5, 7, 13, 23) |
| plate with a round hole, three δ | 0, clean | 0, clean |
| dovetail, crowned dovetail | 0, clean | 0, clean |

- **The `mesh` ci set at N = 5:** 1916 calls, 223 tests, 7288 plane, cylinder and cone faces. T0 9,591,166; T1 156; **T2 4**, the same thin D prism as at N = 8, a refusal row. Straight T1 6,016. Its red rows are the count pins, the volume row and the fold rows the N = 5 runs above already named, plus `the_eps_inventory_is_pinned` (the hook's own tolerances).
- **The torus as a control** (the rule is not asked there; read separately):
  - The 7e cells at N = 8: tube 0.1, box 0.85 (refuses `FoldedTriangle`): T0 540, T1 16, T2 0. Tube 0.25, box 0.5 (meshes clean): T0 432, T1 12, T2 0. **T2 does not see the thin torus's fold**, which is a lattice node past a rim chord, not a boundary point.
  - Over the ci set at N = 5, torus faces read T2 1,369 in 26 tests, nearly all bodies that mesh right (the donuts, `genus::donut_tessellates_the_torus` 40, `r2_mesh7_probes::every_donut_split_meshes_and_measures_as_the_donut` 270). Many are ties at a corner on the tube's top or bottom circle (dot 0.0), e.g. a chord of one of the tube's own (minor) circles, (1.524, −0.155, 0) → (1.524, 0.155, 0), against a point on the tube's bottom circle across the hole, (−0.165, −0.5, −1.993), dots 0.586, 0.586, 0.0.
  - **The 3-space lens does not transfer to the torus.**

*Shows:* on planes, cylinders and cones the 3-space T2 is zero on every face that meshes right in this batch, at N = 8 and N = 5. It is nonzero on every one that meshes wrong or refuses by a crossed chord: the frustum to h 0.0231, the ring, both filled-hole discs, and the pinch at coarse δ (as ties). An unrolled reading would miss the frustum between h 0.0228 and 0.0234. The pinch's fine-δ non-manifold mesh is not seen by T2, and may be the body's own topology. *Does not show:* the slow set, `sweep`, the ci set's torus faces at N = 8.

### What the traces say about "5 is expected"

- **The walked cylinder's quarter turn is real** (trace 2, measured): it folds at N = 4 and cannot at N = 5.
- **It is not what binds.** At N = 5 a natural body, a torus (R 1, r 0.25) less the box x ≥ 0.5, refuses `FoldedTriangle` at δ 1e9 and δ 1 without the test switch (trace 1). The chart arm's fold cure runs 31 rounds and then refuses; the same face takes no round at 6 or 8 (traces 1 and 4). Trace 6 reads it: it is not a width of the torus arm but a rim-chord fold (a third corner past the chord's line), which a thin torus less a box reaches at N = 8 already (`a-thin-torus-less-a-box-folds-past-its-rim-chord`). A smaller N reaches it sooner, but it does not hold N up.
- **The natural N = 4 refusal on the bored ball is the join's**, not the walk's (trace 1): `join::held`, splitting a quarter-turn side of a torus face.
- **6 adds only the pole-circle cell at δ 0.2** (trace 5): its fold cure takes 2 rounds at 8 and exhausts the budget at 6, in a class that already refuses at 8 at three finer δ. 5 adds nothing to that row.
- **A walked shallow frustum folds at N = 8** (trace 3, filed `a-shallow-frustum-walks-into-a-fold`). This is a defect reachable today, not a width.

### 6. A thin torus at N = 8

The hypothesis tested, from the orchestrator: the N = 5 torus refusal is not a width but a rim-chord class in the chart arm. A triangle on a rim chord of width w is wound against the face when its third corner lies farther from the axis than the chord's midpoint, R·cos(w/2). The cure's point then lands nearer the rim and walks onto it. A thin tube (r/R under about 0.136) should then reach it at N = 8. Measured on main `ecb3bc6ad` at N = 8 with the trace 1 instrumentation, plain `crate::tessellate`, and a scratch test (not committed) that also printed every CDT triangle of the first attempt.

- **The torus less the box x ≥ 0.5** (`join::tests::less_box`), r = 0.25, 0.2, 0.15, 0.136, 0.12, 0.1, 0.05, δ 1e9 and 1: all 14 cells mesh closed, with no fold round on either torus face. As stated, the prediction fails.
- **The inequality as stated does not decide the fold; its projection does.** At N = 5, r 0.25, all six rim triangles of the inner face have ρ > R·cos(w/2) (0.7835 > 0.7660, w 80°, third corner at v 150°), and only two fold. Those two have their third corner at the chord's middle azimuth. The other four are 15.2° off it (trace 7b reads why), and ρ·cos φ = 0.756 < 0.766. At N = 8 (c = 0.5, r 0.1 and 0.05) every inner rim triangle has ρ > R·cos(w/2), yet none folds: the third corners sit about 23° off the chords' middles. **ρ·cos φ > R·cos(w/2)** agreed with the fold read on every rim triangle of every traced cell (6/6, 10/10 ×3, 12/12).
- **Moving the box plane does reach it at N = 8.** A sweep over the brick's x ≥ c (17 values from −0.6 to 0.95; r 0.1, 0.05, 0.02):
  - r = 0.1 refuses `FoldedTriangle` on the inner face at c = 0.55, 0.8 and 0.85; r = 0.05 at c = 0.85; r = 0.02 nowhere.
  - At r = 0.1, c = 0.85: raised by `mid_cure` after 18 rounds and 216 points, and the cure's points walk onto both rims (within about 1e-8 by round 18), as at N = 5. All 12 inner rim triangles fold. The first has w 49.4°, φ 1.7°, ρ 0.929 against R·cos(w/2) 0.909.
  - Filed as `a-thin-torus-less-a-box-folds-past-its-rim-chord`. It is not added to `a-shallow-frustum-walks-into-a-fold`: the geometry is shared, but there the walk refuses with no cure, and here the chart arm's cure does not converge.
- **The bored ball's N = 4 join fold (trace 1)**, computed from the logged chart points, not run: the two folded pieces are not on a rim chord. Their side opposite the third corner joins two split feet on the torus's inner equator (v = π, radius 0.95, 45° apart; R·cos(w/2) = 0.878 there). The third corner is at radius 1.00, 67.5° off that side's middle: ρ·cos φ = 0.383. This face's sense is reversed (its outward normal is the chart's −N), so "past the chord" is the axis side, and 0.383 < 0.878 is on it. This is consistent with the projected test with the sense folded in, but it was not checked against the fold read triangle by triangle.

*Shows:* the hypothesis's mechanism holds once φ is in it. A third corner past the rim chord's line, which on a thin torus is a matter of where lattice columns land against rim chord points, folds the face, and the cure walks onto the rim. It is reachable at N = 8, so the N = 5 refusal is this class arriving sooner, not a width a smaller N alone opens. *Does not show:* a bound on which c and r reach it (the sweep is 17 planes), or whether the chart arm would cure it by placing its point off the chord's line.

## The cure of the rim-chord fold is weighed (2026-12-08): `[ev]` PR 8761

The two fold defects this row waits on (`a-shallow-frustum-walks-into-a-fold`, `a-thin-torus-less-a-box-folds-past-its-rim-chord`) were weighed as design fork 11 and are before Ev as PR 8761; the answer is in those rows. It leaves the clause on PR 8752 as it is: the walked cylinder's quarter turn still binds. On the N = 5 torus face two nodes stand past a chord (trace 7b), and whether the face meshes with them taken out is being measured; "5 is expected" waits on that.

- 2026-12-15 — (TESSLANE orchestrator) PR 9299 renamed `snowman::a_cap_thinner_than_delta_encloses_its_volume`, cited above, to `snowman::a_cap_thinner_than_delta_bounds_a_region`. It now asserts `mesh::read_bounds`' verdict on each cell and no share of the body's volume, so the 0.5 bound in the table is gone and the "two volume rows assert what is promised" item above is done for this row.
