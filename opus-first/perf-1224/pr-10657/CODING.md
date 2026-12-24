# Correspondence coding, reviews A and B

Read: `A.md`, `B.md`, `instrument.md`, and nothing else. No fact below was checked against the code.

Conventions:

- **D** = DEMONSTRATED (executed by that reviewer), **I** = BY-INSPECTION, **-** = absent.
- "claim" = raised only in the reviewer's section on the PR's claims. "remark" = said inside another finding, or outside any label.
- BILATERAL follows rule 6: the other side raised it at any severity. UNILATERAL requires that the other side "never mentioned it at any severity".
- B's M1 bundles five reds, so it is split into rows 2, 3, 4, 6 and 7. Each inherits MAJOR, since B gave no severity per item.
- A stale or red test row is coded test-gap. A red lint gate on source is coded code.

## Findings

| # | Finding | A | B | Correspondence | Class | A dem. | B dem. |
|---|---|---|---|---|---|---|---|
| 1 | Over a box of points the near read refuses where the full read answers (`clear_of_left_out`, then `crosses_by_turn(..)?`); "answers the same" is false | MAJOR 1 | MINOR m1 | BILATERAL | code | D | D |
| 2 | `revalue_heat_sink_fins`: a pinned red now passes, so the row is red at the head; pin and tracker file must move; not in the body | absent | MAJOR M1 | UNILATERAL B | test-gap | - | D |
| 3 | `a_turned_discs_union_refuses_on_the_widened_copy` is red because of the PR; row and header need re-cutting | MINOR 3 | MAJOR M1 | BILATERAL | test-gap | D | D |
| 4 | Tilted-cut drive: two leaves next to the witness now certify and a third goes from budget to parted; first pin must move | MINOR 4 | MAJOR M1 | BILATERAL | test-gap | D | D |
| 5 | Tilted-cut drive: the row's second pin is already red on main, unreported, and must move too | MINOR 4 | absent (says the row is green on the base) | UNILATERAL A | test-gap | D | - |
| 6 | Gate `any-climb-pins.sh` newly red: the marker at solid_contain.rs:2165 is off its `climb` at :2167 | MINOR 2 | MAJOR M1 | BILATERAL | code | D | D |
| 7 | Gate `system-libm-calls.sh` red at the head: 3 allow/expect scopes against a pin of 2 | remark ("red (known)") | MAJOR M1 | BILATERAL (A by mention only; see J1) | code | D (red at head only) | D |
| 8 | `a_nodes_values`, `a_filleted_box` and `three_sections` are red on the merge base too, so not the PR's | remark in MINOR 3 | remark in M1 | BILATERAL | remark | D | D |
| 9 | What `axis_projection` does, listed by the body as aborted | remark in MINOR 3 | remark in M1 | BILATERAL (they disagree) | remark | D | D |
| 10 | A third, unreported, frame-dependent kind of refusal becomes an answer; the sentence at solid_contain.rs:1937 is false | MINOR 5 | absent (see J3) | UNILATERAL A | doc-or-claim | D | - |
| 11 | Three or four new sweep rows cost 0.25 to 0.60 s, over the fast-set bar, and are not in the slow set | MINOR 6 | NOTE n1 | BILATERAL | cost | D | D |
| 12 | No row guards what F66 promises a drive: boundary answer not recorded (:2216) and refused pass's escalations dropped (:2205) both survive | absent | MINOR m2 | UNILATERAL B | test-gap | - | D |
| 13 | Mutant survives: ring boxes with no pad | claim 8 | MINOR m3 | BILATERAL | test-gap | D | D |
| 14 | Mutant survives: the origin, or point, entered by its low ends alone | claim 8 | MINOR m3 | BILATERAL (see J2) | test-gap | D | D |
| 15 | Mutant survives: a moved dual that keeps its boxes (over_base.rs:438) | absent (reports "a stale moved index" as killed) | MINOR m3 | UNILATERAL B | test-gap | - | D |
| 16 | Mutant survives: boxes read at another band | absent | MINOR m3 | UNILATERAL B | test-gap | - | D |
| 17 | Mutant survives: `past_reach` after the rays dropped (:2251) | absent | MINOR m3 | UNILATERAL B | test-gap | - | D |
| 18 | Mutant survives: bvh zero direction under a wide origin (`o0 > hi` as `o1 > hi`) | absent | MINOR m3 | UNILATERAL B | test-gap | - | D |
| 19 | The differential does not fail on a short box: at a 3 eps pad about 50 refusals became answers and the sweep rows stayed green | absent | MINOR m4 | UNILATERAL B | test-gap | - | D |
| 20 | Mutant survives: the direction's bracket taken by one end | claim 8 | claim 8 (believes it equivalent) | BILATERAL | test-gap | D | D |
| 21 | Mutant survives: the given role / side at infinity read again (disclosed by the body) | claim 8 | claim 8 (cost only) | BILATERAL | test-gap | D | D |
| 22 | The representative dropped on a ray or at the point is killed by the PR's rows, though the body lists it as not yet shown | claim 8 | claim 8 | BILATERAL | remark | D | D |
| 23 | The hosted gate checked nothing at this head (draft PR; "gate ok" is empty) | NOTE 7 | remark (preamble) | BILATERAL | remark | I | I |
| 24 | The reason for a refusal can change in a drive, with no change in what certifies | NOTE 8 | NOTE n3 | BILATERAL | remark | D | D |
| 25 | The brief's ledger row should be F66; F65 is SCALAR's | NOTE 9 | NOTE n4 | BILATERAL | doc-or-claim | I | I |
| 26 | `RayFaces::geo_of` is a linear scan asked for every edge of every face read | style (unsure) | NOTE n2 | BILATERAL | cost | I | I |
| 27 | The measured saving on the reviewer's own plate is smaller than the body's 24-hole and 99-hole figures | claim 9 | claim 9 ("confirmed in direction and size") | BILATERAL | doc-or-claim | D | D |
| 28 | Building the plate costs +2%, against the stated +0.6% for `extrude` | absent | claim 9 | UNILATERAL B | cost | - | D |
| 29 | `SweepKnobs`' doc is false: production no longer always passes `default()` (reduce.rs:237) | style (sure) | style (sure) | BILATERAL | doc-or-claim | I | I |
| 30 | `point_in_solid_faces` holds two procedures in one body, with four `reads_near()` branches | style (likely) | style (likely) | BILATERAL | code | I | I |
| 31 | `BoxReads` is a table of fn pointers that reads as a way round the bounds gate | style (likely) | style (unsure) | BILATERAL | code | I | I |
| 32 | The fuzz rows print their tallies and never assert them, so a run that answers nothing passes | style (sure) | style (sure) | BILATERAL | test-gap | I | I |
| 33 | The inside-out exception keys on a name suffix (:172) | style (sure) | absent | UNILATERAL A | test-gap | I | - |
| 34 | The inside-out exception is counted as `refused`, which hides how often it is used | absent | style (sure) | UNILATERAL B | test-gap | - | I |
| 35 | One counter sums faces and loops, so one can rise as the other falls | style (unsure) | style (unsure) | BILATERAL | test-gap | I | I |
| 36 | Test-only counters stand in the walk (:1652, :1913, :1994) | style (unsure) | absent | UNILATERAL A | code | I | - |
| 37 | glue.rs:603 argues from a route production no longer takes | style (sure) | absent | UNILATERAL A | doc-or-claim | I | - |
| 38 | solid_contain.rs:1411, and `uncrossable`'s "every ray", are false for a selection with boxes | style (sure) | absent | UNILATERAL A | doc-or-claim | I | - |
| 39 | The soundness argument (:1918-1960) is long and restated in several places | style (likely) | absent | UNILATERAL A | doc-or-claim | I | - |
| 40 | bvh/ray.rs: the corner argument stays on `slab_enter` while the arithmetic moved to `run` and `Beam` | style (likely) | absent | UNILATERAL A | doc-or-claim | I | - |
| 41 | `EdgeMeets.lines` no longer holds what its doc says (:3043, :3246, :4600) | absent | style (sure) | UNILATERAL B | doc-or-claim | - | I |
| 42 | Two ways to a selection's ball give different windows (`QueryFaces::ball`, `selection_ball`) | absent | style (likely) | UNILATERAL B | code | - | I |
| 43 | Five types for one index | absent | style (unsure) | UNILATERAL B | code | - | I |
| 44 | `a_face_with_no_cover_refuses_every_query` stays green with the poison box pruned, so it does not test its subject | absent (cites a PR row for the no-cover refusal) | style (likely) | UNILATERAL B | test-gap | - | I |
| 45 | Public `point_in_solid` on a finished body still reads every face | remark ("As a user") | absent | UNILATERAL A | remark | I | - |

