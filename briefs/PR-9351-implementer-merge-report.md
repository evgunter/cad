(one-division implementer) **Frozen** at `tesslane/one-division` @ 8e9a7f810e, pushed 12:43Z. Hosted: merge ref green; CI and closure are running (I did not wait for them). The report at 51aaec6f85 stands apart from what is below.

**ONE RULING NEEDED (a rule the approved text does not give).** A division point is declinable when the piece left on each rim taking it stays "within the sizing's bound". In a raised run I read that bound one chord finer: 2π/(ceil(2π/step_ρ)+1) instead of step_ρ. Otherwise a decline in the second reading can restore the very piece the re-read was asked to shrink. This is my composition of the clearance sentence with the re-read sentence. It is in the code, not in the README, and no row pins it (no suite body is both raised and declines). Say keep it (I then add a README clause and a row) or drop it (a raised run declines against the unraised bound; two lines of code).

**Merge.** Commit 97eb0e5d27 merges c717fb3e60; 8e9a7f810e follows.
- `nextest.toml`: kept both sides.
- `chords.rs`: kept my `compute_chords(…, scheduled, declined)` shape, with main's `raised` threaded through it into `division::Run` and into `chains`, where main's n+1 stays as written.
- `lens_rows.rs`: my tuple form, plus main's argument.
- `tessellate.rs`: kept my two passes. Main's `raised` goes into `chains` and both `compute_chords`. Main's `over.extend` now reads `Answer::Placed(Err(CertificateExceeded{bound not NaN}))` after pass 2, i.e. on the meshing that stands.
- `trimmed.rs`: three test call sites take my `witness_chords`, which now forwards an empty set to a new `witness_chords_raised`.
- Followed main's move of `cert::rounding_allowance` to `validate::rounding_allowance`.
- Main's re-pins (route_rows, d9, all.rs inventory) merged clean. None of mine needed re-taking: every one passes on the merged tree.

**Reconciliation.**
- *Chosen.* A run is raised when any member face, or any face holding one of its rims (a planar cap, a walked cone), is in `raised`.
  - New `division::settle` runs the count from `asked` through the floor clause and the repeat_columns guard to n, as before. A raised run then settles again from n+1, with the floors re-read from scratch.
  - Every face and rim of the run reads that one division, so a rim's chord points stay exactly its run's lines.
  - Non-rim edges keep main's n+1 in `chains`. A rim's chain there is overwritten by the division, as every rim's always is.
  - Main's argument carries over: every piece is ≤ 2π/(n+1), so it sags ≤ (n/(n+1))² of what tied.
- *Rejected.*
  - (a) Main's n+1 on a rim alone: its points fall between its run's lines, which is the fold.
  - (b) Raising only the raised face's reading: the run would read two divisions.
  - (c) +1 on `asked` before the guard: a guard-raised n can already be ≥ asked+1, so the reading would come out no finer.
  - (d) Doubling: more than the tie needs.
- *Not derived.* `chains`' short-loop floor reads counts that include a raised rim's own n+1. A floor only adds points where it exceeds what the division gives. Not measured.

**Order and termination.** `tessellate_impl` → `read_once(∅)` = pass 1 (Means::Read) → declines → pass 2 (Means::Unread, touched faces only). The faces over δ on the meshing that stands are raised, then `read_once(raised)` runs the same two passes.
- Bounds: ≤ 2 readings, ≤ 2 meshings of a face per reading (pass 2 cannot decline), the lens fixpoint ≤ MAX_LENS_ROUNDS, and `settle` ≤ 2 per run. So a face is laid at most 4 times; nothing loops.
- Declines do not carry over: the second reading's division points are new, and its pass 1 reads them afresh.

**Memo key.** A raised face's inputs change only through `EdgeInputs.chord_params` and `DivisionInputs` (step, lines, carried), both already in the key. A raised run's faces miss; a face in no raised run hits. No field added; no lane reads `raised`.

**README.** In the "step is a first guess" bullet, the only change is the parenthesis: "Today that is also one chord more on each curved edge of every face read over δ (on a rim of a run, the run's turn divided into one step more, for all its faces and rims together), all such faces in one pass, and one reading more; …".

**New row.** `division::tests::a_raised_faces_run_is_divided_one_step_finer_on_every_face_and_rim` covers the one-rim and two-rim cells at δ 0.1, each member raised in turn. It asserts:
- the count rises by exactly one;
- every face of the run has one step and one set of line bits;
- every rim's chord count is its carried lines + 2.

Both mutations make it red: the division ignoring `raised`, and a raised face's rim keeping its chain's own n+1 points. It takes 0.46 s, so it is in the slow set.

**ε inventory: corrects my 51aaec6f85 report.** There I had re-spelled the helper's ε read (a band's zero) so the carrier column would not see it. That dodged the column. In 8e9a7f810e the division's rows move into `division.rs`'s own `#[cfg(test)] pub(crate) mod tests { … }`, which the row's cut reads as tests, and ε is read plainly (`Tol::witness().get().eps`, used only to stand a row down at ε ≥ 1e-6). The pin list is unchanged. A finding on the row itself, not fixed: `mounts_a_module` knows `mod x;` and `pub mod x;` but not `pub(crate) mod x;`, so such a mount reads as a cut. Harmless at a file's foot; unsound only if production code followed it.

