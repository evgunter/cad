(one-division implementer) **Fix pass on PR 9351: head f360d6043b**, one push. Both reviewer rows are merged (0bdbbb9103, b37c81b3b2). The pass is 11 files, +787 −132 against e59df31466. Hosted run on f360d6043b, concluded: lint (fmt, clippy, gates), mesh budget meter + certificate falsifier, test (app), closure tests, merge ref and change filter are green. The slow set is red on 3 of 67, all main's (`collapsed_rows` and the two d9 goldens, the same digests), so `gate ok` will read failure on those alone.

**Code**
- **F1, lines that chain.**
  - What changed:
    - `lines_at` clusters a chain: each member within the merge of the one before it.
    - The line stands at the cluster's least rim end in the reading, else at its least member. `Fixed` gains `end`, and `Line` gains `members` (rim, θ bits, end).
    - A rim keeps one own point at each line, and none at a line that holds its own end, where the end serves (`rim_points`, new).
    - The fn doc and the module doc now say the same thing.
  - Rows:
    - The reviewer's row is renamed `a_chain_of_lines_each_within_the_merge_of_the_next_is_one_line`.
    - `a_rims_chord_points_stand_more_than_the_merge_apart` gains the triple on the two-rim cell, built from real cut points: `a` is the ended rim's end, `b` a cut on the full-circle rim 0.6 merge in, `c` a cut on the ended rim 1.2 merge in. It also asserts that the ended rim keeps no own point where its end serves.
  - Red without it: chain clustering reverted → both rows (the body gives two chord points 0.45e-6 apart, under the 0.75e-6 merge). The own-point rule dropped → the merge row.
  - Note: my first triple moved `rim.at`, which leaves the real chord end where it was, and that one-rim cell's two rims end at one angle, so it could not red. I moved the triple to the two-rim cell, where one rim is a full circle.
- **F2, the piece left is read with every decline applied.** `lay_run` lays the run with the declined points absent, computes each rim's chord points (`rim_points`), and reads every rim piece that spans an absent point against `rim_bound` (new: the sizing's bound, one chord finer in a raised run). Every absent point inside a piece past the bound stands again, and the run is laid again. Points only come back, so the loop ends, and it reads no order of faces, rims or points.
  - Row: `two_neighbouring_declines_that_leave_a_piece_past_the_bound_stand`, a hand-built declined set on the torus of tube 0.1 cut at 44.43°, δ 1e9. Declined alone, {1, 7} are not laid (pieces of 45.57°, cap 50.6°). Declined as {1, 2, 6, 7}, all four stand (90.57°).
  - Red without it: the restore skipped → red.
- **F3, a declined point names one angle.** `DivisionPoint` now carries `n`, the count it was read at, and `lines_at` drops a declined point only at its own count.
  - Row: `a_decline_read_at_one_count_drops_no_point_at_another`. A decline read at n=8 drops 45° at 8 and nothing at 9.
  - Red without it: the decline matched on (run, k) alone → red.
- **F4, `touched`'s second loop.** Kept and pinned. A declined point is laid on no face of its run, so a face whose rims do not span it still loses its column.
  - Row: `tessellate::patch_tests::a_face_whose_division_moved_is_touched_though_no_chord_did`, which runs `touched` against the same chord pass with two divisions. Red without the loop. The doc no longer says "no row tells the two apart".
  - **Found on the way, a real hole that F2/F3 open.** When every point a face declined stands again (F2), or names another count (F3), the face's division does not change. It was then not re-meshed, and its `Answer::Declines` would reach the fold's `unreachable!`. Fixed: a face that declined is always meshed again, because `touched` now takes the declining faces. The same row asserts this; red without it.
- **F5, `runs`' sorts.**
  - `by_face`/`by_edge` sorts kept. The order row gains a case on the two-rim cell: one face's reading of a shared rim's phase is moved one ulp, inside the route check's rounding, so the face's two routes read its map apart in the last bit. Forward and reversed must still agree. Red without the sorts.
  - The run's final `rims` sort deleted as redundant: faces ascending with each face's rims by (edge, face) already make each edge's first entry its least face, its home.
- **F6, `assert_route`.** Probed in the new row `one_division::a_run_whose_faces_are_coaxial_only_within_eps_reaches_no_route_panic`: the reviewer's torus ∪ ball less a box, with the ball moved 0.3 and 0.9 ε off the axis, or the torus tilted 0.3 and 0.9 ε, at ε 1e-6, 1e-9 and 1e-12.
  - The union refuses the 0.9-ε tilt at all three ε. The other three bodies mesh (check_mesh) at δ 1e9 and 0.05. No route panic, and no rate assertion.
  - Said in `assert_route`'s doc. Not checked: that the moved ball's faces join the torus's run in those bodies.
