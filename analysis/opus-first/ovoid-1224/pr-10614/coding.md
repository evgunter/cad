# Blind coding: reports A and B on PR 10614

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. "(mention)" means that the other
report states the fact without raising it. Defect class of a refusal whose text is wrong: contract-API. "Demonstrated"
is taken from what the report says; nothing was re-run.

## 1. Correspondence

### Report A

| A | sev. | subject | coding | counterpart |
|---|---|---|---|---|
| M1 | MAJOR | leg folds back within ε of the arc, crosses it, and validates (`meeting.rs`, `shared_at`) | BILATERAL | B-M1 MAJOR, same severity |
| m1 | MINOR | row for a crossing at a whole ellipse's vertex does not test one | UNILATERAL | |
| m2 | MINOR | `PairUnread::Kind` is reached, and no row holds it | BILATERAL | B-m1 MINOR, same severity |
| m3 | MINOR | no row asks about neighbours that meet again | BILATERAL | B-m5 MINOR, last sentence; B's test rubric |
| m4 | MINOR | `seg.rs:25-28` header stale | BILATERAL | B-m4 MINOR, same severity |
| m5 | MINOR | containment recourse stale, `validate.rs:1066-1068` | UNILATERAL | B-m2 is about another recourse |
| m6 | MINOR | cost is multiplied per leaf of a drive | BILATERAL | B-m6 MINOR, same severity |
| n1 | NOTE | two false docs in `validate.rs`: `:47-50` and `:2719-2721` | BILATERAL (part) | `:2719-2721`: B style 2, and the claim quoted in B-M2 |
| n2 | NOTE | a shape that slides along y stops at the landing check too | UNILATERAL | B's claim 6 has height and width, not the slide |
| n3 | NOTE | five more live mutants of `meeting.rs` | BILATERAL (part) | `beside_shared` always true / always false: B-m5, **MINOR** |
| n4 | NOTE | a changed row's third vertex moved, not disclosed | UNILATERAL | |
| n5 | NOTE | sound arc undecided up to 20ε, body says about 12ε | UNILATERAL | |
| n6 | NOTE | a `Touch` beside a shared vertex is still told by distance | BILATERAL | B style 1 (no severity) |
| n7 | NOTE | sound shapes refuse at ε 1.37e-12 at `Interval` | BILATERAL | B-n4 NOTE, same severity |
| n8 | NOTE | ellipse × ellipse double crossing refuses as `TangentialContact` | UNILATERAL | near B-n5, another point |

### Report B

| B | sev. | subject | coding | counterpart |
|---|---|---|---|---|
| M1 | MAJOR | crossing beside a shared vertex validates | BILATERAL | A-M1 MAJOR |
| M2 | MAJOR | three-arc loop doubled on itself, no width, validates (`judge_opposite` skipped, `validate.rs:2755`) | UNILATERAL | A-n1 calls the comment behind it false, in A-M1's case only (section 5) |
| m1 | MINOR | `PairUnread::Kind` is reached | BILATERAL | A-m2 MINOR |
| m2 | MINOR | "loosen the tolerance" leads to VALID on a crossing loop | UNILATERAL | A's claim 5 calls the recourses sensible, and untried |
| m3 | MINOR | two arcs of one ellipse recorded as tangent carriers, not the same one | UNILATERAL | A's claim 8 says that joints held |
| m4 | MINOR | `seg.rs:25-28` stale | BILATERAL | A-m4 MINOR |
| m5 | MINOR | four more live mutants, and no fold row | BILATERAL (part) | mutants 03 and 04: A-n3 **NOTE**; no fold row: A-m3 MINOR |
| m6 | MINOR | 149 ms is per evaluation, per leaf | BILATERAL | A-m6 MINOR |
| n1 | NOTE | slow row `thin_far_rows` red, on the base too | UNILATERAL | |
| n2 | NOTE | sound clearance of 10ε to 30ε is often unread | UNILATERAL | A's claim 3 has one shape with a gap of 10ε that escalates |
| n3 | NOTE | near-smooth and near-cusp joints refuse at 1 mm | UNILATERAL | |
| n4 | NOTE | ε 1.37e-12, `Interval` refusals | BILATERAL | A-n7 NOTE |
| n5 | NOTE | ellipse on ellipse let no fold through | BILATERAL (mention) | A-M1's table, third line: 0 at every ε |
| n6 | NOTE | tracker row's status and its done list | UNILATERAL | |
| n7 | NOTE | `Escalated`-only arm is as the body says | BILATERAL (mention) | A's claim 5; no defect |