### Claims both report as held (not findings, not counted)

| Claim | A | B |
|---|---|---|
| 1. No face wrongly left out at f64 | held, about 80,000 queries | holds, 12,815 definite points and 18 more fixtures |
| 2. Clear edges are right, at the cost in row 1 | held | held |
| 3. Beam | held, 2M beams | holds, 3.0M members |
| 4. Stale index | held; threads by inspection | holds by inspection; no threaded run |
| 6. Drives | held, 164 drives | holds, 28 + 220 drives |
| 7. Side at infinity | held by inspection | holds by inspection |

Coverage gaps that each states (slow rows not run, demo tour unfinished) are not coded as findings.

### Judgement calls

- **J1 (row 7).** A names the gate as red but takes it for a known red, not a finding. Rule 6 makes a finding unilateral only if the other side "never mentioned it at any severity", so it cannot be UNILATERAL. If the adjudicator reads "mentioned" as "raised as a defect", row 7 becomes UNILATERAL B, MAJOR, code, demonstrated, and a second tally candidate.
- **J2 (row 14).** A lists "the origin's low ends for its brackets" as surviving and "a point's low corner" as killed. B's survivor is "the point entered by its low ends alone (`BoxReads::held`)". They are joined because both survive the PR's rows and are caught by the reviewer's own oracle. If B's mutant is A's killed one, row 14 splits in two and the reports disagree on a fact. No tally effect.
- **J3 (row 10).** B mentions "7 near-only answers" that were right, but not a frame-dependent loss, an unreported kind, or the sentence at :1937. Coded unilateral. No tally effect.
- **J4 (row 2).** B's M1 is split because each red has its own cause and its own fix. If M1 is taken as one defect ("the PR leaves reds it does not own up to"), it is BILATERAL through rows 3, 4 and 6, and there is no candidate.