- **F7, `unreachable!` at the fold.** Left as it is. `tessellate_trimmed`'s `Laid` lets either reading of the means answer `Declines`. A type proving "resolved before the fold" would split `Laid` by the means through the lane and the memo, which is more than a few lines. What it guards is now held by the F4 fix above.

**F8, one rule in two places**
- **"Is this edge a rim" now has one home.** `trimmed::held_axis(pcurve)` is the axis an image holds; `straight_row` (and through it `walkable`/`rim_runs`) and `division::rim_of` both read it. `rim_of` also asks what no walk needs: a Harmonic Angle channel with winding ≠ 0, a Circle carrier of radius > 0, and ends that differ in u. These hold only for a rim that divides a turn. `rim_runs` counts runs of the same bools and asks nothing else.
- **#678's guard: the questions differ.** `repeat_columns` asks, of a face's uniform columns `u0 + (u1−u0)·i/nu`, whether exactly one stands strictly between two copies of a vertex. `settle`'s `one_between` asks it of a run's lines, which include fixed lines that no count moves. So it adds three things:
  - the span is past the merge (closer copies are one line);
  - the lone line is a division point with k ≠ 0 (a fixed line and the zero point stand at every count);
  - the step is past half the span (below it, every span holds two division points but where a fixed line merged one away, so raising the count cannot clear it).

  Only one of the two guards runs on any face (run faces take the division's columns), and I filed nothing.
- **`asked` vs `lattice_row`: different questions.** `asked` reads membership as `members.rows`, which came from `lattice_row`. What it adds is `AnalyticRow::chorded_to_lattice` on a face beside a rim that lays no lattice: whether that face's chords are sized to a lattice (a walked cone), not whether it lays one.

**Tests and measured claims**
- **F9.** No row re-takes the measured window: it was measured on bodies with the merge off, the mesher has no switch to turn its merge off, and a row would need code kept only for the row. That reason is now written at the claim sites: the README constants bullet, and `LINE_RESOLUTION`'s doc (`LINE_MERGE`'s points to it). The read's own threshold, a height against one allowance, is pinned by `validate::tests::a_winding_is_resolved_above_eight_epsilons_of_its_coordinate_scale`, which the README now names. A triangle-level row would pin that threshold, not the 1.5/2 window, which depends on the body's geometry.
- **F10.** `holds_the_division`'s doc now says what it reads: any boundary polyline of points sharing one y and one distance from y counts as a rim; any point of a torus patch on no boundary counts as a lattice point, correction points included. It says the row reads red on such bodies.

**Text (F11)**
- Re-worded: the `tessellate_impl` and `read_once` docs; `types.rs`'s `CertificateExceeded`; the division module doc (adds the raised run's second settle, and the declinable/decline bullet); `division::lay` (the fixpoint bound: no body reaches it, filed in F14); `correction::first_guess_target`. That last one said "the rims' own chord counts … stay at δ"; on a run face the division sets the columns at δ, so a forced guess coarsens only the rows there.
- The README's `cert::rounding_allowance` → `validate::rounding_allowance` (main moved it).
- Patterns grepped, over `crates/mesh/src`, the README, the tests, `budget.rs`, `budget_meter.rs` and `docs/TESS-BUDGET.md`: "one chord more", "chord more", "chord count", "per-edge", "carrier asks", "its own chords/schedule", "curved edge", and "chord" in budget.rs/TESS-BUDGET.md. Budget, the meter and TESS-BUDGET hold no per-edge count the division ended.
- Cannot match: a count stated in other words (e.g. "n chords", "the edge's schedule") or only implied by arithmetic.

**Filed**
- F12: widened the title of `work/tesslane/a-rim-a-spline-face-holds-is-divided-without-that-faces-ask.md` (id kept), with a dated paragraph on a lattice face of another run.
- F13: `work/tesslane/the-one-divisions-frustum-and-wide-notch-moves-are-untraced.md` (P4).
- F14: `work/tesslane/bodies-the-one-divisions-rows-do-not-build.md` (P3), adding the lens fixpoint's bound.

**Moved.** No digest or count moved. The full mesh suite passes 603/607 locally; the 4 red rows are main's (`work/green/main-red-four-slow-mesh-rows-since-prs-9006-and-7272.md`), with the same digests as before.

**Local, on f360d6043b's tree:** mesh ci 474/474 at ε 1e-6 and 1e-12 (1e-9 is inside the full run). The touched rows pass at 1e-6 and 1e-12. fmt --check, `scripts/run-gates.sh` and `work.py lint` pass. Workspace clippy failed on one test literal (`6.28`, approx_constant); after the fix `cargo clippy -p mesh --all-targets --all-features -D warnings` is clean. I did not re-run workspace clippy; hosted lint is the check of record.

Not done: `work/tesslane/log.md` and the unit's row, untouched as asked. Holding the container.
