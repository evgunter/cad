REVIEW — PR 7850 (boxfinish/node-store) at frozen head 9fb4bbae9b. Probes: branch <the review branch> (<commits>).

**Verdict: APPROVE-WITH-FIXES.** I found no correctness defect in the store: a differential over every drive in the editor-core drive suites, at every dial state and 1/2/5 threads, showed zero differences. But the hosted gate on this head is red on one of the unit's own rows, and on an inherited census red that the PR's façade change trips. Both have to be fixed or dispositioned before merge.

## Gate (run 46209937327, head 9fb4bbae, refs/pull/7850/merge; read at step level)
- lint (fmt, clippy, gates): success. demos: success. viewer/wasm32: success. sym instrument, corrupt input, step export, interval backend: success. mesh budget: still in progress when I looked.
- **test (app): FAIL. The unit's own row** `a_drive_serves_a_node_result_once::a_doors_census_is_run_by_a_reader_in_every_leaf` is red at **eps 1e-12**: "the cut builds: … extrude op refused … end-endpoint residual at sample 8 escalated … (1e-12, 1e-11)" (test file :519). The fixture doesn't build at 1e-12. The author did not run the ε rows. MINOR, gate-blocking.
- **python suite: FAIL.** `test_binding_census.test_every_member_of_a_matched_type_is_spelled_or_listed`: `['Evaluation::parts_sym']` is neither spelled nor listed. `parts_sym` came from the session-state unit (on main; this diff doesn't add it). The census runs only because this PR touches `pncad`. No open `work/` row names it (I grepped origin/main work/). So it is inherited, unfiled, and on this PR's gate. The author did not run the Python census. MINOR, gate-blocking. It needs a disposition in MEMBERS_NOT_BOUND, or a row filed on pydoor ground.
- test (kernel): FAIL, `sweep::all a_cylinder_wall_through_a_prism_corner…` at eps 1e-12. It is held by the open `work/nearpoint/a-cylinder-circle-and-a-chart-junction-escalate-in-band-at-1e-12`. The diff touches sweep only with `#[derive(Clone)]`, which cannot move geometry. Inherited.
- tools: FAIL, tess-lint `the_committed_baseline_sizes_this_much` 427802 vs 428290. It is held by the open `work/instr/main-red-the-baseline-census-sums-427802-…`. Inherited.

## MAJOR
None.

## MINOR
1. `a_doors_census_is_run_by_a_reader_in_every_leaf` is red at eps 1e-12 on the gate (above). DEMONSTRATED (hosted). sure.
2. Python binding census red on `Evaluation::parts_sym`, unfiled (above). DEMONSTRATED (hosted). sure.
3. **No behavioural row needs the key's brackets** (`eval/store.rs` `ReadSets::key`). Mutant: key brackets emptied. Only `a_node_result_is_held_under_the_brackets_of_what_the_node_reads` goes red, and that row compares key *text* (`drive_result_key`), not a served result. Green under the same mutant:
   - the flagship `a_drive_is_the_same_with_its_node_store_on_or_off_on_one_thread_or_many`;
   - my row, ring and refusing drive differentials;
   - 524/527 drive rows under my all-dials hook (the 3 reds are inherited).
   Cause, from my probe `review_probe_content_keys_across_a_split`: on the plate, 18 of 18 nodes that read a split variable change their content key across the split. So the header's argument ("the content key hashes no bracket") is false for these nodes, and the brackets are redundant there. The brackets are sound, but the axis where they matter has no behavioural row. The author's one measured instance is tour node 91. DEMONSTRATED. likely.
4. **The clearance whole-box key is unpinned** (`ReadSets::of`'s `whole`). Mutant: `whole` emptied. Every store row and all 61 clearance rows stay green, with and without my dial differential. No fixture drives a clearance over leaves that agree on its free reads but differ elsewhere, which is the one case the arm exists for (the verdict cites the whole midpoint). DEMONSTRATED. likely.
5. **"Needs no bound" does not carry over from the tour.** docm9's directed search (`docm9_range::the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot`, one process, 1 thread): peak RSS **902 MB with the store on vs 670 MB off (+35%)**, wall 49.9 s vs 62.5 s. For a drive on the parallel path the RSS-lower claim held on the row I measured (`a_drives_total_counts_each_node_result_once`: 237 vs 364 MB). The range search keeps its store for the search's life. The claim rests on one study and has no guard or register (style Q6). DEMONSTRATED. sure.
6. **Parts in the total.** The PR body discloses that a part's run is counted per replay. That is a narrowing of E6's "each distinct node result once", and it has no follow-up row (Q6: unscheduled). BY-INSPECTION. likely.

## NOTE
- The evaluator's prior outside a drive changed behaviour, and the PR doesn't say so. `sym::serve` now runs inside the served node's own scope. A top-level node reused from an `Evaluation` prior inside a session now adds the held record's counts and roots to the root receipt. Before, `carry` returned early at the top level, so the root got only the pre-key work. This is arguably more correct ("counts what it rests on"). Production priors run outside sessions. BY-INSPECTION. likely.
- The PR body's merge base `ceb63c3965` is stale; it is now 9b1c0bb04f (main merged at ac206de3df). Harmless.

## Claims 1–14
1. Key is the proof: **held.** No read outside (document, brackets on free_reads) found. I read `Doc::free_reads`/`upstream_of`, spaces (read by name; their value feeds no op), the nominal and midpoint evaluations (the nominal is box-independent; the midpoint is covered by `whole`), part instances (not served), families (member key). No counterexample built. The dial differential found none either. BY-INSPECTION + DEMONSTRATED-negative.
2. Dial changes nothing a reader sees: **held.** My hook (`CAD_REVIEW_MEMO_DIFF`) re-runs every `drive()` at Off-1, Nodes-1, Nodes-5, Table-2, Off-5, Nodes-2 and asserts equal serialize/certified/refused/total. It also replays each range-search cell against a fresh store-off memo. Results:
   - 425/425 fast-set drive rows.
   - 162/163 slow rows: docm9 range, stackup, clearance, m10_3/8/9/10 pins, families/parts/gather, intent_s5_b, e6 loft, sym_9 retry, mate6 gather. The one red is the inherited `m10_9_what_the_registry_buys`.
   - My own rows over a row family, a ring pattern and a refusing notch, at 1/2/5 threads.
   - Debug builds, so `Duplicate::check` was live.
   Not covered: the tour and ⊔ drives at many threads beyond what the suites hold.
3. A served scope leaves what a run leaves: **held** (serve no-op is red on 7/12 rows, mine included). Behaviour outside a drive changed (NOTE).
4. Served refusal = run refusal: **held** by the row and the differential. The Clone derives are complete by construction.
5. Total: **held** for both dials and schedules (differential). "Distinct once + per-replay remainder" is E6 narrowed for parts (MINOR 6).
6. Schedule: **held** by inspection. One publisher per key; Drop removes only its own claim; no overwrite path; no wait. The debug duplicate check by Debug text is adequate but stringly (style). Nothing depends on which leaf published first (differential at 2/5 threads).
7. Census exclusion: **held.** My sweep over OnceLock/OnceCell/LazyLock/RefCell/Mutex/atomics in editor-core, topo, geom-core, geom-brep and sweep src found `product::Census` as the only lazily-decided state that rides an op's value. The other hits, and why each is not a hazard:
   - `VolumeReads` lives on an ephemeral `SolidFaces`.
   - the `NameTable` `Said`/`Lines` caches log nothing and are empty on clone.
   - pcurve caches are minted eagerly.
   - `CloneSlot` is a boolean's out-parameter.
   Blind spot: Arc-shared caches inside geom-brep types reached only through topo bodies, not read exhaustively. Publish-half mutant (census values published): the author's census row is red. The reader-half is unmutated.
8. Not served: **held** by inspection (nested docs: Prior::None at descent; parts: NodePrior::None; shape report: no store).
9. Deferring session: **held**. `with_deferred_session` goes through `with_session_retry`, which takes no memo, so it gets a fresh table token and `Table` refuses any other session's prior. The same-session prior is read (the docm4 row).
10. Presence = reachability: not independently probed. The argument reads right. No served value carried an outside value in any run.
11. Points and growth guard: by inspection. `points` is a cache, and `plain_is_zero` is a price cut that no reading can refute, so a served node can leave it less full but never wrong. The guard is per scope. The author's guard row can't fail under a per-leaf-guard mutant because its premise excludes the mode (style Q3). No drive found where a served node changes another node's guard.
12. Acceptance: not re-taken (the box-arm-off tour is heavy). docm9 memory measured (MINOR 5).
13. Mutants re-run: serve no-op (red, 7 rows); brackets empty (red on the key-text row only, MINOR 3); census publish-half (red on the author's census row); plus my own `whole`-empty (all green, MINOR 4). The nesting row: its timing bound is 20 s on microseconds of work, so it pins the no-wait schedule, not a timing. A timeout leaks one blocked thread, which dies with the process under nextest.
14. Gate: see above. The off-fence `derive(Clone)` lines are inert. Territory not re-run. The three filed rows exist.

## End-to-end
It solves the right problem. On real drives the store serves heavily and agrees with store-off on everything a reader can see. What's missing in practice:
- a guard or bound on store memory for searches like docm9, whose keys rarely repeat;
- ε-robust fixtures for the new rows.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8 (whole file: `eval/store.rs`).
- `drive.rs` `beyond()`: `saturating_sub` under a `debug_assert`. The unit retired exactly that pattern from `sym::carry` for "hiding an imbalance", and it reappears here (a fix minting a fresh instance). sure.
- `store.rs` `Claim` doc: "Dropped unpublished, it empties the slot and wakes the waiters". Nothing waits since the no-wait ruling, so this is stale. sure.
- `store.rs` header: "the content key hashes no bracket" is contradicted on the plate (MINOR 3). This is a premise the code cites; the doc is wrong and the code is right. likely.
- The census rule has two homes: the stands check in `eval_node_in` and the publish skip in `eval_node`, each comment pointing at the other (Q2). likely.
- `Duplicate::check` compares refusals by `format!("{:?}")`, an equality held by printing. unsure.
- `DriveMemos::new` builds the store's seat from `lane_opts(&Stop::default())`, while `classify` builds its own `EvalOptions`. Seat equality is held by convention, not by one constructor (Q7). likely.
- `evaluate_served` with no box reports `PriorRefusal::Options`, which overloads "options differ" for "no box". unsure.
- `MemoDial::Nodes` silently degrades to Table while the shape report records, and nothing on the verdict says so beyond `entries == 0`. unsure.
- `the_growth_guard_reads_the_same_with_the_node_store_on_and_off` can't go red; the author concedes this (Q3). sure.

## Rubric
- Idiom and structure: 4. One prior door; a typed key built in one place; Claim/Duplicate as RAII. Minus the two-home census rule and the saturating `beyond`.
- Test quality: 3. The `serve` mutant is caught broadly. But the brackets and whole-box axes have no behavioural row, the guard row can't fail, and one new row is red at 1e-12.
- Doc and comment honesty: 3. The PR body is thorough. But the bracket premise is false where measured, "wakes the waiters" is stale, and "needs no bound" rests on one study.

## Spec deviations
- Reported by the author: no-wait schedule; census exclusion; parts not served and counted per replay; Deferring arm dropped; docm9 memory not measured; Python census and ε rows not run.
- SILENT: the evaluator-prior receipt change outside a drive (NOTE).

## What I executed / only read
Executed (probe branch <the review branch>):
- the all-dials/threads hook in `drive()` and the range replay;
- `tests/review_node_store_differential.rs` (row, ring and refusing drive differentials; the content-key probe);
- `CAD_REVIEW_FORCE_MEMO` for the memory runs;
- the batteries above (425 fast + 163 slow under the hook; 527 under the brackets mutant);
- four mutants;
- docm9 and plate peak-RSS on/off.
Only read: PR body; E6 bullet; sym.rs serve/close; eval prior door; carry; members; Doc read sets; my thread-state sweep.
Not done: the tour acceptance, ε rows locally, wasm32/viewer (hosted green), Python census locally (hosted red).
