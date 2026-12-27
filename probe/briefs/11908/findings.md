# Review of PR 11908, frozen head 849890cfa21

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The record change does what it claims. I found no moved answer, and no wrong box answer wherever the reader's premise holds. There are four MINORs: one is a user-visible wording regression, two are text the PR leaves wrong or incomplete, and one is a gap in the new rows.

## MINOR

**m1. A run that flips from on to off is now reported as "the margin of an unnamed decision".** DEMONSTRATED for the lookup, by inspection for the sentence. `sure`
- `topo::decision_words` (`crates/topo/src/boolean/mod.rs`, the `EndRunRead` arm) returns `None` for `Throughout`. Its comment says that a run's answer "refuse[s] nothing".
- `Throughout` is now the verdict that turns when a leaf leaves where the witness stays. `drive.rs::difference` then refuses the leaf as `FlipCrossing`. `FlipSubject` (`editor-core/src/resolve/mod.rs`) prints `UNNAMED_DECISION` for a predicate with no words.
- A probe crate calling `decision_words` printed:
  - `At`, `Off`: "whether a point of an edge lies on a face"
  - `Run`, `Nearest`: "whether a crossing lands strictly inside its edge"
  - `Throughout`: `None`
- The repo already states this rule: `ladder_question_rows::each_question_has_the_words_its_readings_had` ("a question is worded where a reading it stands for was"). Its pair list has no `(Throughout, Run)`, and adding that pair would go red.
- The class is every door key that maps to `None` in that function. `MeetRead::Alike`, `Whole` and `OnFirst` carry the same comment. I did not check them.

**m2. An answer can still leave the box open, and the body does not say so.** DEMONSTRATED. `sure`
- Where an end reads in the band's gap and the pieces answer anyway, `EndRunRead::Off` stays open beside the definite answer. That question is asked outside `recorded_run`.
- The doc on `run_within_reading` says this. The body says "The question now leaves its answer on the record and nothing else", and its table reports 0 failures.
- Over `Interval` boxes on 60,000 drawn cases (two readers each), 294 definite boxes stay open this way with the PR, against 4,760 failing with main's form. At `Sym<Interval>`, 1 did in 553 cases.
- No row is filed for the remainder. The P1 row closes on "or a smaller one does", which is probably met.

**m3. Ledger row F70 rests on a sentence that this PR makes false.** BY-INSPECTION. `sure`
- `docs/predicate-dimension-audit.md`, F70 (`EndRunRead::Apex`) justifies keeping that choice off the log because "What either way reads is decided on the log (`At`, `Nearest`, `Run`)". After this PR those verdicts reach the node only when the run is undecided.
- The conclusion still holds, since the answer itself is on the log as `Throughout`. The text is stale, not the code.

**m4. The wall draw passes over the defect that the P2 row is about.** DEMONSTRATED. `sure`
- `run_question_rows.rs::Posed::parts` counts a parting only where `member.open.is_empty()`. A member that answers and leaves something open under a closed box is therefore skipped silently.
- The exclusion is not needed. In 140,000 drawn cases at three ε, no member left anything open under a closed box.

## NOTE

**n1. Some certificates now rest on the held root alone.** DEMONSTRATED at the readers. `sure` for the mechanism, `likely` that it is harmless.
- When a line's root encloses into the gap, `between` drops that reading. On main the member still had an `At` Zero verdict that the box lacked, so the records parted and the box was refused by accident. Now the two agree.
- Of the closed boxes with a member whose root is off the wall:

| ε | certify with the PR and not with main | already certified with main's form |
|---|---|---|
| 1e-9 | 79 | 320 |
| 1e-6 | 54 | 265 |
| 1.37e-12 | 28 | 122 |

- Every wrong box had a root off the wall, so each broke the reader's premise.
- By inspection the premise is kept in production: `Stored::solved` holds closed-form roots, `Stored::at_end` requires the end already decided on, and searched roots are admitted ON over the box. So the drawn row is right to pass such a member.
- `Root::Read` on a line ignores a root in the gap too (`let [_, at_end] = ends`), so it rests on the same premise. The new doc names only the root "that its reader holds".

**n2. Neither draw checks that the answer is right.** DEMONSTRATED. `sure`
- With every "off" answered "on", both slow draws and the fixture rows stay green, because they only compare a box with its members. At least 12 existing rows in `cone_run_rows`, `end_rule_rows` and `line_run_rows` do go red.
- Changing only the recorded sign (off recorded as Zero, answer kept) also leaves all 7 new rows green. The code cannot do that in one edit, since it reads the answer back from the sign.

