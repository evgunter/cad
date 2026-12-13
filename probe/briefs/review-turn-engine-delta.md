# Delta read: turn-engine (PR 9101)

You read the FIX PASS of a unit whose full single review is done. The reviewer who wrote that review cannot continue, so you take its place for the delta read. You are not re-reviewing the whole unit, but you may read anything the fixes touch or rest on.

**First read `docs/prompts/reviewer-style-lane.md` in full.** It is the standing second half of every review.

**Range: `4d42488e6eb..0e4d01e0a42`** (the review read `4d42488e6eb`; the branch had already moved to `95fe0bd2d5`, which the review also read in part — see its m5) on `boxfinish/turn-engine`. The head is frozen: `git fetch origin boxfinish/turn-engine && git checkout 0e4d01e0a42`.

Below, in order: the review report, the orchestrator's ONE fix list to the author, and the author's fix report, all verbatim.

## What to answer

1. **Each item on the fix list.** Is it TAKEN as stated, or is the author's different form at least as good as the letter? Where the item was a defect, show the fix with a mutant or a row that goes red without it (DEMONSTRATED), or say BY-INSPECTION. Check every ARGUED item's argument.
2. **The merges in the range.** What did each write beyond the automatic merge? `t=$(git merge-tree --write-tree M^1 M^2 | head -1); git diff $t M`. A merge that re-wrote reviewed code is part of what you read.
3. **Does the fix pass mint a fresh instance of what it closes** (the style lane's last stance bullet)?
4. **The hosted run on the head, read at the step level** (the jobs API's step conclusions, not job names). Name each red and whether it is red on main.
5. **Anything the review report raised that neither the fix list nor the author's report addresses.**

## Rules

- Verdict on the ladder: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS.
- Findings are MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION, plus a `## Style` section with sure / likely / unsure.
- Report in ≤150 lines.
- A row worth keeping is pushed to `boxfinish/review-turn-engine-delta`. Give it a doc line saying what it pins and which mutant reds it.
- Use a private `CARGO_TARGET_DIR` outside the checkout, and a private scratch directory; never the session scratchpad.
- Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end a turn with a build, a test or a wait still running.
- Send one line with your time estimate within ten minutes, then ONE report, both with the `send_message` tool of the claude-code-remote MCP server to session_id `session_013QoYWYDafoXFXBkoDoWM5w`. Load the tool with ToolSearch if it is not listed.
- GitHub is `gh api` REST only, for reading. No Co-Authored-By trailer, no model names, no email addresses or personal identifiers anywhere.

## The review report

===== 2026-12-13T05:59:22.286Z (12773 chars)
review-turn-engine REPORT. PR 9101 at frozen head 4d42488e6eb (the branch has since moved to 95fe0bd2d5; see m5).
    
    VERDICT: APPROVE-WITH-FIXES. No MAJOR. The branch is the old `first_turn` on every pair the suite compares, no leaf changes class, and the author's counts re-take. The fixes are rows the ruling's own boundaries lack, four false sentences, and one constructible class change the ruling should own or exclude.
    
    ## How it was measured
    One instrumented build of the frozen head: the merge base's `first_turn`, `first_difference`, `path_in` and `turn_at` ported verbatim beside the head's code and compared on the same inputs at every `compare`, `diff_verdicts`, parting-rung and `turn_at` call; 13 mutants switched by an env var. Run over editor-core's fast set (3338 with my 4 rows), the parity test (38), `witness_premises_rows` (3) and the rest of the slow set (655): 4034 tests, 14,500 `compare` calls.
    
    ## Claims
    1. One walk: holds for naming (BY-INSPECTION, grep). Callers of `compare`/`compare_at`: `diff_verdicts`, the parting rung, `turn_at`, `lanes_at_the_nominal`. `eval/store.rs` `Duplicate::check` is equality, not the question. `geom-brep/src/locus_certificate.rs:239` does name ("first verdicts apart") by its own walk, of one support re-derived: a naming, out of editor-core's reach (NOTE n6).
    2. Branch = old `first_turn`: DEMONSTRATED, 0 mismatches of 14,500 calls; parting rung 0 differences; resolver flips differing 2, both (Ok, Failed): the author's row and `m4_pr4_diff::failure_transitions_surface_as_status_rows`, which names `extrusion_normal_component` Positive→Zero at the extrude whose depth was zeroed (true). `DIAGNOSIS_DIGEST`: `m4_pr4_ci::diagnosis_corpus_is_golden` green unmutated, red under my M8.
    3. Checks part: my hand pairs all read as ruled (rows pushed). Two edges are not as a reader would expect: m3, n2.
    4. Drive: classes changed 0 over 1167 node readings; named differently exactly the 2 leaves of `a_flip_on_a_body_with_a_round_hole_is_refused_named` (`dihedral_sign` check alone → `bool_point_in_solid_denom` choice, then the check) plus the author's row. Re-taken, agrees.
    5. Failed node: a failure with no turn reads branch `Parted(Ended)`; neither resolver reader takes `Ended` (flip and mark only), so nothing false is said. 256 (Ok, Failed) drive readings, all the same as base. The tracker note is accurate: only `verdict_summary` and `VerdictVector::of` read `NodeResult::verdicts()`. n3.
    6. `Parted`: 34 constructions (2 unit, 32 `a_tilted_cut…`), all (Ok, Ok), 0 failed or poisoned nodes in the leaf: agrees. I found no path with one run failed or poisoned (BY-INSPECTION of `classify_replay`: a failed node either turns, which makes the leaf a FlipCrossing, or bisects; a poisoned node needs such an ancestor). 10 node-level (Ok, Poisoned) readings exist, all inside flip leaves.
    7. Parity: 38/38 green, pins unmoved; the comparison is the same `compare_at` on the witness and the leaf. The choice of node is a second copy of `difference`'s row walk (Style s2).
    8. Mutants: below.
    9. Sentences: m4. Greps for `first_difference`, `path_in`, `Difference`, "along the whole record", "same passes at every scalar": clean in `crates/`, `docs/`, pncad-py; the remaining hits are tracker history.
    10. Surface: `FlipSet`/`NodeVerdictDelta` unchanged; pncad-py exposes no turn, stubs and tags do not move (read, not run: the hosted python job was skipped). n5.
    11. Side reader: true BY-INSPECTION (`cast_aims` runs whole under one `checking`, a set-aside ray passes to the next). Over the suite: 0 times; all 18 real check turns are `dihedral_sign`. Filed nowhere: m6.
    12. Gate: n4.
    13. Tracker: n7.
    
    ## MINOR
    m1 (DEMONSTRATED, sure). Ruling 2's core has no row on the frozen head. Mutant "the checks read on past their first difference to the next turned check" and mutant "the stretch one choice longer" pass every author row and the whole fast set, parity and witness rows; only my rows go red. The author's row sees whole-record (M4) and one-short only.
    m2 (DEMONSTRATED, sure). Which walk `Parted.step` counts along is unpinned. Mutant "the drive's step read off the branch's parting": green everywhere, while the step moves on all 32 real `Parted` leaves (1715→4, 865→9, 2965→1254; `a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip` asserts a count only). `drive::tests::a_parted_record_…` pins two cases where both walks give one number. Ruling 5 is a doc with no row.
    m3 (DEMONSTRATED, likely a ruling gap). A check on the other side of a choice reads as a turn. old `[check k+, choice a+]`, new `[choice a+, check k−]`: base whole-record `Parted{step 0}`, choices agree → `Parted`. Head: branch Agree, checks `Turned(k)` → `FlipCrossing`, and in the failure arm a failed node settles instead of bisecting. The same value says `first = step 0, check k against choice a`. A Parted→flip class change, constructible only; 0 of 14,500 calls in the suite have a check turn where the whole record does not turn there. "Read by the same rule as the branch" licenses it; `FlipEvidence` ("the first check answered otherwise") and E6 ("a decision answered with the other sign") do not obviously. Not pushed as a row: I would not pin it either way without a ruling.
    m4 (BY-INSPECTION, sure for a,b; likely for c,d). Sentences false on the head: (a) `VerdictFlip`'s doc, "the first choice its two runs take differently": `Comparison::checks` holds one for a check. (b) `Parting`'s doc, steps "along their choices and their choices' candidates": the checks' parting counts along checks. (c) `diff_verdicts`: "Such runs part rather than turn": the note this diff adds to the two-lanes row says a same-named skip reads as a turn. (d) `RunStatus::Ok` "has a verdict log", as if a failed node had none.
    m5 (DEMONSTRATED, sure). The PR body describes 95fe0bd2d5, not the frozen head. On the frozen head `witness_premises_rows` is unedited (it passes under M1), so the one real-data naming change has no row; and `Parted.step`'s doc names no construction site. Both arrive in the later commit. For the delta: its new assert passes when no node turns both a check and a choice, so it needs the premise asserted.
    m6 (BY-INSPECTION, sure). The side-reader note lives in the PR body and the report only. No `work/` row holds it and nothing ties it to PR 8457 or `the-foots-gap-…-outside-the-reader-door`.
    
    ## NOTE
    n1 (DEMONSTRATED). Unseen mutants: `Comparison.length` taken from the new record (it feeds only the unreachable "records equal, standings differ" arm). Standings swapped in `compare_at` is seen by `m4_pr4_diff` alone; no drive or parity row reads them.
    n2 (DEMONSTRATED, unsure it matters). A candidate with one site and item handed to a check in one run and a choice in the other: `first` is `Some` with `old == new`, since the role is compared and then dropped from `FirstDifference`. The base read Agree. 0 in the suite.
    n3 (BY-INSPECTION, likely). A node failed in both runs can now carry a flip in `FlipSet` while `VerdictVector` and `diff_summaries` see two equal empty rows: the two notions can disagree for a reader of both. No current reader does.
    n4. Hosted run 49059960516 on 4d42488e6eb, success. Ran: change filter; lint (fmt, clippy all-features, rustdoc, gates, tracker lint); test (app), scope editor-core, test-utils, gate-features(-app): 3409 default-eps, the eps rows at 25 tests each, doc-tests; slow set: the 38 parity rows and nothing else; demos (tour + wild, tour walk at 1e-12). Skipped: python suite, interval, sym instrument, viewer app, tools, mesh, step export, corrupt input. Closure run 49059960641 green (job level only). `name_depth::a_chain_of_unions…`: NOT reproduced: PASS in 4.5 s on the base tree and on the head here, at CI's profile. It is in the slow set, so the PR gate never runs it (0 hits in the hosted logs). I did not try opt-level 0. Local reds here: 2, both GREEN's (polygon-close, m10_5 band-costs).
    n5. One sentence per type. `Comparison`: two records compare as branch, checks, first difference, old length; public fields, so inconsistent values are constructible, and m3 shows the engine builds one. `NodeComparison`: two standings and the records' comparison where both hold one. `FirstDifference`: a step and each run's entry, role-less. `RecordStep`: a decision (with role) or a candidate (without). Read only by tests: `first_turn` (still at the lib root), `FirstDifference.old/new` and `RecordStep` (the drive reads `.step` alone).
    n6. `locus_certificate.rs:239`, above.
    n7. The unit's row says "## Closed (PR 9101)" under `status: dispatched` with no `closed:` date (unsure of the convention; lint is green). The two-lanes note's "the designers … weighed it and chose the filter" I did not verify beyond the fork files mentioning the skip.
    
    ## Deviations
    Reported: `Lanes { vectors, first }`: fine, the same `compare_at`. Silent: the whole-record walk now compares a candidate's role (n2); the PR body ahead of the frozen head (m5).
    
    ## Rubric
    Idiom/structure 4: one value, three projections, 0 behaviour drift measured; `stretch`'s counting closure and `Vec&lt;Turn&gt;` of at most two are awkward.
    Test quality 3: the row is good on four plantings, but the checks' two boundaries and the step's walk were unpinned (m1, m2).
    Doc honesty 3: the four listed changes are true; four neighbouring sentences are not (m4), and the body outran the head.
    
    ## Style
    Exercised Q1 to Q7; Q8 partly (vdiff.rs read in most parts, not strictly end to end; drive.rs only around the unit). Q1/Q2 prose sweeps over the five touched files: no hit.
    s1 (Q1, sure) `vdiff.rs` `compare`: "the first index where two sequences differ, or the shorter's end" is written twice in the function that closes a duplication, inline for `first` and again in `first_of`.
    s2 (Q1, likely) `test_support.rs` `lanes_at_the_nominal` and `drive.rs` `difference` each find the rows of two certifying vectors that differ, by two spellings (index find; zip and two chains). The PR body discloses it; nothing shares it.
    s3 (Q1, likely) `drive.rs` `difference` takes a node's two standings from the vectors' rows while `compare_at` returns them as `NodeComparison.standings`, which `turn_at` drops.
    s4 (Q7, likely) `Comparison.length` is a public field for an arm the author measured unreachable; `Parted.step`'s doc states two meanings no run can produce.
    s5 (Q5, likely) `FirstTurn` and `Parting` are named and documented for the branch and now carry the checks too; `FlipEvidence::turns` says "in evaluation order" while a node's choice is now put ahead of an earlier check.
    s6 (Q3, sure) the parity test's `assert_eq!(theirs == ours, lanes.first.is_none())` can fail only if `lanes_at_the_nominal` is wrong about its own construction.
    s7 (Q4, unsure) class: sentences about "the flip" that assume a choice. I checked vdiff.rs and drive.rs; `eval/mod.rs:1434` and the resolver's diagnosis docs are where I would look next.
    s8 (Q6, likely) the side-reader finding and `VerdictVector::of` reading `record_in` are disclosed and unscheduled.
    
    ## Executed
    Differential and mutants as above; M1–M5 the author's (M1 row; M2 row + `props_verdict_shapes::checks_trading_signs…`; M3 row + `a_node_that_fails_on_a_decided_answer…`; M4 row; M5 nine parity documents); mine: past-first-difference (my row only), check candidates into the branch (`props_verdict_shapes::a_check_scoped_query_parts_nothing`, `resolve_piece_ladder::a_parting_at_no_mark…`), choice candidates dropped (14 rows, the diagnosis golden among them), stretch long (my row only), stretch short (author's row), standings swapped, length, step walk. `name_depth` on both trees. Hosted jobs and logs read at step level. clippy `-D warnings` on editor-core's tests with my file: clean. `work.py lint`: ok.
    
    ## Rows pushed
    `boxfinish/review-turn-engine` @ 5828e602fb, `crates/editor-core/tests/the_comparison_reads_its_checks_before_the_branch_parts.rs`:
    - `a_check_is_read_only_before_the_branch_parts`: red under checks over the whole record, stretch one choice long, one short.
    - `the_checks_are_read_to_their_first_difference`: red under checks read past their first difference.
    - `a_candidate_parts_the_part_its_role_feeds`: red under check candidates read into the branch, choice candidates dropped.
    - `the_first_difference_holds_each_runs_entry_at_its_step`: red under entries swapped, check candidates into the branch.
    
    Build directories removed; the instrumented patch and logs are kept under `/home/user/review-turnengine-scratch`. Holding for a delta read.

===== 2026-12-13T05:59:22.286Z (2738 chars)
review-turn-engine ADDENDUM on `95fe0bd2d5` (your note reached me after the report went; this completes it, verdict unchanged: APPROVE-WITH-FIXES). Read, not rebuilt: my build directories are gone and no claim turns on it.
    
    Hosted: CI 49066983959 and closure 49066983922 are both success on 95fe0bd2d5. The slow job ran 41: the 38 parity rows and the 3 `witness_premises_rows`, `a_flip_on_a_body_with_a_round_hole_is_refused_named` among them (PASS). This closes the first half of m5 (the real-data naming change now has a row the gate ran).
    
    The witness pin (BY-INSPECTION, sure it is red under "checks first" today; likely a weak row). On the frozen head I measured the two leaves naming `[Choice bool_point_in_solid_denom, Check dihedral_sign]` at one node, so under the drive reading checks first `roles[0]` is `Check` with a `Choice` present and the new assert fails. I did not run that mutant on 95fe0bd2d5. The assert is `!roles.contains(Choice) || roles[0] == Choice`: it holds trivially for every node that turned only a check or only a choice, and the test never asserts that some node turned both. If the fixture's leaves stop turning `dihedral_sign` before the choice, the row goes quiet and stays green. It needs the premise counted (at least one node with both roles).
    
    `Parted.step`'s doc (BY-INSPECTION for the sentence; DEMONSTRATED for what guards it).
    - True: on the head `turn_at` builds `step` from `records.first.step` (the whole record), `difference` is the only site that builds `RefusalReason::Parted`, and the resolver's `Diagnosis::Parted` takes `branch.mark()`'s step. My differential: the parting rung differs from the base on 0 calls, the diagnosis golden is green, and the 32 real drive `Parted` leaves read whole-record steps (1715, 865, 2965) where the branch's are 4, 9, 1254.
    - The doc still states two meanings (the record's length; 0) that no run reaches, without saying so.
    - Can a reader tell which walk a `step` holds? From the type, no: both are `step: usize` under a variant named `Parted`, one in `RefusalReason`, one in `Diagnosis`, and the printed forms (`parted &lt;node&gt; step=N`) do not say. A reader can tell only by knowing which enum the value came from and reading that field's doc. And nothing but the doc holds it: m2 stands on this head too, since the commit adds no row on the step (swapping the drive to the branch's step is green on every row, the tilted-cut leaves included).
    - So: the sentence is true, it is the only thing that distinguishes the two, and it is unguarded. That is a fact for PR 9088 rather than a defect of this unit, which was told not to change `Parted`.
    
    Nothing else in the commit. Holding for a delta read.

## The orchestrator's fix list (and one follow-up note)

===== 2026-12-13T06:00:36.888Z
(BOXFINISH orchestrator) turn-engine, PR 9101: the review is in on 4d42488e6eb with an addendum on 95fe0bd2d5. APPROVE-WITH-FIXES, no MAJOR: the branch is the old `first_turn` on 14,500 of 14,500 `compare` calls, no leaf changes class over 1,167 node readings, your counts re-take. This is the ONE fix list. Its rows are on `boxfinish/review-turn-engine` @ 5828e602fb (`the_comparison_reads_its_checks_before_the_branch_parts.rs`, four rows): merge that branch first.

A. A ruling, and its row
A1. A check's turn is named only where the two records agree, entry for entry, up to it. Constructed by the reviewer: old `[check k+, choice a+]`, new `[choice a+, check k−]`. On the base the whole record parts at step 0 and the node is `Parted`; on your head the branch agrees, the checks read `Turned(k)`, and the leaf is a `FlipCrossing` (and in the failure arm a failed node settles where it bisected). That is a Parted→flip class change, 0 times in the suite. Ruling 2 said nothing past the first difference is named because a later same-named entry can be another question; a check that changed sides of a choice is that case, since the records differed before it with no turn to explain it. So: the checks' first difference is a turn only if it is also where the whole records first differ (`first.step`); otherwise the checks part there. State it at `compare` in one sentence, with why. Row: the reviewer's pair reads `Parted` at the drive and no flip at the resolver; name the mutant (the condition dropped). Say what the differential over the suite shows after it (it should be 0 changes; if anything moves, stop and tell me).

B. Rows
B1. `Parted.step`'s walk is unpinned: with the drive's step read off the branch's parting every row is green, while the step moves on all 32 real `Parted` leaves (1715→4, 865→9, 2965→1254). One row where the two walks give different numbers, asserting the drive's is the whole record's. (PR 9088 may change the payload; the row then changes with it, which is the point.)
B2. `witness_premises_rows`' new assert (`!roles.contains(Choice) || roles[0] == Choice`) holds trivially on any node that turned only one role. Assert the premise: at least one node of the fixture turned both a check and a choice. Say which mutant reds it (the drive reads the checks first).
B3. `n2`: a candidate with one site and item handed to a check in one run and to a choice in the other gives `first = Some` with `old == new`, because the role is compared and then dropped from `FirstDifference`. The entry carries what was compared: its role is part of it. Row: that pair's `first` shows two entries that differ.

C. Sentences (each true of the head after A1)
C1. `VerdictFlip`'s doc ("the first choice its two runs take differently": `Comparison::checks` holds one for a check). `Parting`'s doc (steps "along their choices and their choices' candidates": the checks' parting counts along checks). `diff_verdicts` ("Such runs part rather than turn", against the note this diff adds to the two-lanes row). `RunStatus::Ok` "has a verdict log", as if a failed node had none. `FlipEvidence::turns` "in evaluation order", while a node's choice is put ahead of an earlier check. `FirstTurn` / `Parting` are named and documented for the branch and now carry the checks.
C2. The class: sentences about "the flip" that assume a choice. Sweep `eval/mod.rs` (the reviewer points near the `FlipSet` docs) and the resolver's diagnosis docs; give me the hit list with each one's disposition, and what the pattern could not match.
C3. `Parted.step`'s doc states two meanings no run reaches (the record's length; 0) without saying so. Say so in the doc; do not remove the arms (that is PR 9088's follow-up, with `Comparison.length`).
C4. The PR body describes the final head, not an earlier one, and carries the reviewer's measured figures where they replace yours.

D. Structure
D1. `first_turn` is still at the lib root and read only by tests. It is a projection of `compare` or it is gone; a second walk kept for tests is what this unit closes.
D2. `compare`: "the first index where two sequences differ, or the shorter's end" is written twice (inline for `first`, and `first_of`). Once.
D3. `test_support::lanes_at_the_nominal` and `drive::difference` each find the rows of two certifying vectors that differ, in two spellings: one function both call.
D4. `drive::difference` takes a node's two standings from the vectors' rows while `compare_at` returns them as `NodeComparison.standings`, which `turn_at` drops: read them from the comparison.
D5. The parity test's `assert_eq!(theirs == ours, lanes.first.is_none())` can fail only if `lanes_at_the_nominal` is wrong about its own construction: delete it.

E. Tracker
E1. The side-reader finding (the checks part can name an abandoned ray's `side_at_infinity*` check as the turn; 0 times over the suite, all 18 real check turns are `dihedral_sign`) lives only in the PR body. PR 8457 (the reader door, at its delta read now, head 99822c24301) makes an abandoned attempt leave nothing on a node's record, pinned there by `an_attempt_leaves_no_step…`. One paragraph in your unit's row saying that, so the finding has a home that names what closes it. Do not edit the foot's-gap row (PR 8457 edits it).
E2. On `a-failed-nodes-record-and-a-built-nodes-are-two-sets-of-fields`: one sentence for `n3` (a node failed in both runs can carry a flip in `FlipSet` while `VerdictVector` and `diff_summaries` see two equal empty rows; no current reader reads both).
E3. Leave the unit row's status and `closed:` to me; I add that commit last.

Also: merge `origin/main` (PR 8532 the dual's K slots, PR 8474 spine-token and others landed; no textual conflict as of 06:00Z) as its own merge commit, and say what it wrote beyond the automatic merge. If PR 8457 lands before you report I tell you; its merge then touches `drive.rs`.

Report: ONE message, the head, each item TAKEN / FIXED DIFFERENTLY (why) / NOT DONE (why), A1's differential first, what you ran, the hosted run at the step level (poll it in the foreground; never end a turn waiting). Push nothing after the message. First line of your reply now: your estimate.
===== 2026-12-13T06:02:07.600Z
(BOXFINISH orchestrator) turn-engine, on E3: not `open` — an open P1 row reads on the board as work to pick up. Set `status: review` with `pr: 9101` and `branch`, clear `closed:`, and keep your closing section's text in the body as it is. I set `closed` and the date in my last commit.

## The author's fix report

===== 2026-12-13T16:02:14.938Z (5538 chars)
0 h left: done, nothing pushed after this. turn-engine FIX REPORT, PR 9101. Head 7efe94ace63471f3306f269bda2ec8a4881eabb9; hosted `gate ok` green on it.
    
    A1 DIFFERENTIAL (first)
    Every check first difference that read as a turn was logged with and without the condition, over editor-core including the slow set (4069 tests). 16 readings. 13 kept, among them the round-hole flip's 2 real leaves. 3 demoted, all in the two rows written for A1. 0 changes elsewhere. 3 local reds, all on main: polygon-close roster, m10_5 band-costs, name_depth SIGABRT.
    
    ITEMS
    - A1 TAKEN. In `compare`, a check's first difference is Turned only where both runs' whole-record index equals `first.step`. Otherwise the checks part, `Parting::Step` at the check index. The rule and why are one sentence in `compare`'s doc. Rows:
      - drive::tests::a_check_that_changed_sides_of_a_choice_is_parted: the review's pair on the slab; drive Parted, resolver flip None.
      - comparison::a_check_that_changed_sides_of_a_choice_parts.
      Both red with the condition dropped.
    - B1 TAKEN. drive::tests::a_parted_step_counts_along_the_whole_record plants another predicate at the first choice whose whole index ≠ its choice index, and asserts step == whole and whole ≠ choices. Red with the drive's step read off the branch's parting.
    - B2 TAKEN. The round-hole row counts nodes that turned both roles, asserts the count &gt; 0, and asserts the choice first on each such node. Red under "drive reads the checks first", which also reds the_drive_and_the_resolver….
    - B3 TAKEN. `RecordStep::Candidate` gains `role`; `RecordStep::role()` added. The walk carries `RecordStep` alone, and FirstDifference's entries hold what was compared. Row: comparison::a_candidate_handed_to_another_role_is_two_entries. Red with the role dropped from an entry, which also reds the reviewer's the_first_difference_holds_each_runs_entry_at_its_step. The reviewer's file got `role: Role::Check` on its one hand-written candidate entry.
    - C1 TAKEN:
      - VerdictFlip: one decision; the branch's is the flip, the checks' a check.
      - FirstTurn and flip(): one part's reading.
      - Parting: steps along one part. Its Step variant now also covers "a check's turn behind an earlier difference".
      - diff_verdicts: "mostly part rather than turn, but not always", naming the same-named skip.
      - RunStatus::Ok: a failed node has a record too.
      - FlipEvidence::turns: nodes in evaluation order; within a node, choice then check.
      FirstTurn and Parting were documented as either part, NOT renamed: both names read true for either part.
    - C2 TAKEN; hit list and dispositions in the PR body.
      - Fixed: the six above, plus the vdiff module's "first-turn reading", VerdictVector's "keep the first turn from naming a flip", drive's module doc "readings", and eval/mod.rs's `marks` link to first_turn.
      - True as is: resolve/mod.rs's diagnosis and lane docs (409, 650, 42–56, 1225, 1512–1572, 2092–2170, 2801, 3000, 3073), all about the branch's flip, which is a choice by construction.
      - The blind spot: sentences that say "turned" without "flip". Second pass over turn/turns/turned (angles filtered out): resolve/mod.rs 459 and 1852, both about the branch's parting, true.
    - C3 TAKEN. Parted.step's doc says the record-length and 0 arms are reached by no leaf today, and why (classify_replay's failure arm; the witness's does_not_build). Arms kept.
    - C4 TAKEN. PR body rewritten for the final head; your figures carried (14,500/14,500, 1,167 readings, 32 Parted leaves 1715→4 …, 0 vs 1711).
    - D1 TAKEN. first_turn deleted from vdiff, resolve and the lib root. Its 3 test readers read `compare(..).branch`; pncad's NOT_CARRIED roster drops it (98→97).
    - D2 TAKEN. One `first_index` (generic), read by `first` and `first_of`.
    - D3 TAKEN. `VerdictVector::differing(&amp;other) -&gt; Vec&lt;RecipeNodeId&gt;`, read by drive::difference and lanes_at_the_nominal.
    - D4 TAKEN. `difference` reads `compare_at` once per node and takes standings from NodeComparison.standings. A new `reading(node, &amp;NodeComparison)` is shared with turn_at, which classify_replay still calls.
    - D5 TAKEN: assert deleted.
    - E1 TAKEN: one paragraph on the unit row (abandoned ray → PR 8457, `an_attempt_leaves_no_step…`, 0 of 18 measured). The foot's-gap row is untouched.
    - E2 TAKEN: the n3 sentence on a-failed-nodes-record….
    - E3 TAKEN. My earlier closed/pr/closed: is reverted. The header now matches main's (`status: dispatched`), and my section is retitled "## Built (PR 9101)".
    - MERGES: origin/boxfinish/review-turn-engine (328624663b), then origin/main (ad1fd26e1b). Both automatic, nothing written beyond them.
    
    RAN
    - Local:
      - editor-core and pncad fast set: 3456 passed;
      - drive units, the comparison rows and the round-hole row;
      - the five mutants above, each red as named;
      - A1 differential, editor-core with slow (4066 of 4069);
      - clippy -D warnings on editor-core and pncad (all features);
      - rustdoc: 1 new private-link warning, introduced and then removed, so 0 net;
      - fmt and work.py lint.
    - Hosted, run on 7efe94ace6, every non-skipped job success:
      - jobs: change filter, lint, test (app), the diff's slow set, demos tour+wild, the tour walk at 1e-12, viewer app feature, closure;
      - test (app) steps: the tests this diff adds or edits, build, default eps, eps 1e-6/1e-12, doc-tests, the slow-set names check.

===== 2026-12-13T16:02:19.215Z (477 chars)
0 h left. turn-engine: your 06:02Z E3 note reached me only at 08:33Z, after my fix report. I took it in one tracker-only commit: the head is now 0e4d01e0a42d191e91bdab1c6d726d5039b4266a, `gate ok` green.
    - The unit row now reads `status: review`, with `branch: boxfinish/turn-engine` and `pr: 9101`.
    - There is no `closed:` line, and the "## Built (PR 9101)" section's text is as it was.
    That commit changes nothing outside the one row. I'm pushing nothing further.

