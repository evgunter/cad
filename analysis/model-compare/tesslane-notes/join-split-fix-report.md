(join-split implementer) **Fix pass pushed in one push. Head `c58b8f5294`** on `tesslane/join-split`, after main's merge (`348874ac21`). The corrected PR body follows in my next message. I did not edit the PR.

**The fold cure did not change in this pass** (for PR 7615, measured on `4922edde4a`):
- Its fold read moved to one spelling, `validate::wound_against` at `validate::centroid`. The reading is the same: a zero dot or a NaN is a fold.
- The final head against `24ee9a28fb` over all of `mesh` moved only the split's own rows. `d9_mesh_goldens`, `collapsed_rows`, the needle funnel and the ringed tube are unchanged.
- Main's merge did bring the rowless cylinder arm. On a cylinder the trimmed lane now lays no row and refines on its certificate. The fold cure merges over it unchanged: a fold there gets a point inside it.

**Your ruling, A to F:**
- **A, the foot**: built (`037e0e8482`).
  - `join::point_at` takes the foot of the straight midpoint, read back to the chart in closed form on the copy nearest the chart midpoint. It reads no ε and not `chart_point`'s band.
  - A spindle sheet, a spline face, and a midpoint with no single foot keep the chart midpoint, said at the site.
  - The development is gone. Item 23 is now the copy's range, stated at `point_at`: a side spans under a turn in each angle, and a cone face's side lies on one nappe.
- **B, the pair trigger**: in `join::census`, worded at the site as you gave it. It reads shared ids and the corners of the patches' triangles. The centroid point did not land.
- **C, rows**: in `sweep`, `snowman::a_cap_thinner_than_delta_encloses_its_volume`:
  - 30 cells, volume within the body's and above half of it.
  - The foot's three witnesses. The time-boxed search found them in 704 cells: three-face caps near the pole refuse `FoldedTriangle` at the chart midpoint and mesh at the foot. The row reds under the chart midpoint at all three ε.
  - The three-face cap at its measured 0.238.
  - Mutants: the pair trigger off → red; the foot → chart midpoint → red.
- **C, `snowman.rs`' shared-ear comment**: made true.
- **C, the bored ball**: cut pins 13/20/17 → 15/25/21. The shell row is item 7.
- **D, words**: `join.rs`' module doc; the unit file's "What is built" 1–2, "Why a point…" (what the split is for, no volume promised, why the foot) and "What the measurements did not cover" (the cap class, the three-face cap, the centroid count). The filed folding-pieces row is amended with the foot's table. `crates/mesh/README.md` is untouched.
- **F**: main merged, and the list below ran on the pushed tree.
- **Under the chart-midpoint mutant**:
  - Whole `mesh`: only `join::tests::a_side_splits_at_the_foot…` and the every-ε digest red. No outcome or count moves.
  - Whole `sweep` meshing modules: points move in 10 rows, no outcome, count or pin changes.

**The fix list:**
1. Measured, ruled and built as A–D.
2. Gates: held since `df2ffe3e75`. The five `unwrap`s: since `608b62b269`.
   - The gate fix's arithmetic was then replaced by A.
   - After A, against `24ee9a28fb` over whole `mesh`: only the split's rows move (the bored ball's cuts and every-ε digest, the slivers, the shell). `d9_mesh_goldens` and the ε digests are unmoved; the cone rows pass.
3. Rows through `split` (`37673f35a2`), using a test-only forced census and a pieces-read counter:
   - `join::tests::every_lane_reads_the_pieces_of_its_split`: the walk and the rectangle lane on the bored ball, the trimmed cylinder, sphere and torus arms, and a memo hit.
   - `…a_side_from_a_cones_apex_splits_on_the_rectangle_lane`.
   - `…a_split_piece_that_folds_refuses_its_face`: a torus face whose foot piece turns over.
   - "Pieces unread" reds all three. "Fold off" reds the fold row.
   - `held`'s own row is renamed `held_reads_a_piece_on_its_certificate_and_its_fold` and documented as the unit row it is.
   - Not covered: no trimmed-cone body built in a lib test (the cone less a box refused at the boolean). The cone's pieces are read through `split` in `reach_probes`' cone sliver rows.