**n3. A box and a member can answer differently in `meet`, with main's form and the PR alike.** DEMONSTRATED. `sure` that main does the same.
- In 17,731 drawn pairs over `Interval`, 5 closed boxes had such a member. The two I printed each have a box that answers no meeting and a member that refuses. One of those boxes equals its nominal's record.
- This looks like the class that `either_way_rows` already describes. I did not trace it.

## The claims

1. **On and off are true of every member: held.** The hunt covered lines, circles, ellipses, splines and spirics (spirics on the torus only) against planes, cylinders, spheres, cones and tori, with up to 11 members a box.
   - There were 140,000 cases over `Interval` at three ε, and 553 at `Sym<Interval>`. The reference was 401 `f64` samples of the distance, not wider precision.
   - There was no contradiction and no reference violation, outside n1's broken premise.
2. **A held root: held**, as n1 says.
3. **No answer moves: held.** Main's `recorded_run` was switched in beside the PR's. Answers and diagnoses were identical at `f64` for all three hunts, and at the readers over boxes. For `cross` and `meet` over boxes I compared the answer's shape, not each value.
4. **Boxes against members through the public doors: no regression.**
   - `cross`, 19,029 cases: 2,732 certificates against 2,692 with main's form.
   - `meet`, 17,731 cases: 2,511 against 2,406.
   - Every closed `cross` box certified. The remaining partings in `meet` are mostly `EdgePairPose` readings, which main has too.
   - About 13 `meet` boxes still part at a run that one side decides and the other does not (`Throughout` or `Run` against `At`). Main had 13 such boxes.
5. **An undecided run leaves what it left: held** at the readers, for whole records and at box and member. By inspection, `run_on_curve` still drops its escalations and goes on as "not joined", exactly as main does.
6. **Nobody counted on the pieces' verdicts: held in code**, by search. The only text that did is F70 (m3).
7. **Mutants, against the 7 new rows**

| mutant | rows that go red |
|---|---|
| main's form | 6 |
| the one-line form | 4 |
| the walk's record beside the answer | 4 |
| undecided answers "on" | 3 |
| `Stand` and `Superseded` swapped | 1 (`an_undecided_run_leaves_what_it_read`) |
| off recorded as Zero | 0 (n2) |

8. **It holds on today's main** (3662f325736): held.
   - Only `.config/nextest.toml` conflicts, and keeping both sides parses.
   - `geom-brep` compiles with its tests, and `topo` compiles as a library.
   - 101 of 101 rows in the changed and neighbouring files pass at 1e-9, 1e-6 and 1.37e-12.

**A red that main has too:** `end_gap_edge_rows::an_end_at_the_gaps_edge_inside_the_zero_keeps_its_meeting` (126 against 140). It is filed as `main-red-the-gaps-edge-row-counts-126-ends-where-it-pins-140`.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 and Q8 only over `carrier_distance.rs`. **The two that matter most are s1 and s2.**

- **s1 (Q7). The door's fault channel carries an ordinary outcome.** `carrier_distance.rs::recorded_run`. `read_in_turn`'s doc says that `Err(fault)` is "a refusal of the question itself (a corrupt input), not a reading". Here it carries an undecided reading, boxed with its record, to be spliced outside, and the function then needs an `unreachable!` arm. My mutants wrote the same record with `detached` or `sealed` plus `k_stats::answered(EndRunRead::Throughout, sign)`, which `pose.rs` and `window.rs` already use. That form is shorter and has no impossible arm. `sure` that it is awkward, `likely` that the other form is better.
- **s2 (Q1). "Off" has two names on the record.** An end decided off is recorded as `EndRunRead::Off` Positive, and a middle decided off as `Throughout` Positive. `between` files an end decided off under `Throughout`, while the end rule files it under `Off`. So one fact about one run is recorded differently by its two readers, and a box and a member can part on it. I saw that 1,226 times among 60,000 cases at 1e-9, always where the box was already open. `sure`
- **s3 (Q1). `Throughout` beside `Run`.** `Run`'s doc now reads "The whole run is on the carrier, or a piece of it is", which is the line between the two predicates. For two lines the walk is one `Run` reading of the whole run, so the two are the same question there. `likely`
- **s4 (Q1). `WhereOpen` is a two-valued flag that restates each caller.** Only `between` passes `Stand`. The rule for undecided runs therefore lives at three call sites, and the reasons are split between the enum's doc and a comment in `ends_then`. `unsure`
- **s5 (Q2). The proof is in prose.** `recorded_run`'s doc argues that an answer is every member's, but nothing in the types or a debug check holds it. "At a parameter that every member has" is loose for a line, whose point is the clamped nearest place and moves with the member. `likely`
- **s6 (Q7). By inspection, `detached` inside an attempt loses the `UNSETTLED` and `BESIDE_NO_MARGIN` flags on the undecided arm**, where main's `sealed` let them through. No reading in the walk sets either today, so this is latent. `likely`
- **s7 (Q3). The two test files repeat each other**: `band`, `Left`, the box setup, the five members and `parts` are written twice. The two copies of `parts` already differ, which is how m4 arose. `sure`
- **s8 (Q6). The closed P1 row still says "Not looked at: splines, ellipses".** The hunts above cover both at the readers. `sure`
- **s9 (Q1). `carrier_touch::off_face`** hands its answer out through `climb_every` under a question's name, so it is another spelling of "one question over a walk". `one_carrier` I located and did not read. `unsure`

