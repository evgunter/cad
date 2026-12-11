## Review of PR 8948 at frozen head `2f7c18cc1b` (round 2)

**Verdict: APPROVE-WITH-FIXES.** No counterexample found; the fixes are doc and test-quality items, none blocking soundness.

I was interrupted by the machine crash mid-task. All hosted runs had already been dispatched and I re-read each of them afterwards. The crash wiped my scratch notes, so `file:line` values below for `clearance.rs` are approximate (from the diff hunks).

### Claims

1. **Arm placement — holds** (BY-INSPECTION, sure). `parted_about_loci` is the last `||` operand in both the lower and upper arms of `Bound::pair` (`crates/topo/src/clearance.rs` ~2668–2682), and returns `false` at once unless a carrier `lies_at_a_level`.
2. **Soundness — holds** (sure for cylinder/sphere/torus in unit orthogonal frames; likely elsewhere).
   - DEMONSTRATED by my own fuzz row (run 48754085176): 9000 random cell pairs (cylinder, sphere, torus, plane; nested and free poses; hulls read as chart, box and net). 2732 were parted, spread over all nine hull combinations. The certified gap never exceeded the refined sampled distance; the closest it came was sampled − certified = 1.0000003 × escalate. So the reading certifies up to the true gap less one band, and never past it.
   - BY-INSPECTION: `Core::through` reads a (ρ, t) box, so a straddling or wrapping cell about a circle is sound. A net's far end is at its points only for line and point sites, and a circle goes through the cover. `least_off` is sound for any `n`. Interval rounding is outward throughout. A spindle's `shell_inner` is 0.
3. **Pads — the argument holds** (likely). `sweep_pad_width` (`crates/topo/src/boxes.rs` ~265–306) is derived for event points and vertices certified within ε. `depth_gap` applies it to a face-level read off boundary segments and vertices. The cell reading reads only the lifted carrier, the same footing as the unpadded box-margin and support arms. The one boundary input, a plane part, carries the ε concessions the module docs already disclose for the support arm. DESIGN's band argument (K > 2, decided only on `Positive`) covers it.
4. **Cones — holds**, with one stale name (MINOR 1).
5. **Pins — hold.**
   - New rows green at ε 1e-6 (48748359824) and 1e-12 (48748376405), 14/14 each.
   - The PR's "reading off" mutant predates the merge of 8945's support search, so I re-ran it on the frozen head (48750633302): exactly the three sweep pins go red.
6. **Slow sets, census, counts — hold.**
   - `topo` slow on the frozen head (48749764164) fails the same 8 rows the PR lists.
   - Census passes at 73/20 (48748399376). `recourse_roster` is red with the `sym/scalar.rs: sign_within: band` message, as the PR says.
   - The `nextest.toml` diff adds exactly the two `depth_rows` and the tubewall row.
   - I did not re-run the `sweep` slow set. The `gh` log downloads of the PR's cited runs truncate after about test 4089, so the 26-vs-26 count cannot be confirmed from them. The one row that looked missing on the head, `torus_touch_off_faces::near_misses_answer_by_the_closed_form_distance`, I probed directly (48753716126): red on the head with main's message, consistent with the PR.
7. **Cost — not independently measured.** My topo-slow-plus-subset run took 1080 s.

### Findings