### Style (numbered in report order)

| A style | coding | counterpart |
|---|---|---|
| 1 comment "so it answers nothing" states an assumption as fact | BILATERAL | B style 3, same arm |
| 2 helper fixes the vertex at phase 0.3 | UNILATERAL | goes with A-m1 |
| 3 prose that says "unbuilt" survived the sweep | BILATERAL (part) | B style 8, `seg.rs` only |
| 4 bud and lantern built twice | UNILATERAL | |
| 5 `PairUnread` close to `MeetFault`'s kinds | UNILATERAL | |
| 6 two readers of a pair side by side | UNILATERAL | near B style 11 |
| 7 `ellipse_pair_reached` kept unreachable by prose | BILATERAL | B style 7 |
| 8 `pair_contacts` carries one fact in two shapes | UNILATERAL | |
| 9 `contacts` rebuilds a `Meetings` | BILATERAL | B style 5 |
| 10 `beside` ignored on a comment's word | BILATERAL | B style 6 |
| 11 contacts judged in two places | BILATERAL | B style 1 |
| 12 `beside_shared` changes no row | BILATERAL | B-m5, mutants 03 and 04 |
| 13 `impl PairRefusal` in `meeting.rs` | BILATERAL | B style 9 |
| 14 hair-apart row asserts `is_err()` | BILATERAL | B style 10 |
| 15 shallow-crossing row bounds nothing | BILATERAL | B style 10 |
| 16 cost and shallow crossings have no tracker row | UNILATERAL | B style 10 is about test rows |

| B style | coding | counterpart |
|---|---|---|
| 1 two rules for "at the shared vertex" | BILATERAL | A-n6, A style 11 |
| 2 a comment stands in for a check | BILATERAL (part) | A-n1, `:2719-2721`; the two `seg.rs` sites unmatched |
| 3 `(Some(at), _)` discards the kind | BILATERAL | A style 1; that an `Undecided` is excused too is B's alone |
| 4 `MeetingUndecided` beside `Escalated` | UNILATERAL | |
| 5 `contacts` rebuilds a `Meetings` | BILATERAL | A style 9 |
| 6 `beside` set and never read | BILATERAL | A style 10 |
| 7 `ellipse_pair_reached` | BILATERAL | A style 7 |
| 8 "unbuilt" said as a reason | BILATERAL (part) | A style 3; the half about B-m3 unmatched |
| 9 `impl PairRefusal` | BILATERAL | A style 13 |
| 10 band rows name no figure | BILATERAL (part) | A styles 14 and 15; no row for the 149 ms unmatched |
| 11 routing sentence written in four places | UNILATERAL | near A style 6 |

### Spec deviations (no severity in either report)

- The lowering goes to spans and not to `SketchSegment`, and the body does not say so: both. A says that the row's reason for it is not met; B says "fine as built".
- No near-concentric ellipse × circle row: A alone.
- "At every lane scalar": the reports differ. A says that the shallow crossings, and all loops of neighbours but the bud, run at `f64` and `Interval` only; B says that it is met at three scalars.

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | DEMONSTRATED by execution |
|---|---|---|---|
| A-m1 | MINOR | test-gap | yes, live mutant that goes red once the vertex is moved |
| A-m5 | MINOR | contract-API | no, by inspection (its text was seen in a run) |
| A-n2 | NOTE | claim | yes |
| A-n4 | NOTE | claim | yes (shown harmless) |
| A-n5 | NOTE | claim | no |
| A-n8 | NOTE | contract-API | yes |

B's, not in A:

