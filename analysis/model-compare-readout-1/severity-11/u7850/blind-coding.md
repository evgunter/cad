# Correspondence coding: PR 7850, frozen head `9fb4bbae9b`, reviews A and B

Source: `A.md` and `B.md` only. Evidence marks are as each review writes them:
EXEC = the review says DEMONSTRATED / ran a probe, mutant, gate or measurement;
INSP = BY-INSPECTION or argued; unstated = no mark (a bare "sure/likely/unsure"
confidence word is not an evidence mark and is given in brackets).

## 1. Verdicts as written

| | Verdict | MAJOR | MINOR | NOTE | Other |
|---|---|---|---|---|---|
| A | NOT-MERGEABLE-AS-IS | 2 (M1, M2) | 3 (m3, m4, m5) | 3 (n6, n7, n8) | 12 style lines; rubric 4 / 3 / 3 |
| B | APPROVE-WITH-FIXES | 0 ("None.") | 6 (MINOR 1-6) | 2 | 9 style lines; rubric 4 / 3 / 3 |

**The verdicts differ for two reasons.** (1) Both find the unit's own row red at ε 1e-12 on the hosted gate (X1) and both say it must be fixed before merge; A labels it MAJOR and lets it stop the PR, B labels it "MINOR, gate-blocking" and approves with the fix. (2) A's second MAJOR (X13: the store's debug duplicate check panics on a forced-duplicate schedule, and a record's `over` depends on the schedule) is absent from B, which reports claim 6 "held by inspection" and says "I found no correctness defect in the store".

Both agree on everything a reader of a drive can see: zero differences in each reviewer's dial/thread differential over the editor-core drive suites, and identical rubric scores.

## 2. Bilateral headline

1. **The unit's own row `a_doors_census_is_run_by_a_reader_in_every_leaf` is red at ε 1e-12 on hosted run 46209937327**: the fixture's tolerance sits in the band (1e-12, 1e-11), the extrude refuses, the row panics at "the cut builds"; the author did not run the ε rows. A M1 (MAJOR); B MINOR 1 (gate-blocking). Both EXEC (hosted).
2. **The key's bracket half and the clearance whole-box arm have no behavioural pin**: with the brackets (and/or `whole`) removed, only the key-text row reds; the flagship dial row, both reviewers' own rows and several hundred corpus drives stay green. A m4; B MINOR 3 + MINOR 4. Both EXEC by mutant.
3. **"Needs no bound" rests on one study**: each reviewer measured a drive where the store costs memory without the claimed benefit (A: planted notch +71% RSS, nothing gained; B: docm9 directed search +35% RSS), and both ask for a bound/guard. A m3; B MINOR 5. Both EXEC. Also shared: the Python binding census red on `Evaluation::parts_sym` is inherited and unfiled (A m5; B MINOR 2).

## 3. Coding table

### 3a. BILATERAL (12)

