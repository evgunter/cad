# Review of PR 8242 (`oneround/verdict-use`) at `87b91da01839c5aaa7baa3ecdd0dd973069fa881`

Reviewed: `git diff d64513badbbc 87b91da018` (36 files, +1648/−344, as the brief states). Review branch `oneround/verdict-use-review-1`; probes, mutant patches and one row to keep are on it (`review/`, `crates/topo/src/boolean/carrier_pair/review_probes.rs`).

## Verdict: APPROVE-WITH-FIXES

I could not move a decision: every converted reader takes the arm it took, by inspection of each, and the meter agrees where I re-ran it. The new panics are unreachable inside one Boolean by construction. What needs fixing is on the evidence and the record: the half of the key check that the row was owed for has no row (a surviving mutant), the reading-less gate lets three ordinary spellings through, what the token records of a reading is wrong for a given pair and inconsistent between its two producers, and two statements (the PR body's merge sentence, a row's "Red where") are false of the frozen head.

No glimpse of another review lane's branch, scratch, artifact or comment occurred. I did not re-read the PR's thread after starting; the PR body was read once, at the start.

**A disclosure about this branch, and a premise of the dispatch that did not hold.** I was told to create `oneround/verdict-use-review-1` from the frozen head. The branch already existed in my container, at `f707483bf`: the PR branch's tip AFTER the freeze, a merge of the frozen head `87b91da01` with the PR's base `ce5c177e96`. My `git checkout -b` failed on the existing name inside a chained command and I did not see it until the report was drafted. So (a) this branch's history holds `f707483bf` under my commits, and I cannot take it out without rewriting history; (b) I saw that a later push to `oneround/verdict-use` exists (that merge, nothing else on its first-parent line); (c) everything I ran with cargo before noticing ran on that merge. What makes the results carry: the PR's 36 files are byte-identical between `87b91da01` and `f707483bf` (`git diff` of the two over those paths is empty), every diff and `git show` I read named the frozen SHA, and the meter's two trees were worktrees at `d64513bad` and `87b91da01` exactly. I then re-ran, in a worktree at exactly `87b91da01`: the whole topo profile, mutants A, B and MG against it, MG against sweep, and my probe rows. The table says which tree each figure is from. Line numbers in this report are of the frozen head's files.

## What I executed and what I only read

**Executed** (debug profile, 4 cores, my own target directories; "the merge" is `f707483bf`, see the disclosure above):