- **MINOR 1** — doc honesty, BY-INSPECTION, sure. `work/embedwalk/coaxial-cone-walls-a-thin-gap-apart-have-no-depth-that-parts-them.md` (new section) cites `level_of`. No such symbol exists; the code has `Surface::lies_at_a_level` and `level_over`.
- **MINOR 2** — spec deviation, BY-INSPECTION, likely. `least_off` (`clearance.rs` ~5520) is a tighter construction of a net's least distance from a line or point, written at the reader. DESIGN `[one-way.places]` says "a tighter construction is written into the arm, never at a reader"; the arm is `Piece::Net` in `crates/geom/src/cover.rs` (~2140). One consequence is that a plane cell read whole (`Hull::Chart`) never gets the raise. The PR discloses that under "Not verified" but schedules no row for it.
- **MINOR 3** — test quality, DEMONSTRATED. `radial_rows::a_polygons_least_distance_from_a_line_is_read_on_its_edge` cannot tell min from max: every corner reads 1 along `n = x`. My mutant `reduce(Interval::max)` (48749817408) leaves it green. Only two existing sweep rows catch it: `self_intersection_proves_injectivity::a_flap_through_a_wall_at_its_rulings_vertex_never_holds` and `…a_flap_through_the_mirrored_rings_wall_never_holds`.
- **NOTE 4** — DEMONSTRATED. Dropping `least_off`'s raise in `range_from` (48749790288) turns nothing red in topo slow or the six sweep files probed. Nothing pins what the raise buys, which matches the PR's own "not measured".
- **NOTE 5** — DEMONSTRATED. `radial_rows` covers chart hulls only. A box read at its midpoint plus a part read at one corner (48749867933) is caught only by three `self_intersection_proves_injectivity` sweep rows (`a_ball_crossing_or_touching_the_lunes_posed_cavity_sphere_reads_violated`, `a_seam_crossing_cylinder_pierced_by_a_face_on_its_edge_never_holds`, `the_bracket_a_hair_short_of_its_bands_crossing_is_embedded_as_built_and_placed`), by no unit row.
- **NOTE 6** — sure. `lies_at_a_level` and `level_over`'s doc (`crates/geom/src/cover/readings.rs` ~132–172) say a spindle sheet lies "at its minor radius about its core circle". The cover's own rule gives it the range [0, r]. Sound, but the name and doc overstate.
- **NOTE 7** — unsure. `boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section` was red on my baseline and two mutants, and absent on the other two. It looks nondeterministic, and it is in the "identical lists" comparison.
- **Foreign comments:** none on the PR.

### Style

Questions exercised: Q1, Q3, Q4, Q5, Q6, Q7. Q2 only by a prose sweep of the added lines, with no blame. Q8 (whole-file read of `clearance.rs`) not done.

- `parted_about_loci`'s `hull` closure re-spells `parted_on_faces`'s, and treats an empty part differently: whole cell here, "parted" there. Sound, but two spellings of one rule. (sure)
- `lies_at_a_level` and `level_over` are two kind matches that must agree by hand. (sure)
- `locus_cover` takes both `hull` and the `points` derived from it, and needs an `unreachable!` to reconcile them. (sure)
- `least_off` is a third reading of "least distance of a planar thing from a line", beside `face_nearest` in `topo/src/cover.rs` and the net's ball in geom. Same class as MINOR 2. (likely)
- `radial_rows::best_support_gap` hand-copies `support_separation`'s directions without 8945's search. Its "no support parts them" premise tests the copy, not production. (likely)
- The rows' soundness edge resolves only overestimates above about half a band. (sure)
- "No memo of a cell's level cover" is disclosed but unscheduled. (sure)
- `least_off` is O(n²) in hull points per site per pair. Fine for nets seen so far; a large spline net against a cylinder would pay. (unsure)

### Rubric (1–5)

- **Idiom/structure: 3.** Clean arm, but the reader-side tightening and duplicated closures.
- **Test quality: 3.** Pins and mutants are real, but the `least_off` row is weak and box/part/net hulls are unpinned at the unit.
- **Doc/comment honesty: 4.** Candid PR body; the stale `level_of` and the spindle wording.

### Runs

All on scratch branches `embedwalk/review-8948-r2-*`, now deleted.

| Run | What | Result |
|---|---|---|
| 48748359824 | new rows, ε 1e-6 | green, 14/14 |
| 48748376405 | new rows, ε 1e-12 | green, 14/14 |
| 48748399376 | geom-core census and roster | census green; roster red as on main |
| 48749764164 | baseline: topo slow + six sweep files | 8 red, the PR's list |
| 48749790288 | mutant: raise dropped | nothing new red |
| 48749817408 | mutant: `least_off` max | 2 sweep rows red |
| 48749867933 | mutant: box midpoint, part one corner | 3 sweep rows red |
| 48750633302 | mutant: reading off | the 3 pins red |
| 48753716126 | `near_misses` and `offer_rows` on the head | both red, as on main |
| 48752593522 | fuzz row, first attempt | my compile error |
| 48754085176 | fuzz row | no violation in 9000 trials |

### Not verified

- Spindle carriers, non-unit or placed (`ReadThrough`) frames, spline (NURBS) partners and capped sphere cells in the fuzz row.
- The whole `sweep` slow set and the cost figures.
- The gate branch (`embedgate/gate`).
- `git blame` on comments, and a whole-file read.

### Cleanup

My clone at `/home/evan/.local/share/cad-work/review-8948-r2/cad` never finished (slow, then the crash), so I worked through the GitHub API. `local-scripts/clean-lanes.sh` refuses the broken partial clone ("ambiguous argument 'HEAD'"), so the directory is still there. It holds no work of mine and can be removed by hand.