| id | Finding | A: label / severity | B: label / severity | Coding | Class | Evidence A | Evidence B |
|---|---|---|---|---|---|---|---|
| X1 | Own row `a_doors_census_is_run_by_a_reader_in_every_leaf` red at ε 1e-12 on the hosted gate; fixture literal ±1e-11 is in the unclassifiable band. Merged: A's style line "fixture hard-codes 1e-11 where its neighbours scale by `tol.eps()`"; B's Gate paragraph and end-to-end "ε-robust fixtures" | M1 / **MAJOR**; claim 14; style line; rubric | Gate + MINOR 1 / **MINOR** ("gate-blocking"); end-to-end; rubric | BILATERAL, **severity divergence MAJOR vs MINOR** | code (test fixture) / gate | EXEC (hosted) [sure] | EXEC (hosted) [sure] |
| X2 | "It needs no bound" does not follow from one study; a drive whose keys rarely repeat grows the store for no gain; no bound, eviction or guard | m3 / MINOR; end-to-end; rubric | MINOR 5 / MINOR; end-to-end; rubric | BILATERAL, same severity | doc-claim (with a code ask: bound/guard) | EXEC (peak RSS: notch 75 -> 128 MB; plate 213 -> 225 MB) [sure] | EXEC (docm9 902 vs 670 MB) [sure] |
| X3 | The bracket half of `ReadSets::key` has no behavioural row: brackets removed, only the key-text row reds | m4 / MINOR; claim 13; rubric | MINOR 3 / MINOR; claim 13; rubric | BILATERAL, same severity | test-gap | EXEC (mutant; 323 drives identical) [sure] | EXEC (mutant; 524/527 rows green) [likely] |
| X4 | The clearance whole-box key arm (`ReadSets::of`'s `whole`) is pinned by no row | inside m4 / MINOR ("No row at all covers a clearance keyed by its whole box"); rubric | MINOR 4 / MINOR; rubric | BILATERAL, same severity | test-gap | EXEC (the bracket-less mutant takes the arm with it) | EXEC (own `whole`-empty mutant; 61 clearance rows green) [likely] |
| X5 | Python suite red: `test_every_member_of_a_matched_type_is_spelled_or_listed` on `Evaluation::parts_sym`; inherited from the session-state unit, no `work/` row names it, on this PR's gate | m5 / MINOR | Gate + MINOR 2 / MINOR ("gate-blocking") | BILATERAL, same severity | gate | EXEC (hosted) [sure red; likely inherited] | EXEC (hosted) [sure] |
| X6 | The per-replay remainder in the total (a part's run counted per replay) departs from E6's "each distinct node result once" | n6 last sentence / NOTE ("disclosed and is not in E6's letter"); claim 5; author-reported list | MINOR 6 / MINOR; claim 5 | BILATERAL, **severity divergence NOTE vs MINOR**; B adds "no follow-up row" | contract-API | INSP [likely] | INSP [likely] |
| X7 | The evaluator's prior outside a drive changed: a served node now closes with the held record's counts, so a session's receipt counts it as run | claim 3 remark / no label ("intended by the body, rows green") | NOTE; claim 3; SILENT list | BILATERAL on the behaviour; A raises it as no defect. **Contradiction on disclosure, see 6.2** | code / doc-claim | unstated | INSP [likely] |
| X8 | `drive.rs` `beyond`: a new saturating subtraction under a `debug_assert` only, the pattern the unit retired from `sym::carry` | style line | style line; rubric | BILATERAL | code | unstated [sure] | unstated [sure] |
| X9 | `eval/store.rs` `Claim` doc "wakes the waiters" is stale (no leaf waits) | style line (`store.rs:223`); rubric | style line; rubric | BILATERAL | doc-claim | unstated [sure] | unstated [sure] |
| X10 | `Duplicate::check` compares a refusal by `format!("{:?}")` | claim 6 ("unsure it is enough"); style line | claim 6 ("adequate but stringly"); style line | BILATERAL | code | unstated [unsure] | unstated [unsure] |
| X11 | `DriveMemos::new` builds the store's seat from `lane_opts(&Stop::default())` while `classify` builds each leaf's options separately; equality by convention | style line | style line | BILATERAL | code | unstated [likely] | unstated [likely] |
| X12 | The growth-guard row (`the_growth_guard_reads_the_same_with_the_node_store_on_and_off`) cannot fail by its subject; the author concedes it | claim 11; style line | claim 11; style line; rubric | BILATERAL (apparent contradiction on "can it go red", see 6.3) | test-gap | INSP for "not by its subject" [sure]; EXEC that `serve` no-op reds it | INSP [sure] |

### 3b. A-ONLY (10)

| id | Finding | A: label / severity | B | Coding | Class | Evidence A |
|---|---|---|---|---|---|---|
| X13 | `Duplicate::check` (with `sym::reads` / `EachOnce` / `NodeRecord::eq`) panics "two leaves computed two results under one key" when a leaf that computed its own duplicate of A is then served a node built over the holder's A: the record's `over` differs (4/74 vs 5/90). A debug/test build of a parallel drive can abort on a permitted schedule; `NodeRecord::over` and `read()` depend on the schedule. Merged: claim 6 "the duplicate check is broken"; end-to-end; SILENT "a record at two addresses"; the PR body's "in one store a record has one address" false; approved point 3 "the schedule is unobservable" false for the record | M2 / **MAJOR** | not raised (claim 6 "held by inspection"; see 6.1) | A-ONLY | code (a doc-claim sub-item is folded in) | EXEC under a forced schedule (reviewer's dial `CAD_PROBE_FORCE_DUP`; debug-check panic on a named row; measured record counts). Natural stress (150 parallel rounds) did not hit it [mechanism sure; natural occurrence likely] |
| X14 | `drive::Total` counts distinct results by `StoreKey`, brackets included, so the reader-visible total counts a result once per box where content keys agree: finer than E6; the body discloses the stronger key but not that the total follows it | n6 / NOTE; SILENT list | not raised | A-ONLY | contract-API | INSP [likely] |
| X15 | `DriveMemos::new` reads `sym::reports_decisions()` once on the constructing thread; `RangeSearch` constructs at `new` and serves at each `step`, so a shape report started between is not seen | n7 / NOTE; claim 8 | not raised (related but distinct: X26) | A-ONLY | code | INSP [unsure] |
| X16 | The header's "every value a node can read ... is a function of the document and those brackets" holds only for values reached through `upstream_of`; no type holds it; it rests on an open row. Merged: A's style line "the proof paragraph ... asserts what no type holds" | n8 / NOTE; style line; claim 1 | not raised (claim 1 "held", no such read found) | A-ONLY | doc-claim | INSP [likely] |
| X17 | `NodeStoreSize::entries` and `ParamBoxVerdict::node_store` docs say "each computed once"; duplicates compute twice | style line; rubric | not raised | A-ONLY | doc-claim | unstated [sure] |
| X18 | `ParamBoxVerdict::plain_memo()` keeps the retired name beside `DriveConfig::memo`; a `table_dial(plain_memo: bool)` adapter; two spellings | style line | not raised | A-ONLY | code | unstated [sure] |
| X19 | `ReadSets::of` picks the whole-box nodes by `Claim::Clearance` while the reason (who reads `lane.witness`) lives in `wire.rs`; a second reader of the witness would key wrongly with nothing red | style line | not raised | A-ONLY | code | unstated [likely] |
| X20 | `NodeStore::take` and `Claim::publish` deep-clone a `NodeResult` under the one mutex every leaf shares | style line | not raised | A-ONLY | code | unstated [likely] |
| X21 | `Prior` and `NodePrior` are twin three-arm enums; `LaneStore` adds two near-identical `match` blocks in `classify` | style line; rubric | not raised (B: "One prior door") | A-ONLY | code | unstated [likely] |
| X22 | `eval_node_in`'s `claim: &mut Option<Taken>` out-parameter can hold `Taken::Held` by type and never does | style line; rubric | not raised | A-ONLY | code | unstated [unsure] |

### 3c. B-ONLY (5)

| id | Finding | A | B: label / severity | Coding | Class | Evidence B |
|---|---|---|---|---|---|---|
| X23 | The header's premise "the content key hashes no bracket" is false where measured: on the plate, 18 of 18 nodes that read a split variable change their content key across the split, so the brackets are redundant there | not raised (A reports node 91: 1,023 entries for 366 content keys, and leaves the header's argument standing) | inside MINOR 3 / MINOR; style line; rubric | B-ONLY | doc-claim | EXEC (probe `review_probe_content_keys_across_a_split`) [likely] |
| X24 | The census rule has two homes (the stands check in `eval_node_in`, the publish skip in `eval_node`), each comment pointing at the other | not raised | style line; rubric | B-ONLY | code | unstated [likely] |
| X25 | `evaluate_served` with no box reports `PriorRefusal::Options`, overloading "options differ" for "no box" | not raised | style line | B-ONLY | contract-API | unstated [unsure] |
| X26 | `MemoDial::Nodes` silently degrades to Table while the shape report records; nothing on the verdict says so beyond `entries == 0` | not raised (related but distinct: X15) | style line | B-ONLY | contract-API | unstated [unsure] |
| X27 | The PR body's merge base `ceb63c3965` is stale (now `9b1c0bb04f`) | not raised | NOTE ("Harmless") | B-ONLY | doc-claim | unstated |