| What | Tree | Result | Judged against |
|---|---|---|---|
| topo `ci` profile, whole | frozen head | 4660 passed, 0 failed (4665 with my five rows) | the PR body says "4652 tests"; the frozen head runs 8 more and I did not chase the difference |
| topo `ci` profile, whole | the merge `f707483bf` | 4659 passed, 0 failed | — |
| the PR's five new rows and its two edited split rows | both | pass | — |
| mutant A (every actor-side check dropped, five sites at once), topo `ci` whole | frozen head; and the merge | **all pass** (4665 of 4665; 4662 of 4662) | a row going red |
| mutant B (key check without "a face read over"; lineage inserting the accumulation's key), topo `ci` whole | frozen head; and the merge | **every row of the PR's passes**: on the merge, before my row existed, 4662 of 4662; on the frozen head 1 red of 4665, the row I added for it | a row of the PR's going red |
| mutant MG (glue's re-read condition forced true), topo `ci` whole | frozen head; and the merge | 1 failed: the PR's glue row | the PR's claim: confirmed |
| mutant MG, sweep `ci` whole | frozen head; and the merge | 15 failed of 3031 on each, every one at `ops.rs:6540`'s `unreachable!` | not claimed by the PR |
| mutant C (key check without the record; split mint on sector `k+1`), targeted 139 rows | the merge only | 21 failed: the verdict row and 20 split rows | both killed |
| six spellings planted past `unread-carrier-use.sh`, compiled, gate run | the merge only (the gate and the planted files are the PR's, identical) | gate green on all six | the gate's own statement of purpose |
| probe rows (seat, moved image, self pair, stale use) and the row to keep | both | pass, with the outputs reported below | — |
| token instrumentation over 40 rows | the merge only | as reported in m3, m4 | — |
| the two hosted reds, on the BASE `d64513bad`, at the hosted seed `0xe9458757271d7d24` | base | both red, same messages, same three mismatches | the hosted log of run 47444057212 |
| the committed meter (`apply-meter.py`, `run-tallies.sh`, `tally.py`) on sweep and step-import, at 1e-9 and 1e-12 | base `d64513bad` against the frozen head | 0 cells differ, 0 per-test buckets differ (C1) | the PR's first-meter figures |
| `unread-carrier-use.sh` and its selftest, `engine-leaves.sh` | the merge | green | — |
| `git merge-base --is-ancestor ce5c177e96 87b91da018` | — | not an ancestor | the PR body's sentence |

**Only read**: `editor-core`'s replay; `census.rs`' three readers; `shell_witness`; the split's callers; PR 7926's body; the README clauses; the hosted job log (step level, and its doc-test lines); the compile-fail doc tests (hosted log shows the three new ones `ok`; I did not run doc tests myself); `demos/` (hosted job green, not run here); the "fragments" rows the PR lists (not run individually); mutants "lineage answers member+1" and "`on()` checks nothing" (not re-planted). topo and editor-core tallies were not re-run. `boolean/mod.rs`, `ops.rs` and `census.rs` were read at the diff's hunks and their call paths, not whole.

## Findings

### MAJOR

**M1. The key check's "a face read over" half has no row, and the glue row says it has. DEMONSTRATED (surviving mutant), sure.**
`verdict.rs:146-151`. With `side.faces.contains(&face) &&` deleted (the check keeps "wears the record read" alone), every row of the PR's in topo's whole `ci` profile passes, the two key-check rows and the glue row among them (`review/mutants/B-…patch`; on the frozen head the one red row is the one I added for it). This is the half the work row assigns to this unit ("the use's key check (item 2) is what refuses a first verdict used over a moved face, and its row is this one"): under MG a first verdict is refused on the closure only by membership, since the closure wears the record read by construction. The PR's row for "always passes" goes red through the record half only (`verdict_rows.rs:74-78`: the "face it was not read over" it tries wears another record, so either half refuses it). `glued_pair_rows.rs:709-711` states "Red … where the use's key check passes a face the verdict was not read over"; it is not. A row that does go red is on my branch (`review_probes.rs`, `keep_a_verdict_is_no_use_on_an_unread_face_that_wears_the_record_read`: pass at the head, red under the mutant). Class: every "red where" sentence in the five new rows was written, not planted; I checked this one and the lineage row's (N-level, M5 below) and both are false in part.

### MINOR

**m1. No actor's check is pinned by a row. DEMONSTRATED (surviving mutant), sure.**
`fan.rs:250` (`on` dropped), `recl.rs:329` (`on` dropped), `mod.rs:2611` and `2649` (`settled` and `glued_use` restating the orientation with no key check), `ops.rs:6535-6538` (`of_result` checking the decided pair only): all five together, topo's `ci` profile is green (`review/mutants/A-…patch`). The only `should_panic` row calls `CarrierUse::on` directly, so it pins the helper and no caller of it. One mitigation I measured: under MG, sweep's profile goes red in 15 rows at `of_result`'s `unreachable!`, so that check is exercised by real Booleans and does stop a first verdict used over a closure; no topo row does this, and the PR does not cite sweep's.

**m2. The reading-less gate passes three ordinary spellings of a reading-less use and three of a reading-less or unbacked token. DEMONSTRATED (compiled, gate green), sure.**
`scripts/gates/unread-carrier-use.sh:31`. Planted in production code, compiled, gate OK (`review/probes/gate-plants.patch`): (a) `CarrierUse::restated_unread::<f64>(…)`, a turbofish on a function that is generic, which the regex's `restated_unread\s*\(` does not match; (b) `OneCarrierGlue::<T>::Given { aligned }.used_on(a, b)`, the wrapper the one counted site lives in, constructible anywhere under `boolean/`; (c) `<CarrierUse>::restated_unread(…)`; (d) `use Reading::Unread; Unread(r)`; (e) `Reading::Used(vec![ReadOn { faces, records }])` with hand-written keys, anywhere in the crate (`ReadOn`'s fields are `pub(crate)`); (f) `OneRecord::retiring(k, Vec::new())`. The script's "WHAT THE MATCHER CANNOT SEE" names renames and function pointers; (a), (b), (c) and (e) are none of those. The selftest plants none of them. The count "2 production sites" is therefore the count of two tokens' textual occurrences: the one `restated_unread` call sits inside `OneCarrierGlue::used_on`, which four acts call (`settled`, `glued_use`, `of_result`'s two arms), so a fifth act on a given pair adds no count. The gate does red on a removal (the diff is two-sided; the selftest's stale entry).

**m3. A token records a given pair's restated use as `Reading::Used`, "a one-carrier verdict the face-pair door read". DEMONSTRATED (instrumented), sure.**
`ops.rs:6561-6563`, `one_record.rs:88-96`. `of_result` wraps every use's keys in `Reading::Used`, and a `CarrierUse` does not hold whether it was a verdict's key check or `restated_unread`. Over 40 rows (`review/probes/token-probe-output.txt`), 16 of 179 tokens are built from `OneCarrierGlue::Given` and carry `Used`. The token's reading is the one thing "the one-record-per-set rule reads" (the `expect(dead_code)` reason), and it cannot tell a read pair from a restated one; `Reading::Unread` exists and is not used here.

**m4. `ReadOn` means two different things at its two producers, and its keys are not the token's. DEMONSTRATED (instrumented) for the Boolean, BY-INSPECTION for the run, sure.**
`one_record.rs:66-75` documents "the first on the kept record's side". `run_token` (`one_record.rs:594-597`) writes kept first. `CarrierUse::read_on` (`verdict.rs:226-231`) writes A's face first whatever is kept: the two tokens in the sample whose census kept B hold the retired side first. Its records are operand keys, each in its own arena, while the token's `kept` and `Retired.record` are result keys (B's bridged through the graft): 52 sampled tokens hold a `ReadOn` record that is neither of the token's two keys, and where they do coincide it is two bricks' arenas numbering alike (`SurfaceKey(7v1)` of A and of B). `Reading::Used` holds one `ReadOn` per operand face moved and `moved` holds result fragments, with nothing tying a fragment to its reading. Nothing reads the field, which is why nothing caught it.

**m5. `used_on` passes a body the verdict was not read of. DEMONSTRATED (three probes, public calls only), sure that it passes; likely that it matters only to a downstream caller.**
`verdict.rs:141-157`. (i) A verdict read through `seated_pair_decided` with one body seated flush is a use on the two bodies at rest, where the door reads the pair `Apart`; `surviving_copy` then keeps a copy. (ii) A verdict read on two bodies is a use on `transform_rigid`'s image of one, seven units away, which keeps its face and surface keys. (iii) A use kept past a record's move passes `on` (faces only; `CarrierUse` is `Copy` and its `records` are read by nothing but `read_on`). The verdict holds a region "in the reading's frame" and neither the frame nor which body; `used_on` is `pub` and its doc says "wears, now, the record read on it". Inside the crate the glue reads at `Seat::own` and uses on the same operands or their clones, so I found no production path; the replay (`editor-core`) reads only `relation()` and `margin()`.

**m6. What the unit built for the token's reading will be torn out under the answer already given. BY-INSPECTION, likely.**
`work/oneround/a-uses-mint-…md`, in the copy on the PR's base `ce5c177e96` (the frozen head's copy predates it), records Ev's answer of 2026-12-04 (the act runs at the door): the token "is minted by the rule's readings at the door", a fold step has no given one-carrier decision, `of_result` "goes or stays as a key-only identification". PR 7926's reading is one moved face against a candidate RECORD, the kept side's faces unread. `CarrierUse` (`faces: [FaceKey; 2]`), `ReadOn` (two faces, "the first on the kept record's side"), `SameCarrier::used_on` (needs a face on each seat) and `Reading::Used(Vec<ReadOn>)` are all two-face shapes this unit built; `ReadSide.record` is a bare `SurfaceKey` with no member, where a set's kept record is a member's (`MemberRecord`). Item 0's "the type holds the rule's reading without being rebuilt" is true of `SameCarrier`'s fields read loosely (a seat's face set may be empty, the region is one ball per verdict, so one verdict per moved face would do) and of `OneRecord { kept, retired }`; it is not true of anything that uses them. No mint can make a verdict with an empty seat, `used_on` could never return a use on one, and `records()` documents "the surface record each seat's decided face wore" for a seat with no face. So for the seat-with-no-faces claim: today's shape with the rule's words on it.

**m7. The lineage row cannot see a key taken from the wrong arena. DEMONSTRATED (surviving mutant), sure.**
`nary.rs:319`. With `(member, face.surface)` (the accumulation's key) in place of `(member, worn.surface)` (the member's), the row passes: its three cubes are built alike, so every arena numbers its records alike. The row's doc says "Red where the lineage … takes a member's record for another's by its key". It pins the member index and today's fixture. Beyond the row: `records()` answers "the records worn by the member faces a wearer descends from", a set in which the description kept and the records retired onto it are not told apart, and from which a member whose face the lump dropped is absent though the pass judged it one carrier with the set. Whether that is what the door-act needs I could not tell (unsure); the row does not show it either way.

**m8. Two statements are false of the frozen head. DEMONSTRATED, sure.**
(a) PR body, "No decision moves": "The branch has since merged `oneround/ev-sector-bound` at `ce5c177e96` (main `53807c4ce8`)". `ce5c177e96` is not an ancestor of `87b91da01`; the head's merge base with that branch is `d64513bad` and it is 113 commits behind, as the brief says. The sentence is true of the branch's later tip `f707483bf` (the disclosure above), so the body describes a commit this review was told not to read; of the frozen head it is false. Its substance survives a check I ran: those 113 commits change 175 files, none of the PR's 36, and add no reader of the verdict types that my pattern matches (`SameCarrier|PairVerdict|carrier_pair_decided|OneRecord|face_alignment|…`; blind to a reader through a renamed import, which the hosted lint job's compile of the merge covers). (b) `glued_pair_rows.rs:709-711`, M1 above.