4. Apex ends compare as one end. The row splits apex sides on the rectangle lane, and comparing by bits alone reds it (panics). The filed row is amended. No `unreachable!` is left asserting what the code does not establish.
5. Argued at `join::census`: a patch uses a side at most twice (once each side inside; once per traversal on its boundary, at most two traversals). A third use is a lane's own bug, and the panic is `[failure.taxonomy]`'s kind. `tessellate::joined`'s doc and `lib.rs` are reworded.
6. Every analytic face's pieces are fold-read, and the `folds` flag is gone. A spline face's pieces have no closed-form outward normal, so they get their certificate alone, said at the site. The plane gets its own line at the site.
7. The shell row reads volume against `mass_properties` on 84 cells: both signs, unsplit and seam-split, as built and in two placements, at three ε. Measured 0.523 to 0.897; the margin is 0.45.
8. The moved list against `dd8e70198d` is in the body: 14 `mesh` rows, the `bisector_nodes` rows, the snowman cap, `spheres_crossing` and the tilted pair.
9. The class sweep is fixed; pattern and hit list are in the body.
   - The four `reach_probes` rows are renamed to what they pin, with their `.config/nextest.toml` lines.
   - The open needle-funnel item's title is fixed.
10. The body is corrected; it is in my next message.
11. The foot table at `point_at` and `MAX_FOLD_ROUNDS`' bound are both marked "measured, not guarded" and say where the table lives.
12. The lens row reads `check_mesh`, one split point a face at one position, and 4 + 4 triangles.
13. Mesh-id order is said at the census's sort.
14. `tess-lint` is clean against the baseline. Against the merge-base's own sweep, no tour face moves (1,677 faces). The 58 baseline differences are main's drift.
15. Two runs of one tree paired every key (0 unpaired over 3,617). The 52 unpaired keys did not recur here, so there is nothing to file.
16. In the body.
17. One spelling each: `walk::edge_key`, `join::overused`, `join::shared_sides` (memo's two walks are now `Placement::corners`), and `validate::wound_against`/`centroid` across the walk, the emit pass and the split. The development is gone.
18. One home: `sweep::test_support::rod_sliver`, which both crates already dev-depend on.
19. Fixed: the `usize::MAX` sentinel, the `unwrap_or` default, and an out-of-range `unstore` (now `unreachable!`). `Book::push` notes as it pushes.
20. `Wound` now lives in `tessellate.rs` beside `PatchVertex`. How a face splits has one data source, its notes; the rest is the face read from the body.
21. Kept: one scan of the patch per side, with a line at the site saying why. `place` moves a lane patch's notes and copies a memo hit's.
22. Covered by D.
23. Covered under A.

**At the merge, one thing beyond the list:**
- Main's new `lift_probes::a_ring_that_is_one_vertex_bounds_no_area` pinned `EmptyLoop`.
- That refusal came from `trimmed::faces_across`, which this PR retires. Plain `tessellate` then meshed the wall (closed), while `tessellate_with` refused in the memo key's walk: the two doors disagreed.
- Fix: the key reads past a lone-vertex ring as the lanes do. The row asserts the wall meshes to the same bytes through both doors at three δ.
- The owning item (`mesh-walk-refuses-a-face-holding-a-lone-ring`) has a dated line. If you would rather that wait for its own unit, say so.

**What ran on `c58b8f5294`**, locally:
- Green:
  - fmt (workspace and benches), `work.py lint`, `run-gates.sh`
  - workspace clippy `--all-features` (viewer excluded) and the doc gate
  - budget clippy and the budget suite; `pncad-py` clippy `--features python`
  - `mesh` with the slow set: 575/575 at three ε
  - `editor-core`'s pick rows
  - the three tools roots
  - the tour and wild demos (fmt, clippy, the `ci-tour` suite)
- Red, all main's, none in a file this diff touches:
  - `sweep`'s meshing modules 937/938: `bisector_nodes::the_near_node_poses_at_the_witness_band`.
  - The viewer's slow rows 12/13: `display_budget::no_delta_renders_as_a_number_a_delta_cannot_be`. It reds with and without the seed, arrived with main's merge (main changed that test file), and the pre-merge head passed all 13.
  - `pncad-py` lib: `prose_census::…every_site_this_census_cannot_decide…`, on two sites of `topo/src/boolean/mod.rs`.

Two tree notes:
- The tour build rewrites `demos/{tour,wild}/Cargo.lock` by one line on main's tree. I reverted that and did not commit it.
- The worker restarted once mid-list and the disk filled once. I resumed and re-ran every step that preceded the last commit.
