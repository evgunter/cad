# Review: PR 10877, part T (`topo`), at `3d1c51bda4`

**Verdict: APPROVE-WITH-FIXES.** No answer was found to move. One pinned row in `sweep` goes red at every ε, and the per-PR gate will not show it (finding 1). It is a one-line fix, and it is on my rows branch.

Rows: `scalar/review-stop-says-topo`, one commit, `e313edc6b8`, on the frozen head. It holds two rows that are red on purpose (findings 2 and 3) and the re-pin for finding 1.

The three `sweep` patterns that lack `spent` are left out, as you asked. I built `sweep` with `..` added to them.

## Findings

**1. MAJOR, DEMONSTRATED, sure. The new `spent` field breaks a pinned Debug string, in the slow set.**
- `crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs:226` pins `Refused(Uncertified { …, arm: Departure })`. The refusal now ends `arm: Departure, spent: None })`.
- `a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_interval` is a `pinned_red::row` over every ε. At the head it fails with "it stopped otherwise" (run at the default ε).
- The row is in the slow filter of `.config/nextest.toml` and the PR does not edit its file. So the per-PR gate skips it, and main's nightly would go red.
- `0bf11e55b8` and `2ce6a63290`, pushed since, do not touch it. The PR body names Debug consumers as its blind spot, but not this one.
- With the string re-pinned, the row passes at ε 1e-6, 1e-9 and 1e-12. I searched `crates/` and `demos/` for other Debug strings of this refusal and found none.

**2. MINOR, DEMONSTRATED, sure of the defect, unsure that a body reaches it. `parts_no_finer` can call a cap a floor.**
- `crates/topo/src/chain_parity.rs:320` reads one halving that takes nothing off the box as no halving ever taking anything off. Its doc says "Whether no halving of `piece` parts it from the query", which is false there.
- Counterexample: a closed edge round a thin lens on the diagonal of [0,1]², cut at one tip. Each half runs tip to tip, so each half's box is the whole's. The query (0.9, 0.1) stands well off it.
- With 0 visits the walk says `Stopped(Within)`. With `PIECE_VISITS` it answers `Out`.
- Row: `a_lens_on_the_diagonal_is_not_at_its_floor` (`pcurves_rings_box_rows.rs`), red at the head at all three ε.
- Limits: it changes the word and never the side, and I know of no body that spends the production 16,384 visits on such a piece.

**3. MINOR, DEMONSTRATED on the loop itself, likely. A bracket that goes idle as its pairs run out is told as the band.**
- `Against::after_level`, `clearance.rs:6251`: on `Stop::Stall` only `deep` is asked, and `self.spent` is not. If the second idle level is also the one where the pair budget ran out, the answer is `AtBand`.
- A depth budget in the same place wins over the stall. The tracker's table says `BandGap` is "a bracket that stalled with no budget holding it", which is not so here.
- Row: `a_bracket_idle_as_its_pairs_run_out_names_the_pairs`, red at the head at all three ε.
- Limits: it follows `geom_core::descent`'s stated "a stall speaks over a wall", so the fix may be to the words. No body is known that reaches it (see claim 2).

**4. MINOR, DEMONSTRATED by mutant, sure. Two details of the new code have no row.**
- `chain_parity.rs:347`, the factor in `2.0 * (width(whole) - halved)`: set to `1.0`, nothing new goes red.
- `clearance.rs:5916`, the *least* lower bound over the pairs at the depth: `max` in place of `min`, nothing new goes red.
- Each ran against `bracket_rows`, `chain_parity`, `box_rows`, `pcurves::rings` and `spline_trim` (124 pass).

**5. MINOR, BY-INSPECTION, likely. One spent depth budget has two endings.**
- `embedding_refusal_ending` (`shell.rs`, arm at 1045) sends every `Uncertified` to "not yet built". `Budget` and `BracketBudget` end "Recourse: {lever}".
- An `Uncertified` with `spent: Some(Depth)` is documented as "smaller cells might be certified", so its sentence says that a budget ran out and its ending says that nothing exists to do it.