**m9. `[topo.one-record.token]` now says each retired record holds "the reading that decided it"; for two of the readings the same diff names, nothing decided it. BY-INSPECTION, sure of the falsity, unsure of the status.**
`crates/topo/README.md:2052-2056`. Sentence by sentence against the base: "the record left" → "each record it retires onto it" describes a shape the base code already had (`others: Vec`); "its moved set" per record describes the code change; "and the reading that decided it" is new content about what a token must hold, and is false at the head for `Reading::Unread` (no reading, by its own doc) and for a given pair's `Used` (m3). The module doc repeats it (`one_record.rs:6-9`). Unchanged and already loose at the base: "The deciding reading mints a token" (the result's lowering and the merge's run mint them) and "The verdict is read once" (the glue reads twice where it moves more than the decided face). Nothing in `[topo.homes]` is made false: the new engine items are `pub(in crate::boolean)`, `one_record.rs` names no engine type, and `engine-leaves.counts` moves DOWN by one (`boolean/mod.rs` 143 → 142: `VerifiedGlue.one_carrier` went from `pub(crate)` to `pub(in crate::boolean)`). On status, a correction to the brief: PR 7926's body calls the three `[topo.one-record]` clauses "agent text that landed with PR 6505's code and was not put to you"; my `git log -S` on the clause finds only a merge commit in this shallow history, so I found no ratification of this clause.

