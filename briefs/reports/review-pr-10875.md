# Review: PR 10875 at frozen head a63c9823f8 (base 15dcfae8ff)

**Verdict: NOT-MERGEABLE-AS-IS.** The design holds and I found no wrong answer that the change introduces. Two checks are red on lines this PR wrote (findings 1 and 2), and both fixes are small.

My rows are pushed on `scalar/review-place-p`, commit edc54e00d5, one commit on the frozen head. It holds the fix for finding 1 and two new rows. The PR's live head was 7d0e6e64f1 when I looked; I did not review it, so either red may already be fixed there.

## Findings

**1. MAJOR, DEMONSTRATED, sure. The PR's own new row fails.** `crates/geom/src/curves/on_carrier/rows.rs:1213`, `at_a_dual_a_chosen_parameters_gap_carries_its_derivative`, panics while building its fixture: `fixture_at(Stated(DualInterval::from_f64))` reaches `geom-core/src/linalg/rigid_motion.rs:2103`, which carries no frame into a dual interval. Reproduce: `cargo nextest run -p geom --tests --profile ci` (852 run, 851 passed, 1 failed). On my branch the circle is built directly at `DualInterval` and the row passes.

**2. MAJOR, DEMONSTRATED, sure. Clippy is red.** `clippy::type_complexity` at `crates/topo/src/pcurves_rings.rs:922`: the return type of `arms` became `Result<(InfSpeed<T::Value>, InfSpeed<T::Value>), Option<Indeterminate>>`. Reproduce: `cargo clippy -p geom -p geom-brep -p topo --all-targets --all-features -- -D warnings`. With that one lint allowed, the rest of the command passes.

**3. MINOR, DEMONSTRATED, sure. A decision does move at a dual, and the body says none does.** It moves for the better. `Round::lowest_on` (`crates/topo/src/link.rs:4986`) at `Dual64`, for a segment sliding along itself exactly through a ball's centre: the base refuses `AtTheAxis` in 2000 of 2000 cases, the head answers all 2000 with rate 0, which is right.
- With arbitrary floats (true rate 0), the base's |rate| has median 0.78 and maximum 1.0. The head's maximum is 5.8e-16.
- So the base was returning wrong rates here, which the body does not say either.
- The reader is `editor-core/src/eval/measure.rs:1361` (the `AXIS_EDGE` refusal).
- My row `a_segment_sliding_through_a_balls_centre_keeps_its_least` (`topo/src/link/round_rows.rs`) pins it.

**4. MINOR, DEMONSTRATED, sure. `at_a_point` admits a dual, and the gap's rate there depends on the choice.** `crates/geom/src/curves/on_carrier.rs:1831` is `fn at_a_point<T: Decide>`.
- At `DualInterval`, for a point on the axis moving *across* it, the gap's rate is −0.737, −0.136, +0.590 and +0.581 for chosen parameters 0.4, 1.4, 2.4 and 3.9.
- Along the axis the rate is 0.6 at every choice, which is right, and that is the only motion the PR's row tries.
- The row's doc (`rows.rs:1207`) says the gap "carries the whole derivative, the choice's zero tangent costing it nothing". That is false across the axis, where the distance has no derivative.
- The base does the same, so this is no regression. The gap readers I traced decide only on its value.
- My row `at_a_dual_a_chosen_parameters_rate_across_the_axis_is_the_choices` records it.

**5. MINOR, DEMONSTRATED, sure. Several guarantees have no behavioural row.** Each of these mutants left the tests green:
- curve `ders_beside_at` minting two unknowns (`geom/src/places.rs:233`): neither the tests nor the gate can see it;
- `at_a_point`, `row_cut`, `window_half` and `witness_place` put back to `from_computed`: no test goes red, but the `from-computed-sites.sh` gate catches all four (UNMARKED and PLACE);
- the frozen root put back in `Round::lowest_on`: the row that the body cites, `a_rounds_least_carries_its_total_derivative`, stays green. Of the PR's rows, only the source-text row `the_link_decides_only_through_its_doors` goes red. My new row goes red too.

**6. MINOR, BY-INSPECTION, sure. Docs that this PR made false.**
- `geom/src/projection_policy.rs:39-46` still says that every parameter (sample, iterate, step) enters through `Real::from_computed` as an unknown, and that the bound is the sole `T: Bounds`.
- `geom/src/places.rs:128` cites `the_step_to_a_place_is_this_files_own`; the PR renamed that row to `the_steps_to_a_place_are_this_files_own`.

