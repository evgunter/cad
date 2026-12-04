# Review of PR 7850 (`boxfinish/node-store`) at frozen head `9fb4bbae9b8d`

## Verdict: NOT-MERGEABLE-AS-IS

Two things stop it, both local to fix: the unit's own new row is red on the hosted gate of this head (M1), and the store's own kernel-bug check fires on a schedule the design permits (M2). Everything I could throw at the central claims (the dial changes nothing a reader sees; a served scope leaves what a run leaves; the total) held: 340 suite-wide differentials at every dial and both schedules, 322 more under forced-duplicate schedules, my own rows on a family, a refusing drive and a ⊔ door at 2/3/8 threads, zero differences.

## Findings, ranked

**M1 — MAJOR, DEMONSTRATED (hosted gate), sure.** `crates/editor-core/tests/a_drive_serves_a_node_result_once.rs`, fixture `a_door_and_its_reader`, row `a_doors_census_is_run_by_a_reader_in_every_leaf`: RED at ε=1e-12 in run 46209937327 on `9fb4bbae` (job `test (app)`, step "test (eps 1e-6, 1e-12 …)"). The fixture's tolerance on `h` is the literal ±1e-11, which is inside the band (1e-12, 1e-11) at that ε: the tool's extrude refuses ("end-endpoint residual at sample 8 escalated: enclosure [0, 2.0000168e-11] cannot be classified") and the row panics at "the cut builds" before it reaches its subject. The author did not run the ε rows. The row is the only pin of the census exclusion.

**M2 — MAJOR, DEMONSTRATED under a forced schedule (mechanism sure; natural occurrence likely, not met in 150 parallel rounds).** `eval/store.rs` `Duplicate::check`, with `geom_core::sym::reads` / `EachOnce` / `NodeRecord::eq`. A leaf that computes a duplicate of node A holds A's record at its own address. A node it is then served (built by the claim holder over the holder's A) carries the holder's A in its `over`. A node of that leaf reading both gets A's record twice (`EachOnce` is by address), so its record differs from the holder's in `over`, `a.sym == b.sym` is false, and the debug assertion "two leaves computed two results under one key" panics. Shown on `m10_4_stackup_interval::a_band_contributor_refuses_the_rss_whole_naming_every_band` (two-band plate, 16 leaves): keys, verdicts, escalations, marks equal; held record `over: 4, identities_over: 74`, own record `over: 5, identities_over: 90`. My dial (`CAD_PROBE_FORCE_DUP`) answers a held lookup as "claimed at lookup, published by the time the duplicate is checked", which is the interleaving a parallel drive can take at any node; a natural stress (150 parallel drives of the same plate on 2–8 threads) did not hit it. Consequences: a debug/test build of a parallel drive can abort on a legitimate schedule; `NodeRecord`'s `over` and `read()` depend on the schedule; the PR body's "in one store a record has one address" is false (also, without any duplicate, for nodes never published: part instances and census doors are built per leaf while their readers' readers are served); the approved point 3's "the schedule is unobservable" does not hold for the record. No verdict, receipt or total moved in any forced-duplicate drive.

**m3 — MINOR, DEMONSTRATED, sure.** "It needs no bound" does not follow from one study. Peak RSS and wall, serial, CI profile, 1024-leaf budget: two-band plate (578 leaves, 395 entries) 139.6 s → 11.7 s, 213 → 225 MB; planted notch (158 leaves, 605 entries, nothing gained: 1.6 s → 1.7 s) 75 → 128 MB (+71%). A drive that grows the store without serving from it pays about 88 kB an entry here, linear in replays (interior ones included), held to the drive's end. docm9 is still unmeasured.

**m4 — MINOR, DEMONSTRATED, sure.** The bracket half of the key has no behavioural pin. With the brackets taken out of `ReadSets::key` (the clearance's whole-box arm goes with them), 323 corpus drives and range searches still compare identical at every dial, and the author's dial row and my three rows stay green. The one row that reds, `a_node_result_is_held_under_the_brackets_of_what_the_node_reads`, compares the key's text with `Doc::free_reads()`, the function the key is built from, so it cannot fail for a read `free_reads` misses. No row at all covers a clearance keyed by its whole box. "The key is the proof" therefore rests on the header's argument; what the brackets cost is in the body (node 91: 1,023 entries for 366 content keys).

**m5 — MINOR, DEMONSTRATED (hosted gate), sure it is red; likely inherited.** Step "run the Python suite": `test_every_member_of_a_matched_type_is_spelled_or_listed` fails on `Evaluation::parts_sym`. The field is in the merge base (commit `1122b04024`, the session-state unit), no `work/` row names it, and the red sits in `test_binding_census.py`, which this PR edits. Not this unit's making, but the PR merges through it; to file on GREEN/pydoor ground.

**n6 — NOTE, by inspection, likely.** `drive::Total` counts distinct results by `StoreKey`, brackets included, which is finer than E6's "each distinct node result" under the ratified (id, content, naming): where content keys agree across boxes (node 91) the reader-visible total counts the result once per box. The body discloses the stronger key but not that the total follows it. The per-replay remainder (a part's run, the root scope) is disclosed and is not in E6's letter.