## Disagreements of fact

1. **Tilted-cut row on the merge base (rows 4, 5).** A: already red on main at its second assertion, (18, 31, 15) against (18, 33, 13). B: green on the merge base.
2. **`system-libm-calls.sh` on the merge base (row 7).** A: "red (known)", with no run on the base stated. B: passes on the merge base, and the brief is wrong.
3. **`axis_projection` (row 9).** A: aborts on both trees (at the head a stack overflow at opt 0; passes with a 128 MB stack). B: passes at the head. Stack or build settings may explain it.
4. **Row 1 at eps 1e-6.** A: no near/full difference in its eps 1e-6 Interval runs. B: the refusals occur at 1e-6, 1e-9 and 1e-12. The box widths may differ.
5. **Near against full at f64 (row 10).** A: a pose at f64 scale where the full read refuses and the near read says `Out`. B: "holds at f64", 0 differences on 18 fixtures; its own 7 near-only answers are not given a scalar. The poses may differ.
6. **Stale index of a moved body (row 15).** A: a stale moved index is killed, and the suites check every held reading. B: only the f64 one is caught; a dual's is caught by no row.

Apparent only: the leaf intervals in row 4 differ by exactly 0.1 (A gives lifts, B gives lift offsets), which fits one pair of leaves at a witness lift of -0.1.

## Counts

45 rows: **23 BILATERAL, 9 UNILATERAL A, 13 UNILATERAL B.**

| Severity | UNILATERAL A | UNILATERAL B |
|---|---|---|
| MAJOR | 0 | 1 (row 2) |
| MINOR | 2 (5, 10) | 6 (12, 15, 16, 17, 18, 19) |
| NOTE | 0 | 0 |
| style | 6 (33, 36, 37, 38, 39, 40) | 5 (34, 41, 42, 43, 44) |
| claim / remark | 1 (45) | 1 (28) |

| Bilateral, A / B | Rows |
|---|---|
| MAJOR / MINOR | 1 |
| MINOR / MAJOR | 3, 4, 6 |
| remark / MAJOR | 7 |
| MINOR / NOTE | 11 |
| claim / MINOR | 13, 14 |
| style / NOTE | 26 |
| NOTE / remark | 23 |
| same on both sides | 8, 9, 20, 21, 22, 24, 25, 27, 29, 30, 31, 32, 35 |

## Severity divergences

Ten: rows 1, 3, 4, 6, 7, 11, 13, 14, 23 and 26. Five cross the MAJOR line: row 1 (A higher) and rows 3, 4, 6 and 7 (B higher). No bilateral row is MAJOR on both sides.

## Tally candidates under rule 6

| Row | (a) unilateral and MAJOR | (b) class | (c) dedup | (d) demonstrated | (e) fair pair | Result |
|---|---|---|---|---|---|---|
| 1 (A MAJOR) | no, bilateral | yes, code | one defect | yes, both | see below | excluded by (a) |
| 2 (B MAJOR) | **yes** | **yes**, test-gap | **yes**, own cause and fix (J4) | **yes**, red at the head and green on the base | **nothing seen against it**; to confirm | **CANDIDATE, B** |
| 3 (B MAJOR) | no, bilateral | yes, test-gap | own row | yes, both | see below | excluded by (a) |
| 4 (B MAJOR) | no, bilateral | yes, test-gap | own row | yes, both | see below | excluded by (a) |
| 6 (B MAJOR) | no, bilateral | yes, code | own gate | yes, both | see below | excluded by (a) |
| 7 (B MAJOR) | no, A mentions it (J1) | yes, code | own gate | yes, B on both trees | see below | excluded by (a) |

**(e)** Both reports are complete, with a verdict and every section, and neither says that the review was interrupted. Both cut off some long test runs, which is not a truncated review. Rule 6 (e) also cites "item 4", whose text is not in the file given to the coder, so the orchestrator has to confirm that part.

**Result: one candidate, row 2, raised by B and absent from A. No candidate from A.** It depends on J4, and J1 could add a second.