**6. NOTE, BY-INSPECTION, sure. `spent: None` has a wider meaning than its doc.**
- `clearance.rs:1566` says "`None` where the arm reads the pair at no depth". `CUSP_DEPTH`'s refusal (`:4392`) is also `None`, and that dial's own doc (`:846-858`) says that a deeper one reaches smaller violations.
- The tracker row discloses this. The public field's doc does not.

**7. NOTE, BY-INSPECTION, likely. The PR's sweep names two collapsers of `Stopped(_)`, and there are more.**
- Unnamed: `with_rings` in `spline_trim.rs` (`recorded(..).ok()?`, which ends as `SplineTrimUnread`), `SlotRead::of` in `merge_faces.rs`, `one_region.rs` (`LoopPlaceUnread`), and `props/quad_lane.rs`.
- Each says "not read" or "not decided", which stays true, but none says that a bound ran out. Only mesh's `DomainUnread` prints it.

## The nine claims

1. **No answer moved: held, as far as run.**
   - By inspection, `AtBand` and `Undecided` arise under the base's conditions, and both only refuse. The chain walk stops at the same places.
   - By run: 1,062 rows of the bracket, chain, box, injective and shell modules pass at ε 1e-6 and at 1e-12.
   - The fast sets of `sweep` and `editor-core` have no red that the PR causes.
   - Not settled by a base-against-head comparison of whole operations. I built the base for `mesh` alone.
2. **The floor is a floor: falsified at unit level** by finding 2, and by finding 3 if a stall counts as a floor.
   - Bracket probe at the default ε, 143 depth and pair budgets on each of 24 brick poses and 14 cone poses. No smaller budget said the floor where the shipped budget parts the faces or leaves them open.
3. **The cap is a cap: held.** In that probe cones ×1.5 to ×2.5 say `Depth` at small depths, and the shipped depth parts them.
4. **Which is asked first: held** for the chain walk and for the grid against the pairs. Finding 3 is the exception.
5. **Every consumer: falsified in tests** (finding 1), and the list is short (finding 7). In shipped code each `match` that I followed is right.
6. **The words are true: held**, but for the ending in finding 5.
7. **What was left as it was: held** where followed.
   - `STRETCHES` spent leaves `poles_held` at `None`, so the looser cover stands. That claims less, and no refusal quotes it.
   - `LEAVES`, `NEAR_CUTS` and `short_of_as` only withhold.
   - I took `spline_region.rs`'s sixteen consumers from the row and did not count them.
8. **The rows can fail: held** for the six mutants that the PR lists.
   - I ran four of them: cap asked first; pairs asked before the grid; an exhausted depth told as a stall; `Uncertified` without its budget.
   - The last turns nothing red in `topo`'s `injective` or `clearance` rows (1,266 pass). Its one row is `self_intersection_ends_at_its_first_refusal` in `editor-core`, which asserts the exact value. I read that row and did not run it against the mutant.
   - The survivors are in finding 4.
9. **The tracker row: true but for two lines.**
   - The `BandGap` cell (finding 3).
   - "The tests' docs in `sweep` still say 'depth floor'": `topo/src/injective.rs` says it too, at eight places, two of them on shipped functions (`:13292`, `:13602`).

## Part T's own questions

- **`parts_no_finer` and the later pieces.** Reading the piece in hand alone is sound for the refusal: a query has a side only if every piece is clear, so no later piece can rescue one that never clears. What fails is the test on the piece itself (finding 2).
- **`CellFloor` after a cap that withheld.** No body found. `CellFloor::Run` is reached by a body in `a_plane_across_a_spline_wall_is_read_along_their_edge.rs`, whose docs lay it to the spline's own enclosure width. I did not raise `NEAR_CUTS` or `FEET_BUDGET` there.
- **`Trim::copies` keeping the first copy's stop.** By inspection it costs nothing today. Its callers in `solid_contain.rs` and `spline_region.rs` collapse or drop the stop, and the ring reader does not go through copies. So the `chain_query_copies` token is printed nowhere.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7, Q8. The first two matter most.