| finding | sev. | class | DEMONSTRATED by execution |
|---|---|---|---|
| **B-M2** | **MAJOR** | code | yes, VALID in both lanes, input given |
| B-m2 | MINOR | contract-API | yes; follows from M1 |
| B-m3 | MINOR | code | the record yes, its reader by inspection |
| B-n1 | NOTE | test-gap | yes, red row; on the base too |
| B-n2 | NOTE | code (an unlisted limit) | yes |
| B-n3 | NOTE | code (an unlisted limit) | yes |
| B-n6 | NOTE | doc | no |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-n1: module doc `validate.rs:47-50` | NOTE | doc | no |
| A-n3: three mutants of `shared_at` and of a crossing beside a shared vertex | NOTE | test-gap | yes (one of them seems equivalent, A says) |
| B-m5: mutants 10 and 11 | MINOR | test-gap | yes |

## 3. Bilateral headline and severity

**Both reports find the same blocking defect**, at the same lines, as MAJOR and by execution: `shared_at` excuses a
meeting at a shared vertex when the reader has folded a crossing into it, so a self-crossing loop is VALID. Both show
that circles refuse the same folds, both put part of the fault in the reader, and both give NOT-MERGEABLE-AS-IS.

Severity differs in:

- `beside_shared` mutants: NOTE in A (n3), MINOR in B (m5).
- Two rules at a shared vertex: NOTE in A (n6), style in B.
- The `judge_opposite` doc: NOTE in A (n1), style in B, where it is also named as the cause of a MAJOR.

No MAJOR of either report is held by the other at a lower severity.

## 4. Tally, rule 6 (a) to (e)

**One finding enters the tally: B-M2.** It turns on (c), below.

| MAJOR | (a) unilateral | (b) class | (c) dedup | (d) demonstrated | (e) fair | enters |
|---|---|---|---|---|---|---|
| A-M1 = B-M1 | **no** | code | one defect | yes | yes | no: both raised it as MAJOR |
| B-M2 | yes | code | a defect of its own, on my reading | yes | yes | **yes** |

**(a)** A gives no loop that has no width, and no input where the skipped third corner matters. A-n1 calls the same
comment false but only "in M1's case", and draws no wrong verdict from it.

**(c)** For a separate defect: B-M2 sits at another line (`validate.rs:2755`, a check that the PR skips), its wrong
answer is an overlap and not a crossing, and the rule that A quotes for M1's repair (excuse a point, or a run in which
the two do not change sides) would on its face still excuse it. For one defect: B itself says that the pair's one
meeting is what "M1's line excuses", and both come from the reader's joining of a stretch within ε into one shared end.
If the orchestrator holds them to be one, B-M2 joins the bilateral M1 and **the tally is 0**.

**(e)** Neither report says that it was cut short; B says so outright. Neither saw the other's findings. A read the
branch `ovoid/seg-differential` for a P0 row, and B read PR 10651's body and row "as the brief allows"; both cite the
same tracker row. Whether A's brief allowed the same is for the orchestrator to check.

## 5. Counts

| | A | B |
|---|---|---|
| findings | 15 (1 MAJOR, 6 MINOR, 8 NOTE) | 15 (2 MAJOR, 6 MINOR, 7 NOTE) |
| bilateral | 9 (1, 4, 4) | 8 (1, 4, 3) |
| of these, in part or by mention | 2 | 3 |
| unilateral | 6 (0, 2, 4) | 7 (1, 2, 4) |
| unilateral, demonstrated | 4 (m1, n2, n4, n8) | 6 (M2, m2, m3, n1, n2, n3) |
| unilateral, not demonstrated | 2 | 1 |
| style, bilateral / unilateral | 10 / 6 | 9 / 2 |

## 6. Where I was unsure

- B-M2 against M1 under (c): the one call that changes the tally.
- A-n1 and B-M2: coded as touching the same comment only. A strict reading of "never mentioned it at any severity" could make B-M2 bilateral, NOTE against MAJOR, and the tally 0.
- A-n1 and A-n6 are bilateral through B's style items, which carry no severity. Were style not to count, both would be unilateral NOTEs.
- B-m5 matches two findings of A (m3 and n3), so the bilateral counts of the two sides differ.
- B-n5 and B-n7 are observations more than defects; coded bilateral by mention.
- B-m2 is a consequence of M1. Kept apart, since A looked at the recourses and passed them.
- The reports name the reader's answer in M1 differently: A prints `AtEnd`, B says that a crossing is named there. I took it as one defect.
- A-n3's other mutants and B's 01 and 07 may overlap further; the reports do not describe B's.