**7. NOTE, BY-INSPECTION, sure. The PR body lags the frozen head.** It says that `at_a_point` has no dual row (it has one, the red one), and that the `f64` comparison is running. Finding 3 also belongs under "What moves".

**8. NOTE, BY-INSPECTION, likely. The body's last table column claims more than the sites do.** Its heading says that the decision is the same wherever the place had been. The sites support "never the opposite answer": another seed can cost a foot, another window can leave a point unread, another witness can miss, and the bound on a row's pieces depends on the cuts.

**9. NOTE, DEMONSTRATED, sure. `doc-gate.sh` is red on `topo`, and not from this PR.** It is a redundant explicit link at `crates/topo/src/chart_region.rs:458`, already in the merge base and still on `origin/main` when I last fetched. The gate stops there, so it has not passed `topo`'s docs with this PR's changes in them.

## Claims

1. **A place is a place, a found number is found: held.** By inspection I followed each removed mark to its callers. The one chosen number that can leave is `OnCarrier::On`'s parameter, only where the radius is within the band; the body says so.
2. **The reader decides the same wherever the place had been: falsified as worded.** "Never the opposite answer" holds at every site by inspection; I did not construct two places that decide differently. See finding 8.
3. **The value channel hands out only a selection: held**, by inspection. `dihedral_side` does also return a margin, which the body discloses. `dihedral_side` has no production caller (only docs and tests), so I could not exercise its spline-foot arm at a dual through a real path.
4. **No dual reaches the private steps: falsified for `at_a_point`** (finding 4). Held for `at_sample`, `row_cut`, `window_half` and `witness_place`.
5. **`f64` unmoved to the bit: held where I compared it.** Identical digests, base and head, at `f64` and `Interval` on my own random inputs: curve `project` and `project_seed` (400 curves × 5 points), surface (250 × 4), and `Round::lowest_on` (20000 at `f64`, 40000 at `Interval`). For `dihedral_side`, the ring reader, the witness and the certify sites I have only the green suites.
6. **`Sym`: no false identity found.** `from_place` is not the door for constants: it reads as a number and stays an unknown to the identity test, so a place chosen from a moving value is not taken for a constant. Seeds at `Sym<Interval>` match the base (180), and `Round::lowest_on` through the centre gives `AtTheAxis` on both trees. I did not list which identities newly prove.
7. **At a dual: held for `Round::lowest_on`, with finding 4 for `at_a_point`.** Against central differences at two steps, the largest error is 2.2e-6 in general, 1.3e-7 at 1e-3 off the axis, 6.4e-7 at 1e-6 off, and about 8.7e-4 at 1e-9 off (rounding; the base is the same). `glued_pair_overlap`'s compile-fail doctest passes, as do all of `geom`'s doctests. For `dihedral_side` and the ring reader I rely on the PR's rows, which pass.
8. **`project_seed`'s bound: held.** The width comes from commit 40befd487b (PR 886), whose body reads as a lane's. PRs 886 and 867 have no comments. I found no ratification, so the narrowing may land.
9. **Marks and rows agree: held.** Marks go from 24 to 8: three stay as "no place", each naming an open row and its reader, and five wait for other PRs.
10. **The rows would have caught it: falsified for six sites** (finding 5; the gate covers four of them). Held for `at_sample`: its mutant turns `the_seed_sweep_mints_no_unknown` and `the_newton_jets_mint_their_unknowns_and_the_sweep_none` red. I did not mutate the ring reader's or `dihedral_side`'s move to the value channel, nor the Newton sites back to their old lines.

## Style

Questions exercised: Q1 to Q8. The first two matter most.