- **S1 (Q1, Q4), sure.** `clearance.rs:812, 827-830, 853, 2762, 3607, 3662, 3758, 4014, 4022`, with the names `Floor`, `at_floor`, `Uncut::Floor` and `floor_refusal`. The PR rewords "depth floor" to "depth budget" because floor now means the opposite of cap. The type, the predicate and these docs still call the depth budget "the floor", inside the file that draws the distinction. The class is the depth budget's old name.
- **S2 (Q4), likely.** `mesh/src/types.rs`, the `Within` sentence, now ends "(a boundary image whose box does not tighten)". It also covers a loop that reaches the ring's point, and the parenthesis reads as the cause of both. `pcurves_rings.rs:35-42` says that every row's box tightens, and that one which did not would "spend `PIECE_VISITS` and answer `Near`". A stop at the floor now says `Within` there.
- **S3 (Q7), sure.** `clearance.rs:1567`: `spent` is `Option<CellBudget>`, and only `Depth` is ever built (`:4469`). The writer must then handle budgets that cannot occur.
- **S4 (Q7), likely.** `clearance.rs:1957`: the `Depth` arm for a `near` part's `BracketBudget`. The only shipped producer of `Depth` is `:6253`, which has no part.
- **S5 (Q2), sure.** `clearance.rs:1469-1471`: the doc line breaks after "readings raise" and was not re-wrapped.

## Executed

- **Builds:** `topo` lib tests, `sweep`, `editor-core`, `mesh` and `pncad` tests, all at the head. `mesh` at the base too.
- **`sweep`, fast set:** 2,985 pass. The one failure, `offd_r1_probes::the_curved_fit_reaches_the_floor`, comes from my running many tests in one process, and it passes alone.
- **`sweep`, slow rows:** 37 chosen rows pass, `the_carvetail_fold…` and `a_circle_elbows_pinched_wall_is_embedded` among them. Two hit my 240 s limit and are not settled: `an_elbow_reads_alike_from_every_spelling` and `no_body_at_the_crossing_rims_is_told_it_crosses`. Eighteen more passed before I stopped a wider run for its cost.
- **`sweep`, at ε 1e-6:** `a_shallow_dome_holds_at_its_circle` passes.
- **`editor-core`, fast set:** 3,093 pass and 2 fail. Both failures are the main reds in `work/green/main-red-a-wide-leafs-shut-door-row-and-the-certifying-key-golden.md`, and the first new key is the one quoted there.
- **`editor-core`, the refusal rows:** `clearance_refusals_say_what_they_found`, `refusal_concision_chains` and `m10_5_r2_probes_interval` pass.
- **`mesh`:** `errors` passes, and 163 rows in all passed before a 20-minute limit; the rest of its 305 were not run. The two `d9_mesh_goldens` rows fail and are not the PR's. The base moves the same 21 of 46 pairs to the same digests. I found no open tracker row for that.
- **`pncad`:** 103 pass and 1 fails, `the_topo_layer_is_whole_but_for_its_construction_tier` (`loop_winding` is not shadowed). The PR touches none of the files it reads. The PR branch as last pushed still has no `loop_winding` shadow in `pncad/src/topo.rs`.
- **Clippy:** `-D warnings --all-targets` on the five crates is clean, with `0bf11e55b8` and my rows applied. That is without `--all-features`, which CI passes.
- **Docs:** `cargo doc --all-features` with the lints of `scripts/doc-gate.sh` is clean on `topo`, `mesh`, `editor-core` and `pncad`. The script itself, over the workspace, hit my time limit.
- **Tracker:** `scripts/work.py lint` is clean.
- **Mutants:** eight, in one `topo` build switched by an environment variable.

## Not executed

The whole of `topo`'s fast set, most slow rows, the Python binding's tests, the demos, and anything at `2ce6a63290`.

## Deviations

- **Disclosed, and good:** no change to `spline_region.rs`; a stop still yields to a step in band; `Trim::copies` left to its lane.
- **Disclosed, but only on the row:** `CUSP_DEPTH` told as `None` (finding 6).
- **Silent:** the stall that wins over spent pairs (finding 3); the collapsers in finding 7.