### NOTE

**n1. C4 holds by construction, and does not need the "faces are not split" correction. BY-INSPECTION, likely.** The glue is read on the operands a Boolean is handed (`ops.rs:1578`), `settled` uses on those operands, `glued_use` on their clones, `of_result` on the same pair with the kept side stored in the pair and the moved closure a function of the body and that side (`glue.rs:101-113`, `mod.rs:1836-1842`), so its census is the glue's. A fold step's glue is `Given` (`glue.rs:316-341` returns before any pair is decided), whose "check" is that two faces resolve. A fragment that took a new key misses the map and reads `None` at base and head alike; one that kept its key wears its record. So the census of 21k sector faces is not needed for the claim, and I did not establish it: `pair_search` runs before `insert::mint_plans`, and I did not read every operator that runs before it. `face_alignment`'s panic has one production caller (`rules.rs:270`), which passes the star and `k` it is iterating and the reach it built from `star.vertex` (`rules.rs:197`) and that sector's face, so the mint's check cannot fail there.

**n2. The failed-check message is wrong for a given pair.** `mod.rs:2650`: "the verdict the glue read on … is no use" is what a `Given` pair whose face does not resolve would print, and no verdict was read.

**n3. `OneRecord::retiring` and `Retired::read_by` are the struct literal as two functions.** They check nothing: no retired record, a retired record equal to the kept one, two entries for one record with different `charts_agree` (the first wins, `one_record.rs:171-176`), a moved face that does not wear the record, a `Used` with no keys. "No struct literal outside the module" is true to the letter; who may build a token is unchanged (anything in the crate). The other row owns the mint; this is recorded so that row does not inherit the claim.