- **Q1, sure. One private step, written many times.** `at_sample` (`geom/src/places.rs:151`), `row_cut` (`geom-brep/src/certify.rs:1004`), `window_half` (`topo/src/pcurves_rings.rs:740`), `witness_place` (`topo/src/chart_region.rs:2395`) and the older `anchor_step` (`geom-brep/src/extent.rs:210`) are near-identical one-line wrappers. There are also three functions called `at_place` (`geom/src/places.rs:139`, `geom-brep/src/dihedral_side.rs:451`, `topo/src/ring_path/spline_wall.rs:70`). The gate's list has to name each by hand. This PR adds four to the class.
- **Q3, sure. The new `at_a_point` row leaves out the failing case.** It moves the point only along the axis, the one direction in which the choice does not matter, and then states the general rule (`curves/on_carrier/rows.rs:1207`).
- **Q3, likely. Source-text rows stand in for behaviour.** The frozen root, and the `at_place` declarations (`dihedral_side.rs:1313`, `spline_wall_rows.rs:633`), are held by matching source lines. They go red on a rename and say nothing about a rate.
- **Q4, sure. Prose that relied on the old door**: finding 6.
- **Q2, likely. `at_a_point`'s doc is an argument where its neighbours have a bound.** The other new steps exclude a dual by type. This one spends a paragraph on why the choice does no harm, and is silent on the rate (`on_carrier.rs:1821-1830`).
- **Q5, sure. "Meant to move nothing … no decision at any scalar"** in the body does not match finding 3.
- **Q6, likely. The `project_seed` row file says that nothing is left, while its status stays open.** The body discloses it, and the implementer brief keeps lanes from changing status, so someone has to close it.
- **Q7, unsure. `arms` returns a tuple inside a `Result` whose error is an `Option`.** Clippy objects to its size. I found it hard to read before the change too.
- **Q8, sure. Two doc layout slips.** `interior_witness`'s new bound sentence runs on from the paragraph about centroids with no blank line (`chart_region.rs:2336-2338`), so it reads as part of that argument. `at_place`'s doc in `dihedral_side.rs` has one overlong unwrapped line.

## What I executed

Fast suites at the frozen head (`nextest --tests --profile ci`):

| Crate | Passed | Failed |
|---|---|---|
| `topo` | 6533 | 0 |
| `geom` | 851 | 1 (finding 1) |
| `geom-brep` | 4011 | 0 |
| `sweep` | 3095 | 0 |
| `editor-core` | 3595 | 2, also red on the base |

- **The two `editor-core` failures** are `the_certifying_filter_moves_the_witness_key_and_the_move_is_goldened` and `a_wide_leaf_keeps_the_witness_record_past_the_pairs_its_boxes_let_through`. Both are filed under `work/green/` and `work/boxfinish/`.
- **`editor-core` slow rows** (revalue, tilted cut, parity): 26 run, 20 passed, 6 failed. The same six fail on the base, and the values their failures print are the same on both trees, so this PR did not cause them.
- **For the tracker:** five of those six are filed in `work/green/main-red-three-tilted-cut-rows-and-two-revalue-rows-moved-on-12-24.md`. `revalue_cut_cylinder` (3118 compared, 3114 pinned) is not on that row. Two of its readings also differ from what I read on both trees: `boss_union` (3032, 2205), filed as (3014, 2205), and `plate_param` (4493, 5425), filed as (4471, 5425).
- **Slow rows elsewhere:** source-text rows over `geom`, `geom-core`, `geom-brep` and `topo`, 18 of 18 passed. Rows of the touched `geom` and `topo` modules, 109 of 110 (the one is finding 1).
- **Gates:** `from-computed-sites.sh` OK, `work.py lint` OK, clippy red (finding 2), `doc-gate.sh` red (finding 9).
- **Probes** on base and head: claims 5 to 7 and findings 3 and 4.
- **Mutants:** the seven in finding 5 and claim 10. An eighth, a third unknown in the surface jet, did not compile, so it says nothing.
- **My branch, unmutated:** `geom` 853 passed; `topo --lib` 5389 passed.

**Not run:** `run-gates.sh` as a whole, the full slow suites, crates outside the five above, hosted CI.

## Deviations

- **Disclosed: `project_seed` narrowed to `CertifiedBounds`.** Better than the old width. A dual keeps a way in through `value_view()`, which a doctest shows.
- **Disclosed: `Round::lowest_on` keeps its root in `T` instead of making it a place.** Better: the base's rates were wrong (finding 3).
- **Disclosed: three marks stay as no place.** Sound, and each has an open row.
- **Silent: the verdict change in finding 3.** Better than the brief; it owes a line in the body.
- **Silent: `at_a_point` is open to a dual.** Not a regression, but it misses the brief's claim 4, so it owes a narrower bound or a tracker row.
