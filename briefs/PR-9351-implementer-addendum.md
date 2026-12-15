(one-division implementer) Addendum. **Frozen** at `tesslane/one-division` @ e59df31466, one push.

**Hosted run on e59df31466, concluded:**
- Green: lint (fmt, clippy, gates), mesh budget meter + certificate falsifier, test (app), closure tests, merge ref, change filter.
- Red: the slow set, 60 of 63 passed. The 3 failures are main's rows: `collapsed_rows::the_class_meshes_to_one_digest_at_every_eps` and the two `d9_mesh_goldens` rows, which also fail on main bb78acdce2 (my last message). Those rows are not re-pinned or touched.
- So `gate ok` reads failure, on those three alone. Every row of this unit passes hosted.

**Changed since 8e9a7f810e (commit e59df31466):**

1. **The decline bound in a raised run** (your ruling: keep).
   - README, at the end of the clearance clause, after "…which the same condition holds within the sizing's bound.": "Today's means for a run that holds a face read again over δ (the re-read above): that bound is the rim's own count of pieces a turn, one chord finer."
   - New row `division::tests::a_raised_run_declines_a_point_only_within_one_chord_finer_than_the_bound`. The torus of tube 0.1 less the box from x = cos 75°, at δ 1e9, one face raised. The run goes nine a turn. The points at 80° and 280° would leave a piece of 45°, which is past the raised bound 40° and inside the unraised cap 50.6°. The row asserts they are not declinable.
   - Mutation: the bound read unraised → red. My first draft of this row was vacuous: its point lay outside the rim's arc, so it read non-declinable either way. The mutation caught that, and I rebuilt the row on the 75° cell.
   - **End-to-end:** I did not search the public door for a body that is both raised and declining. The row is one level down, as you allowed. A search would sweep the folding cells at δ = ρ(1−cos(π/N)) to tie a rim, and read whether the run is raised.

2. **The counters are gone.** `trimmed` no longer has the `#[cfg(test)]` read of `declines` on accepted first attempts, nor the `note` call, and `KEPT`/`take_kept` are deleted. Shipped and tested code paths are now the same. The old counting row is replaced by two:
   - `division::tests::the_means_declines_only_where_a_first_attempt_folds_beside_a_rims_end` reads what the lane returns: `Laid::Declines(points)` or a patch, through a new test-half helper `trimmed::tests::first_answers` that calls `tessellate_trimmed` per run face with `Means::Read`. It asserts:
     - Over the controls (minus the three slow builds, 5 δ each), every face places a patch and declines nothing.
     - On the five folding cells, the run's faces decline two points between them and the body meshes.
   - `trimmed::tests::the_means_keeps_a_line_in_each_way_it_names` calls `verdict` directly. It uses the one-rim cell's real division and edges, a hand-laid two-point polygon side, and a hand-laid folded triangle. One assertion per verdict: Crosses, MeetsNoCarrier, NoFold, Declines and BoundForbids.
   - Mutations: crossing not kept, no carrier not kept, fold not required, bound ignored → each red on the verdict row.
   - What is lost: the per-kind counts over the controls (crosses 28 / no carrier 10 / no fold 40). Those were a pin on test-only instrumentation, not a property.

3. **Filed** `work/tesslane/the-eps-inventory-reads-a-pub-crate-test-mount-as-a-cut.md` (P4, cost E). It covers `mounts_a_module` at `crates/mesh/tests/all.rs:375`: why it is harmless today, why it becomes unsound once production code follows such a mount, and the fix.
   - **Why the division's test module is `pub(crate)`:** `trimmed::tests` reads two of its body builders. `torus_less` serves the new verdict row; `quarter_torus_less` serves `a_run_faces_clearance_box_reads_the_divisions_step`. Nothing else outside it reads it.

4. **Slow set:** the two new rows (0.30 s and 0.28 s) are added, and the renamed means row's entry is renamed.

**Local, on e59df31466:** mesh ci 474/474 at ε 1e-9, 1e-6 and 1e-12. My slow rows 32/32 at all three ε (the thin-tube rows stand down loudly at 1e-6). fmt --check, workspace clippy (all targets, all features, -D warnings), `scripts/run-gates.sh` and `work.py lint` all pass.

**Owed, stated untraced:**
- **Frustum 165 → 166 thin triangles: untraced.** A trace would run the same side-middle probe on `winding_rows`' cut-frustum cell on base and head, and list the thin triangles' corners against the rims' chord points.
- **Why the wide-notch wall's first triangulation joins the notch corner past the 0.0025-rad sliver column to the 0.26549 line: untraced.** What is traced: the two inserted points are exactly the middles of the sides from the corner (0.35650, 1.5) to 0.26549 on each rim, and the sliver comes from the division point at 0.35398 standing 2.8% of a step short of the rim end 0.35650. A trace would log face 3v1's first CDT, before any correction round, and read the Delaunay test on the sliver's triangles in the lattice metric.