**n4. The compile-fail rows are specific enough, with one blind spot.** A wrong path, a renamed function or a lost import raises another code and turns them red. A single field made `pub` would not: the remaining private fields still raise `E0451` (`aligned` made public on `SameCarrier` would let a holder flip a read verdict, with the row green).

**n5. Shells act on one pair's use for many pairs' faces.** `shell_witness.rs:206, 319, 355`. `ShellVerdict::On` keeps the first settled pair's use and `on_kept` drops or keeps a whole shell on it; the pair it names is one of the pairs, not the faces acted on. The tables (`surviving_copy`, `lump_keeps_one`, `eq15_3_lump`, `LumpPosture::of`) read `aligned()` and nothing else, for no particular faces. Disclosed under "Corrections to the row"; not scheduled anywhere I found.

**n6. What still acts from the verdict or a bool.** My sweep (`\.aligned\(\)` and `\.relation\(\)` over `crates/*/src`; blind to a destructured field and to `matches!` on `PairVerdict::One(_)` alone, of which `glue.rs:212, 227` and `in_plane.rs:160` are instances): the census's three readers record rows for two faces from `verdict.aligned()` directly (`census.rs:7002, 7150, 12566`); `GluedPair::class` (`mod.rs:1785`) turns the verdict into the class every later stage glues by; `of_result` computes `charts_agree` from `glue.aligned()` before any key check (`ops.rs:6524`); the merge acts on `carrier_pair_relation` (its own row).

**n7. The scalars the generic types admit.** `SameCarrier<T: Real>`; the mint needs `ScalarLanes`. One sentence each, as the tree stands: at `f64` the region is the ball the reading consumed and the margin a value; at `Interval` the region is an enclosure of that ball; at `Dual<_>` the region carries derivative channels of a ball nothing differentiates a verdict by; at `Sym<_>` likewise symbolic terms. For `Probe` (`k_stats.rs:2316`, `Real` and not `ScalarLanes`) the signature admits a `SameCarrier<Probe>` that no mint can make: a scalar with no sentence. The docs give no sentence for any of them.

**n8. C11.** The unit does not newly lean on PR 7634's sentences. The split mint's lever is the face's reach from the vertex, as before; what the diff adds (the normal is the star's at the reach's vertex and face) enforces the older sentence "any point is sound provided the datum and its lever are read at the same one". The census readers and `sectors.rs` change types only. One place the unit sits against the letter of sentence 2's middle clause ("A verdict used over more or less reads the extent it is used over"): `of_result` uses a verdict read over the ball of the decided faces and the closure on each moved face singly, which is "less". That is sound for a Zero and is what PR 7926's replacement sentence says; the base's sentence, read literally, forbids it.

**n9. Hosted run 47444057212, read at the step level.** `test (kernel)` fails in the step "test (the slow-set tests this diff adds or edits)": 68 run, 66 passed, 2 failed, the two names the PR gives, with the messages it quotes; the three whole-workspace passes before it are 13987 passed each. The three new compile-fail doc tests are `ok` in the doc step. Both reds reproduce on `d64513bad` here at the hosted seed, line for line. The two rows said to sit near 0.2 s: hosted 0.011 s and 0.05 to 0.06 s (bar 0.25 s); here, debug and under load, 0.19 to 0.38 s and 0.32 to 0.33 s.