## What I ran, and what I only read

- **Ran:** `geom-brep`'s unit rows as above, the hunts, the mutants, the merge with main, and the words probe. `target` was optimised at level 1.
- **Not run:** `topo`'s and `editor-core`'s tests, any document or `drive`, an edge against a trimmed face, spline carriers through `cross`, and the slow set beyond the two new draws. The `Sym<Interval>` hunts are small (553 reader, 499 `cross` and 107 `meet` cases), because each box is slow there. The wide counts are at `Interval`.
- **Read only:** the flip-report path in `editor-core`, the callers in `topo`, `k_stats`, and the two design docs' clauses. The hosted runs that the body cites I did not open.

**An interruption.** The coordinator reported that a command of its own ran in my worktree at about 15:00Z. I checked: HEAD and the diff were mine alone, the stray file was gone, and I had taken no measurement before it.

**Kept, not pushed**, in `/home/user/rv-11908`:
- `878f8df9b11`: the hunts in `crates/geom-brep/src/curve_face/rv_rows.rs`, and a test-only `RV_MODE` switch in `recorded_run` for main's form and the mutants.
- `69da45cf21d`: main merged into that.

The words probe is `/home/user/rv-11908-words`. I deleted my target directory.

# Decisions of the orchestrator

- **m1 TAKEN.** `EndRunRead::Throughout` gets the words of the question it answers (whether an edge's run lies on a face), and the pair goes into `each_question_has_the_words_its_readings_had`. Its class: go through every door key that `decision_words` maps to `None` and that is recorded with a verdict (`MeetRead::Alike`, `Whole`, `OnFirst` first), and word each one that can turn between a box and its witness.
- **m2 and s2 TAKEN TOGETHER, first at most 10 lines, then code.** Both come from one thing: the end's own `Off` is asked outside the run's question, so it can stay open beside a definite answer (m2), and an end decided off stands under two names (s2). Look whether the end's reading can be the first reading INSIDE the run's question, so that `Throughout` is the one answer for `between` and the end rule alike. If somebody reads `Off` for itself, name them. More than about 40 lines of source: a P2 row with the 294 of 60,000, and the body says what stays open.
- **m3 TAKEN**: F70's sentence.
- **m4 TAKEN**: the exclusion goes. A member that leaves something open under a closed box is a failure of the row.
- **n1**: the premise is the design's (a held root is on the wall because its reader decided it). One sentence at the door names both ways that a root is held, `Root::Read` on a line included.
- **n2**: no change; the rows beside these pin the answer.
- **n3**: main's. Trace ONE of the two pairs that were printed, at most 5 lines: how a box answers with nothing open where a member refuses. Into the row that `either_way_rows` belongs to, or a new one (P1 if the box's certificate is wrong).
- **s1 TAKEN with s6**: the answer goes on the record by `k_stats::answered`, as in `pose.rs` and `window.rs`, over a `sealed` look, so that a pass's flags still come through on the undecided arm. No `Err` for an ordinary outcome, and no `unreachable!`.
- **s3**: `Run`'s doc says what `Run` is asked of; the two predicates stay two.
- **s4, s9**: no change.
- **s5 TAKEN in part**: the sentence on "a parameter that every member has" is made true of a line.
- **s7 TAKEN**: the two files share one support module.
- **s8 TAKEN**: the closed row says what was looked at.
- After the fix pass: my read of the delta, and the same reviewer runs its hunts (878f8df9b11) on the new head, with main's form beside it. No second review.