**Where "lattice face" is decided.** `trimmed::lattice_row`: `AnalyticRow::of` succeeds and the lane's own `walkable` is false. That is the same `walkable` the lane dispatches on (trimmed.rs:673). It reads no node count and no δ. Surface kind enters only inside `walkable`'s walk shape (a cylinder or cone, no rings, one or two rim runs, the apex read lazily), i.e. the lane's own walk/lattice choice.

**Rowless wall, traced** (scratch probe, δ 1e-3, both trees; each inserted point matched to the middle of a side to ~1e-16):
- *A notch beside the seam.* Base: 1 point on face 6v5 at θ 1.35048, z −1, the middle of the side from the notch's corner (1.30469, 0) to the bottom rim's own chord point (1.39626, −2). The rims there were chorded on their own steps (0.08691 notched top, 0.08727 bottom). Head: 0 points. The top rim's ends at 0.69531 and 1.30469 are lines of the run, so the bottom rim takes chord points exactly below the notch's corners, and no side spans the column.
- *A wide shallow notch.* Base: 0 points (rims 0.08912 / 0.08727 own steps). Head: 2 points on face 3v1, at θ 0.31099, z −0.25 and z 1.75: the middles of the two sides from the notch's corner (0.35650, 1.5) to the line 0.26549 on the bottom rim and on the top rim.
  - The division (step 2π/71 = 0.08850) lays a division point at 0.35398, 0.0025 rad (2.8% of a step) short of the rim end 0.35650. That is past the merge, so both are lines, and the column between them is a sliver.
  - The first triangulation joins the corner past the sliver to 0.26549, and the correction takes those two sides' middles.
- So the cause is the division's columns, read in both directions, and the inserted points are each the lane's side-middle correction. *Inferred, not traced:* why the triangulation skips the sliver column for the 0.26549 line. The frustum count's cause is still inferred.

**Re-taken on the merged tree** (base = c717fb3e60, debug).
- ci set census: 0 outcome changes over 1074 common meshings; 289,632 → 291,222 triangles (+0.55%); 120 digests moved; largest face 9800 both; summed tessellate time 4.0 → 3.6 s.
- mesh ci profile: 475/475 at ε 1e-9, 1e-6 and 1e-12.
- 100 controls: base 28/100, head 100/100; on the 28 runs base meshes, 4326 vs 5466 triangles. Same as the entry. 0 declines.
- Folding cells: base meshes all five at 108, as before; head 108 with 2 declines each, worked case fedca0278c873b3f again. Half-step cell: base FoldedTriangle, head 140.
- Single-pass times: controls 6.11 → 5.73 s; five cells 0.21 → 0.14 s, including the half-step cell (base 107 ms refusing, head 24 ms). Release was not re-timed; the cost table at 51aaec6f85 is the last release measure.
- New row + division rows + eps inventory + main's `several_tied` rows: green.
- fmt, workspace clippy (all targets and features, -D warnings), `scripts/run-gates.sh` and `work.py lint`: all pass.

**Slow set: 4 red on the merged tree, all base reds.** Each was re-run on c717fb3e60: the same 4 fail, with identical digests in the d9 rows.
- `d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest`: pinned_wedge δ 0.01 is fba5609fdc2b9c4a against committed 6698efdff7afcdc0; corner_pinned_through_three δ 0.03 is ac62579558e13fb5 against a8592956cecb63f5.
- `d9_mesh_goldens::the_corpus_digests_the_same_bytes_at_one_and_four_threads`, on the same pins.
- `trimmed::collapsed_rows::the_class_meshes_to_one_digest_at_every_eps`.
- `reach_probes::a_cone_face_through_its_apex_meshes_at_every_scale_and_pose`: the revolve refuses with OutsideSessionBox.

I did not re-pin or touch them. The d9 two also fail at 1e-6 and 1e-12; everything else in my slow rows passes at both. Full mesh: 595/599.

**Counters (notification 9), unchanged since 51aaec6f85.** The KEPT atomics live in the division's test half. `trimmed` calls `note(verdict)` under `#[cfg(test)]`, and under test builds it also reads `declines` on accepted first attempts so the row can count the no-fold case. That is test-shaped work on the production path, which is what §8 names.
- Under `cargo test` (threads in one process) a concurrently running row that meshes a body whose first attempt reads the means adds to KEPT. So `the_means_keeps_its_line…` can read another row's counts. It is sound only under nextest (process-per-test, the runner of record).
- The better form, which I have not built: the row computes each verdict itself from the lane's returned measures.

**Apex read (notification 5).** It is `lattice_row`'s lazy apex read, the lane's own walk/lattice choice (see "lattice face" above). It makes membership "lays a lattice" read from the lane. I see no README sentence that should name it.

**Filed.** No new items since 51aaec6f85.