**n10. The four analysis files would land on main**, beside 28 files already under `analysis/` there. `apply-meter.py` anchors on one line of `k_stats.rs` and asserts it; it is not runnable against a tree where that line moved.

## The claims

**C1. No decision moves.** Not falsified. Each converted site read for another arm: the census's `match relation { …, _ => {} }` became `if !aligned / else` over a value that was never `Distinct`; `shell_witness` compared whole verdicts that were one bool and now compares `aligned()`; `attach.rs` reads through accessors that compute what the fields held; `run_token` retires per record what the run retired as one set (the union is the same closure); the split mint reads the normal from the sector it read it from. New behaviour is panics only (n1) and one unreachable `Stale` (style S7).

The meter: it counts classifications through `k_stats`' one body, by (predicate, scalar, outcome), summed over the tests both sides name. It cannot see: a key check (every decision this unit adds is one); a margin, a region or the faces read, where the sign is equal; a decision that moved between two tests, or +1 in one and −1 in another, since cells are summed before they are compared (the per-test breakdown is printed only for cells that already differ); two tests of one name in two binaries, which share a bucket; a test only one side runs. Production does not read a new star: `rules.rs:270` passes the star it already held.

On sweep and step-import: the first meter wrote a rayon worker's tally only if the worker ended, so those decisions were not compared. I re-ran the committed meter on both crates, base `d64513bad` against the frozen head:

| ε | crate | decisions, base = head | cells | cells that differ | tests | per-test buckets that differ | of which on worker threads |
|---|---|---|---|---|---|---|---|
| 1e-9 | sweep | 106 055 643 | 4473 | 0 | 4920 | 0 | 1 730 115 |
| 1e-12 | sweep | 108 563 208 | 4479 | 0 | 4913 | 0 | 1 735 230 |
| 1e-9 | step-import | 4 955 493 | 1186 | 0 | 488 | 0 | 47 919 |
| 1e-12 | step-import | 4 912 059 | 1190 | 0 | 486 | 0 | 44 532 |

Each figure is judged against the PR's first-meter one, and in all four the PR's total is mine less the worker-thread decisions to the unit (106 055 643 − 1 730 115 = 104 325 528, and so on): the first meter lost exactly the workers' tallies, about 1.6% of sweep's and 1% of step-import's, and lost them alike on both sides. So the first-meter "0 differ" was evidence about the 98% it counted and none about the rest; with the committed meter the rest is equal too. "Per-test buckets" is a comparison `tally.py` does not make (each test's tally compared with its own, which closes the cancellation between tests); it is equal as well (`review/probes/meter-rerun-sweep-step-import.txt`). What stays unseen is what no count of signs can see, listed above.

**C2.** The check passes exactly what its text says and no more than keys can say: seats swapped, a face read over on the other seat, and a face on a new record are refused (the PR's row; mutant C's first half). It does not refuse a closure face the verdict was not re-read over IN ANY ROW (M1). It passes another body with the same keys, a seated reading used at rest, a face against itself, and a use kept past a record's move (m5). A seat with no faces: no mint makes one, and no use could be minted on one (m6).