## 4. Counts

| | Bilateral | A-only | B-only | Total |
|---|---|---|---|---|
| All findings | 12 | 10 | 5 | 27 |
| Restricted to MAJOR (as rated by the raising reviewer) | 1 (X1: A MAJOR, B MINOR) | 1 (X13) | 0 | 2 |

B raises no MAJOR. Of A's two MAJORs, one is bilateral with a severity divergence (X1) and one is unilateral (X13).

## 5. Tally candidates

**One: X13** (A's M2, the duplicate check under a forced-duplicate schedule).

- **(a) UNILATERAL and raised as MAJOR by its reviewer: met.** A: "M2 — MAJOR". B never raises the substance. B's three mentions of the check are: "Debug builds, so `Duplicate::check` was live" (no panic reported), claim 6 "Schedule: held by inspection ... Nothing depends on which leaf published first", and the style line on the `Debug`-text comparison (X10, a different defect: how a refusal is compared, not that the record comparison trips). None states that the check can fire, that a record's `over` differs between leaves, or that a record has two addresses.
- **(b) Class code / test-gap / contract-API: met.** Code: a debug assertion that aborts a debug/test build of a parallel drive, and a `NodeRecord` whose `over` / `read()` depend on the schedule. The folded-in sub-items that are doc-claim only (the PR body's "one address"; point 3's "unobservable") are recorded and are not what qualifies it.
- **(c) Counts once after dedup: met.** M2, claim 6, the end-to-end sentence, the SILENT entry and the doc-honesty rubric mention are one defect.
- **(d) DEMONSTRATED BY EXECUTION as the review states: met, with a qualifier the adjudicator should see.** A's mark is "DEMONSTRATED under a forced schedule": a debug-check panic on `m10_4_stackup_interval::a_band_contributor_refuses_the_rss_whole_naming_every_band`, with measured values (held `over: 4, identities_over: 74`, own `over: 5, identities_over: 90`), counted in A's run list as "322, 0 differences, one debug-check panic". The schedule was injected by the reviewer's own dial (`CAD_PROBE_FORCE_DUP`), which A says is "the interleaving a parallel drive can take at any node"; A also states that 150 natural parallel rounds did not hit it and that no verdict, receipt or total moved. Applied literally (a red probe, a measured differing value) the criterion is met; whether a forced schedule counts as demonstration of the defect on a natural one is the adjudicator's call, not coded here.

Nearest misses, and the criterion each fails:
- **X1** (own row red at ε 1e-12): MAJOR by A, EXEC, code/gate. Fails **(a)**: B raises it (MINOR 1), so it is BILATERAL with a severity divergence.
- **X23** (the header's "content key hashes no bracket" false as measured): B-only, EXEC by probe. Fails **(a)** (inside a MINOR) and **(b)** (doc-claim; B: "the doc is wrong and the code is right").
- **X14** (the total follows the stronger key, once per box): A-only, contract-API. Fails **(a)** (NOTE) and **(d)** (by inspection).
- **X15** (`reports_decisions()` read once at construction): A-only, code. Fails **(a)** (NOTE) and **(d)** (by inspection, unsure).

## 6. Contradictions on a fact

1. **The duplicate check and the schedule (claim 6).** A: "the duplicate check is broken (M2)"; "Which leaf publishes first decides record addresses and `over`"; one debug-check panic under forced duplicates. B: "Schedule: **held** by inspection. One publisher per key ... Nothing depends on which leaf published first (differential at 2/5 threads)"; "Debug builds, so `Duplicate::check` was live" across 425 + 163 rows with no panic; the check "is adequate but stringly". A demonstrates by a forced schedule; B argues by inspection and by natural-schedule runs. Partly reconcilable on the runs (A's own 150 natural rounds did not hit it either); not reconcilable on the verdict for the claim, nor on "nothing depends on which leaf published first" as far as the record goes. Both agree nothing a verdict, receipt or total reads moved.
2. **Does the PR body disclose the prior's receipt change outside a drive (X7)?** A (claim 3): "a session's receipt outside a drive counts a served node as run: intended by the body, rows green." B (NOTE, SILENT list): "The evaluator's prior outside a drive changed behaviour, and the PR doesn't say so."
3. **Can the growth-guard row go red (X12; apparent)?** A (claim 11): "The guard row can fail (red under `serve` no-op) but not by its subject"; A lists it among the six rows `serve` no-op reddens. B (style): the row "can't go red"; B (claim 11): it "can't fail under a per-leaf-guard mutant because its premise excludes the mode". Reconcilable if B's "can't go red" means "by its subject"; B's list of seven rows red under `serve` no-op is not itemised.
4. **Which tracker row holds each inherited gate red (apparent).** Kernel ε sweep red: A "open row on tesslie"; B "`work/nearpoint/a-cylinder-circle-and-a-chart-junction-escalate-in-band-at-1e-12`". Tess-lint baseline red: A "open row on GREEN"; B "`work/instr/main-red-the-baseline-census-sums-427802-…`". Both say inherited and filed; the names differ (possibly ground against directory).

Differences that are not contradictions:
- The verdict and the severity of X1 (section 1).
- Memory figures (X2) are on different drives: A serial plate 213 -> 225 MB and notch 75 -> 128 MB, "docm9 is still unmeasured"; B docm9 902 vs 670 MB, and "for a drive on the parallel path the RSS-lower claim held" (237 vs 364 MB). B measured what A lists as unmeasured.
- Content keys across boxes: A cites tour node 91 (content keys agree across boxes, the brackets cost entries); B measures the plate (18 of 18 content keys change across a split, the brackets are redundant) and calls node 91 "the author's one measured instance". Different fixtures.
- Why the Python census runs: A "the red sits in `test_binding_census.py`, which this PR edits"; B "the census runs only because this PR touches `pncad`" / "the PR's façade change trips" it. Both: inherited, unfiled.
- Differential sizes are in different units: A 340 comparisons (298 `drive()` calls + range searches + own rows) and 322 under forced duplicates; B 425 fast + 162/163 slow rows. Both: zero differences.
- `serve` no-op: A six rows red; B "7/12 rows, mine included".
- Census-exclusion mutant: A "exclusion off reddens the row"; B mutated the publish half only ("the reader-half is unmutated").
- Claim 2 coverage gaps differ: A names part instances, patterns, a deferring session under a store; B covered a ring pattern and parts/gather suites, and names the tour and ⊔ drives at many threads.

Coding judgements the counts or the tally are sensitive to:
- **X3 and X4 are split** (two key arms, two missing rows; B gives each its own MINOR and its own mutant, A writes both in m4 from one mutant). Coded as one, bilateral falls to 11.
- **X6 against X14.** A's n6 carries two things: the total follows the stronger key (X14, A-only) and the per-replay remainder is outside E6's letter (X6, shared with B's MINOR 6). Read as one finding "the total departs from E6", it is one bilateral with a NOTE/MINOR divergence and A-only falls to 9.
- **X7 is coded bilateral** because the substance (the behaviour) is in A's claim 3, though A raises it as intended, not as a defect. Coded by "raised as a defect" it is B-only (bilateral 11, B-only 6). Neither reading touches the tally: B's label is NOTE, by inspection.
- **X9 and X17 are split per doc site**, as in the format reference ("wakes the waiters" shared; "each computed once" A-only). Coded as one "stale store docs" finding, A-only falls to 9.
- **X23 is split from X3.** B writes it inside MINOR 3 as the cause; it is a distinct claim (a false premise in the header) that A does not make. Folded into X3, B-only falls to 4.
- **X15 and X26** both concern the shape report against the store dial but name different defects (a decision read once at construction; a silent degrade not visible on the verdict). Coded apart.
- **X13 (d)**: see section 5. Read as "not demonstrated on a schedule the code takes by itself", the tally would be none; the review's own mark is DEMONSTRATED.

Not coded:
- The two inherited gate reds neither review raises as a finding (kernel ε sweep at 1e-12; tess-lint baseline size); both report them inherited and filed (see 6.4).
- Each review's list of what it did not run or read, and its coverage blind spots.
- Author-reported deviations each review relays.
- B's remark that a timeout in the 20 s holder row leaks one blocked thread that dies with the process; both hold the row sound.
- B's "mesh budget: still in progress when I looked".