**n7 — NOTE, by inspection, unsure.** `DriveMemos::new` reads `sym::reports_decisions()` once, on the constructing thread. `RangeSearch` constructs at `new` and serves at each `step`; a shape report started between the two is not seen.

**n8 — NOTE, by inspection, likely.** The header's "every value a node can read … is a function of the document and those brackets" holds only for values reached through `upstream_of`; that an op reads nothing past it is the open row `a-nodes-op-and-its-keys-walk-its-reads-separately`, not a consequence of the document being fixed. I found no such read (below) and did not instrument `run_op`'s reads of `results`.

## Per claim

1. **Key is the proof: held, not broken (likely).** No two-leaf counterexample in 340 + 322 differentials. Read by hand: `lane.witness` has one reader (`wire.rs:452`, the clearance); `nominal`/`nominal_results` are the document's; `Sym::param_over` is called only where an environment is built (`analysis.rs:538,545`), never inside a served scope; a part instance is never served. Not instrumented: reads of `results` outside `upstream_of`.
2. **Dial changes nothing: held, DEMONSTRATED.** 298 `drive()` calls of editor-core's suites (slow set included; 286 held entries, 119 multi-leaf, up to 4,096 leaves) each re-run at {Off, Table, Nodes} × {serial, parallel on 4}, comparing `serialize()`, leaves, total and receipt; 14 range searches × 3 dials; my rows (family row of three holes, refusing notch, ⊔ door with a census reader that splits to 8 leaves) × 3 dials × {serial, 2, 3, 8 threads}. Not covered: a part instance (a drive passes no resolver; no range search in the corpus instances one), a pattern, a deferring session under a store; the stack-up only through the drives it reads.
3. **Served scope: held.** `sym::serve` a no-op reddens six rows (below). The evaluator's own prior now closes with the held record's counts, so a session's receipt outside a drive counts a served node as run: intended by the body, rows green.
4. **Served refusal: held (by inspection + the author's row).** Every `NodeError` construction in the diff: `keys: None` at the nine pre-key sites, `Some` at the one post-op site. The derives are plain `#[derive(Clone)]`.
5. **Total: held, DEMONSTRATED**, forced duplicates included; n6 on what E6 says.
6. **Schedule: no hang or lost claim found; the duplicate check is broken (M2).** Comparing a refusal by `Debug` text: unsure it is enough (a `Debug` that elides fields hides a difference). Which leaf publishes first decides record addresses and `over`, nothing a verdict reads.
7. **Census exclusion: held for its class (likely complete).** Mutant: exclusion off reddens the row. My sweep was by type, not by `thread_local!`: a value in the store crosses threads, so shared lazily-decided state on it must be `Sync` interior mutability. Hits reachable from a node value: `product::Census` (`OnceLock`, the hazard); `names::table` `Sealed`/`Said`/`Lines` and `names::role` `Held::stamp` (caches, answer-independent, a clone resets them). `topo::solid_contain::VolumeReads` (`OnceLock`, first reader decides) sits on `SolidFaces`, built inside an op and held by no value. The `OnceCell`/`RefCell` hits in topo and geom-brep are op-local.
8. **Not served that should not be: held by inspection**; n7. Nothing found refused a serve for an unstated reason.
9. **Deferring session: both halves held.** `with_deferred_session` opens its own session (`with_session_retry`); `coincide::with_replay_session` is a deferring session and `docm4`'s row reads a prior built inside it.
10. **Presence is reachability: not broken; by inspection only.**
11. **Points and the growth guard: held by inspection.** The guard row can fail (red under `serve` no-op) but not by its subject: no drive here serves a node whose asks spend another's guard, as the author says.
12. **Acceptance: partly re-taken.** Tour numbers NOT re-taken (release build plus a hand-applied switch). Mine: m3. Hosted "demos tour suite" green.
13. **Rows can fail: three mutants run and one more.** `serve` no-op: red `a_served_refusal…`, `a_family_served_whole…`, the total row, PR 7492's member row, the guard row, the dial row. Key without brackets: red only the key-text row (m4). Census exclusion off: red its row. Summed total: red the total row. The 20 s holder row is a sound shape: the passing path takes microseconds, so a slow runner cannot flake it; it pins "no leaf waits" for the nested one-thread case, not a timing.
14. **Scope and gate.** Hosted run 46209937327 on `9fb4bbae`, by step: green: lint (fmt, clippy, gates, rustdoc), default-ε tests in both test jobs, the slow-set tests this diff adds or edits, doc-tests, demos, viewer + wasm32 clippy, sym instrument, corrupt input. RED: (a) app ε step, M1; (b) kernel ε step, `sweep::…a_cylinder_wall_through_a_prism_corner…` at 1e-12 (open row on tesslie); (c) python suite, m5; (d) tools, tess-lint `the_committed_baseline_sizes_this_much` (open row on GREEN). The 17 inherited reds: NOT re-run on the merge base. I met three at head (`m10_9_what_the_registry_buys`, `m10_di_dual_corpus`, `at_sym_a_fixed_box_is_the_build`); their rows exist and are open, and `m10_9` reads single-box replays, not a drive total.

## End-to-end exercise

It solves the right problem: 12× on a two-feature plate at CI's profile with outputs identical. What is missing in practice: a bound or an eviction for drives that do not repeat keys (m3), and a duplicate check that compares what the keys do not vouch for without tripping on record addresses (M2).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only on `eval/store.rs` (read whole); `eval/mod.rs` and `drive.rs` by their diffs.

- `drive.rs` `beyond`: the PR retires `sym::carry`'s saturating subtraction and writes a new one, guarded by a `debug_assert` only. A fresh instance of the defect it closes. sure.
- `eval/store.rs:223` "wakes the waiters"; `NodeStoreSize::entries` and `ParamBoxVerdict::node_store` "each computed once". Stale since no leaf waits and duplicates compute twice. sure.
- `drive.rs:858` `ParamBoxVerdict::plain_memo()` keeps the retired name beside `DriveConfig::memo`; `m10_sym_drive_memo_interval.rs` carries a `table_dial(plain_memo: bool)` adapter. Two spellings. sure.
- `eval/store.rs` header: the proof paragraph is longer than `ReadSets::key` and asserts what no type holds (n8). likely.
- `ReadSets::of` picks the whole-box nodes by `Claim::Clearance` while the reason (who reads `lane.witness`) lives in `wire.rs`; a second reader of the witness would key wrongly with nothing red. likely. Elsewhere to look: any node kind added to `Witnessing`'s readers.
- `DriveMemos::new` builds the seat from `lane_opts(&Stop::default())` and `classify` builds each leaf's options separately; if they ever disagree on a compared option every leaf is refused the store and the drive reads no `prior_refused`. likely.
- `NodeStore::take` and `Claim::publish` deep-clone a `NodeResult` under the one mutex every leaf shares. likely.
- `Prior` and `NodePrior` are two enums with the same three arms; `LaneStore` adds two near-identical `match` blocks in `classify`. likely.
- `eval_node_in`'s `claim: &mut Option<Taken>` out-parameter can hold `Taken::Held` by type and never does. unsure.
- `Duplicate::check` compares a refusal by `format!("{:?}")`. unsure.
- The guard row's doc claims a property its drive cannot exercise. sure (the author says so in the PR body, not at the row).
- `a_doors_census…` fixture hard-codes 1e-11 where its neighbours scale by `tol.eps()`. sure. Elsewhere to look: literals in the other new fixtures.

## Rubric

- Idiom and structure: 4. One door for both priors, the key built in one place, claims that empty on drop; the out-parameter and the twin enums are the rough edges.
- Test quality: 3. The differential and served-refusal rows are real; the key row is circular, the clearance arm unpinned, one row red on the gate.
- Doc and comment honesty: 3. Mostly careful; "one address", "each computed once", "wakes the waiters" and "needs no bound" are wrong or unsupported.

## Spec deviations

Reported by the author: no leaf waits; the census exclusion; duplicates deferred to a row; the key stronger than ratified; parts and the gather per replay. SILENT: the total counting by the stronger key (n6); a record at two addresses under duplicates (M2), against the body's own sentence.

## What I executed, and what I only read

Branch `<the review branch>`, commits <commits> (probes, not for merge): a self-differential in `drive` and `certified_range` (`CAD_PROBE_DRIVE_DIFF`), a forced-duplicate dial (`CAD_PROBE_FORCE_DUP`), four env-switched mutants (`CAD_MUTANT`), `tests/review_node_store.rs` (three rows, a stress, a memory measurement). Runs at CI's profile: the differential over editor-core's drive-calling tests (520 tests; 340 comparisons, 0 differences); the same with forced duplicates (322, 0 differences, one debug-check panic); the same under the bracket-less key (323, 0 differences); four mutants against the author's rows; the stress; six memory runs. Read only: hosted logs at step level; claims 4, 8, 9, 10, 11; the tour acceptance; the merge base.