**C3.** Types converted everywhere listed. `on` is called at two sites (`fan.rs:250`, three lines after the closure that minted the use on those faces; `recl.rs:329`, on the record's own two sectors); the tables and the shells take the type and read the orientation (n5). `glued_use`'s `None` is only "same operand twice" or "no record under these keys"; a failed check panics, never skips. Unpinned: m1.

**C4.** n1.

**C5.** m2. `OneCarrierGlue` is a projection of `GluedPair::origin` (the verdict cloned out), and the verdict then lives twice per pair: in `Glue.pairs` (which `of_result` reads) and in `VerifiedGlue.one_carrier` (which `settled` and `glued_use` read), in step by construction at `verify_glued_contacts`. `ReadOn` is `CarrierUse` without the orientation and without the private fields: the dependency runs boolean → root (`read_on` builds it), so the copy the token holds is the one anything in the crate can write.

**C6.** Every moved fragment reaches the token through `lowered_faces` of an operand face in the census's moved set, each of which the use was checked on, and the pre-existing closure check refuses a fragment outside that lowering; I found no way for a fragment to arrive under a reading over a face it is not part of. The token does not record which reading covers which fragment (m4), can be built with a moved set and readings that disagree or with no retired record (n3, m2 (e), (f)), and by anyone in the crate. Item 0: m6.

**C7.** m9.

**C8.** m7. By key, never by value: yes. A record worn by no face answers `None`; a split face's fragments share a member face; a merged face unions its sources; a dropped copy is absent. Unread production code with one row that cannot see its likeliest defect is not the state I would land.

**C9.** The margin travels in the verdict: confirmed by sweep (`MarginDiag` beside a verdict in `boolean/mod.rs`: none left; `Glued::OneCarrier { verdict, kept }`). No public constructor, `Default`, `From` or public field on either type; `SameCarrier` is `Clone` and `used_on` takes `&self`, so one verdict mints any number of uses, which is its design. `used_on` is public and a downstream caller can mint a use for a body the verdict was not read of (m5) and hand it to the public tables. Scalars: n7.

**C10.** M1, m1, m7, n4; mutant C killed; MG confirmed. Each `should_panic` row: there is one, and it is red for the stated reason at the helper only.

**C11.** n8. **C12.** n9, n10, m8 (a).

## Spec deviations

**Reported by the author:** glued faces are not split before the actors read them; `carried` became a use's mint; `VerifiedGlue.one_carrier` holds the verdict or a given orientation; a shell is kept on one pair's use; sweep and step-import tallies are first-meter figures; the token's reading and the record lineage have no reader; the test merge door's `Reading::Unread` is not counted.

**Silent:**
- Item 6 asks for ONE reading-less mint, "used at exactly its sites and counted". There are two spellings; the second (`Reading::Unread`) is not a use and never passes through `CarrierUse`; and the counted site of the first is a helper four acts call (m2).
- Item 3 has each retired record carry "its own reading"; a given pair's is recorded as a read one (m3).
- S-9 asks that "the mint takes the normal from them" (the reach's face and vertex). The mint takes a star and an index from its caller and panics where they are not the reach's. The PR body describes this accurately; the row's letter is not what was built.
- Evidence owed: "a row that goes red when the key check always passes (the second review's mutant MG)". The row for "always passes" exists; the half MG needs has none (M1).
- The PR body's count of topo's profile (4652) is not the frozen head's (4660).

None of the reported deviations has a scheduled follow-up that I found for the shells (n5); the rest are carried by the two parked rows.

## Style

Questions exercised: **Q1** (prose sweep and a data sweep over the touched files), **Q2**, **Q3** (by planting), **Q4**, **Q5**, **Q6**, **Q7**, **Q8** on `verdict.rs` and `one_record.rs` whole. Q8 was NOT done on the largest files touched (`boolean/mod.rs`, `census.rs`, `ops.rs`): hunks and call paths only.

**S1 (Q1). The fix mints the defect it closes.** The second review's S-5 was "verdict and margin travel three ways". After this diff the keys of a use travel as `CarrierUse` (private, checked) and as `ReadOn` (crate-writable, unchecked, two seat orders: m4), and the verdict is held twice per pair (`Glue.pairs`, `VerifiedGlue.one_carrier`). S-4 was "the typed verdict is turned back into the bare relation"; the token now turns the typed use back into bare keys at `read_on`. Sure of the shape; the class is "a typed value lowered to plain data at a module boundary", and I would look at every `pub(crate)`-field struct the root holds on an engine's behalf.

**S2 (Q1). The orientation-to-class mapping is written three times in one file by hand**: `GluedPair::class` (`mod.rs:1785`, aligned → `Continuation`), `one_carrier_glue` (`mod.rs:1808-1811`, `Rest` → `false`, `Continuation` → `true`), and its `Bare` arm (`relation == SameOriented`). `SameCarrier::relation` and `CarrierUse::fixture` hold the fourth and fifth (bool ↔ `CarrierRelation`). Likely.

**S3 (Q5). `CarrierUse`'s doc says a merge's run is restated through `restated_unread`** (`verdict.rs:166-169`). It is not: `run_token` writes a `ReadOn` literal and no use exists. `run_token`'s own doc says "a use restated with no reading" (`one_record.rs:533-535`). Sure.

**S4 (Q5). `SameCarrier`'s doc promises a reading no code makes**: "one record read against another over the faces of one seat alone is a verdict of this type as well" (`verdict.rs:43-46`), under a module doc whose first line is "decided one carrier over both of them". Sure.

**S5 (Q2). An invariant argued in prose at five sites and enforced by none of them**: "nothing moves a record before the result's act" (`mod.rs:2596-2601`, `2630-2635`), "every caller reads the reach of the sector it reads" (`parallel_face.rs:196-199`), "an actor is handed the use of the pair it acts on" (`verdict.rs:211-212`). Each is the reason a panic is unreachable, each is true today by the callers' shape, and mutant A shows no row would notice any of them stop being true. Likely worth one row per actor that hands it the wrong use.

**S6 (Q7). A use carries two faces and two records to actors that read one bool.** Outside `on` (two sites) and `read_on` (into a dead field), every consumer reads `aligned()`. `CarrierUse::records()` and `faces()` are public and read by tests only. Four of the six fixture sites state a use on null keys (`CarrierUse::fixture`: `FaceKey::default()`), so those rows exercise the type with keys that mean nothing. It is not how I would have done it: either the tables take the orientation and the type guards the two real acts, or the keys are read. Unsure which the author intends once the other row lands.

**S7 (Q5, Q3). `run_token` documents and codes a `Stale` refusal it cannot reach** (`one_record.rs:537-540, 586-593`): `record(self, f)` calls `proven_face` on every face of the run first, which panics on a face that does not resolve; `kept_face` and `f` are both faces already proven. Sure.

**S8 (Q6). Three measurements with no guard at the claim site**: the 21k sector faces "each an at-rest operand face" (PR body only; n1 says the claim does not need it), the tallies (four files, no register re-takes them), and "two production sites" (guarded, by a matcher with the holes of m2). Sure for the first two.

**S9 (Q3). The glue row asserts what the mutant it names changes and nothing the Boolean does with it.** It stops at `decided_glue`; no topo row runs a Boolean whose token is checked over more than the decided face (MG is red in exactly one topo row, and in 15 of sweep's through `of_result`). A finished plane body cannot be such an operand, so the topo row would be a curved one. Likely.

**S10 (Q4). The premise "`SameCarrier` is `Copy`/`Eq`" is gone and its citers were swept**: I found no production `==` on `Coincident`, `PairRecord` or `SettledPair` whose meaning changed (`coincident.dedup()` compares uses minted on the same keys; `fan.rs:816` is a row). Recorded as a clean sweep; pattern `Coincident::|\.by ==|== Coincident`, blind to a derived `PartialEq` on a struct that holds one.

**S11 (Q2). Length as evidence.** The PR body is about 3,000 words for a change it describes as moving nothing; its longest sections defend the two things this review found weakest (the fragments census, which the argument does not need, and the reading-less count). Unsure it is a problem; recorded per the lane's stance.

**S12 (Q7). `#[expect(dead_code)]` eight times** (`one_record.rs:56-62, 80-86, 91-94, 106-109, 112-115`; `nary.rs` three more) for data whose meaning its producers already disagree on. Landing a write-only field is how m3 and m4 got in unobserved. Likely.

## Ratings

- **Idiom and structure: 3/5.** The verdict and the use are cleanly private and singly minted; the token boundary erases that into crate-writable keys with two conventions (m4, S1).
- **Test quality: 2/5.** Of the five new rows, two state a "red where" that a planted mutant passes (M1, m7), and no actor's check has a row (m1); the rows that work (mutant C, MG) work well.
- **Doc and comment honesty: 2/5.** One false sentence in the PR body, one in a row, one in the README clause, two in type docs (m8, m9, S3, S4), in a diff whose prose is otherwise precise about what it does not build.
