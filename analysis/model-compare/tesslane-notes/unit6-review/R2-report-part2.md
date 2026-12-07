PR 8613 review, Part 2/2.

**Spec deviations**
- Reported: on_their_rows, outside the item. It is justified for the ε 1e-6 half cap, and its account is corrected in m5. Unminted witnesses mint first. Frames are not rendered.
- SILENT: M1. The chart table states the pole guard only by pointing at trimmed (S3). The walk's apex decision is a second read (S1).

**Rubric**
- Idiom and structure: 3. Clean retirement, but the dispatch is five types (`Lane`, `Route`, `Routed`, `FaceRoute`, `Routes`) for a two-way choice, plus a one-line `read_domain` wrapper. An `unreachable!` rests on two reads agreeing.
- Test quality: 3. The floor and the zero-speed guard are pinned; the walk/lattice choice is pinned by counts. on_their_rows has no default-ε row, the census threshold lost its row, and no row looks at a coarse δ on a boolean-cut hemisphere.
- Doc and comment honesty: 3. The main docs are rewritten well, but stale prose remains (S4, S5, m3) and the PR body's census claims overreach (M1, m1, m5).

## Style
- S1 (Q1) trimmed.rs:453-497 against :2589 and :3820-3840: `walkable` decides the apex again through `topo::readback::vertex_point` plus `at_a_pole`, after `face_polygon` has already computed `singular` through the chord-end positions plus `is_singular`. `walk_face` then `unreachable!`s if the two disagree, and its comment argues they are one function. `singular` is in hand at the call (:626). `straight_rows` (by EdgeKey) and `walkable`'s per-row `straight_row` loop are likewise two passes over one classification. A second statement minted by a unit that removes them. sure
- S2 (Q1) "trimmed lane" 55× against "chart lane" 44× in crates/mesh/src and the README, plus `Lane::Trimmed` and `mod trimmed`. Two names for the one lane, including in new text (types.rs:523 refusal text; the gate subject "the trimmed lane call"). sure
- S3 (Q5) chart_table.rs module doc lists "the pole guard" among what the table states once, but it lives in `trimmed::repeat_columns`. The floor's predicate (`on_one_meridian`, trimmed.rs:530) also lives outside the table and is passed in as a bool. likely
- S4 (Q4) sizing.rs:727-729 says "the chord pass sizes an edge before any face's walk has established its window". This unit makes the route read every domain before the chord pass, so the premise the φ-window argument cites has changed. likely
- S5 (Q4, the disclosed blind spot) prose that still describes the retired walk in present tense: mesh8r1_probes.rs:1-9 ("that body no longer reaches the walk… the branch door refuses it"; no door is asked now); mesh7r1_probes.rs:10-20; r2_mesh7_probes.rs:17; placed_balls.rs:1-4 ("`mesh::walk`'s band columns"); all.rs:215. Class: look in every tests/*probes*.rs header. sure
- S6 (Q5) `walkable`'s doc (trimmed.rs:448-450) says a face whose sides pass through the apex onto the other nappe takes the lattice. With no apex vertex the code walks it (2 runs, apexes 0), unguarded by `singular_row_shape`. It holds only through finish's `ChartSingularityNotAVertex`, which the doc does not cite. unsure
- S7 (Q3) the_one_face_ball.rs:199-208 still says the ball face beside the slit "meshes as the sphere cut by the slit". The row that measured that (curved::tests::the_ball_face_beside_a_slit_meshes_as_the_whole_sphere, which checked volume) retired, and `tessellate` now refuses the body at the slit face, so nothing observes it. likely
- S8 (Q7) tessellate.rs:298-304: `read_domain` is a doc-carrying one-line forward to `trimmed::face_domain`. likely
- S9 (Q5) topo props.rs:6368 now says "Public for the consumers across the crate boundary that hand a loop to geom_brep::props' doors". The only such consumers left are tests, and the filed stranded-API item does not list `loop_edges`. likely
- S10 (Q5) lib.rs: `pub mod walk` exports nothing public. Possibly pre-existing. unsure
- S11 (Q6) the census's `final` commit id differs between the README and the PR body; the data is deleted before merge, so the evidence has no stable reference. likely
- S12 nextest.toml:213 still records 6.23 s for `the_whole_frustum…`, which now runs in 0.6 s. Possibly not the unit's line. unsure
- Class note for M1: every `ceil_count(window, step)` over a window read off stored rows (chart_table.rs:466, :479; trimmed.rs:661) ceils rounding dust. Sweep them together.
- Questions exercised: Q1, Q2 (grep-level), Q3, Q4, Q5, Q6, Q7. Q8 only partly: trimmed.rs lines 1-140, 440-850, 1270-1300, 2470-2790 and 3790-3890 read; not end to end.

**Executed:**
- Builds of the merge-base a567e859fd and the head, release.
- A 1,014-row differential probe (revolves and booleans, δ 3…1e-3) on both, and a hemisphere diagnostic on both.
- Python re-check of the ceil.
- compare.py run, plus my own one-sided-row join over base-mesh/final-mesh.
- Mutants (env-gated, reverted): on_their_rows off, the floor off and the zero-speed guard off, over the full mesh suite and over sweep football plus step-import poleguard at ε default, 1e-6 and 1e-12.
- mesh7r1 tiers via its own row.
- Timing, ×2 per side.
- CI annotations via gh api.

**Read only:** the diff of src, README, gates, pncad-py, and the tests named above. Not run: admesh, the tour, the full sweep suite, any render.

The worktree is removed and the checkout is clean. I glimpsed no other review's work. Unattached probe source available on request (I deleted the scratch copy from the checkout; the original is at /tmp/claude-0/s/589026795789/scratchpad/zz_review_probe.rs).
