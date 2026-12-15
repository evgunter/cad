# PR 9351 — TESSLANE, the one division of the turn

- **protocol:** `f8f4ecb124`
- **unit:** TESSLANE, `a-thin-torus-less-a-box-folds-past-its-rim-chord`, PR 9351 (`tesslane/one-division`, against `tesslane/ev-one-division`, the branch of `[ev]` PR 9335, which carries it to main)
- **letter / tier:** H, DUAL, a concurrent pair. Reason logged before the draw (`work/tesslane/log.md`, "The one division's difficulty letter is H, logged ahead of its review", on `tesslane/ev-one-division` at `7056e4a83b`, 2026-12-15T06:46Z; the row re-priced M to H in the same commit): "the division decides where every lattice face with a rim puts its columns, the rule behind it was reopened by measurement three times after the designers first agreed it, and the unit carries a second meshing of the faces it moves."
- **draw:** byte **124** → arm **FO** (2026-12-15T13:59Z, at the first review's dispatch; `analysis/second-reviewer/tesslane-one-division`, `draw.md`)
- **frozen head of the pair:** `e59df314664b8107edaf11f982f15a62336cf182`, base `c717fb3e60`; brief `briefs/PR-9351-review-brief.md` @ `45b30d6c10` on `tesslane/review-brief-lens`, identical for both slots, with the implementer's three reports beside it.
- **agents:** implementer and fix pass Opus 5.5 (one session, session_01BJC3B3XBn8SkFcHMfPMQJb; `last_served_model` `claude-opus-5-5` read at 15:01Z, 16:05Z and 17:09Z); R1 Fable 5.2 (session_01BJC3B4q93PYqwP5ijkjvnH, `claude-fable-5-2` read at 14:49Z while running and at 15:02Z after its report); R2 Opus 5.5 (session_01BJC3B3DzurccyH4VFEAGZP, `claude-opus-5-5` read at dispatch and after its report); blind coder, a local subagent of the orchestrator's session, which inherits its model (Fable 5.2, `claude-fable-5-2` as `get_session` reported the session at 15:04Z); orchestrator Fable 5.2 (the same reading).
- **counted:** yes. No method was relaxed for either reviewer and neither review was interrupted (Relaxations, below).

## Quality of the implementation

| | R1 | R2 |
|---|---|---|
| verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| MAJOR / MINOR / NOTE | 0 / 4 / 5, and 9 style bullets | 0 / 2 / 2, and 7 style bullets |
| executed | yes: head and base built; 270 head and 262 base probe meshings (4 torus cells × 5 poses × 3 δ, torus ∪ and ∖ a coaxial ball with and without a box cut, notched cone shells); 7 mutants over 30 to 40 rows; the three red slow rows re-run on the base; one row pushed | yes: head and base built in separate targets; a differential of 687 meshings on each tree; a 54-meshing search for two declines on one rim; the d9 corpus row on both trees; one failing row pushed |
| idiom / structure | 3 | 3 |
| test quality | 3 | 4 |
| doc / comment honesty | 4 | 4 |

- **No MAJOR in either review.** Both report no refusal, panic or invalid mesh on the head across what they built, and both found the base's `FoldedTriangle` refusals gone (R1: 32 of 262 on the base, 0 of 270 on the head; R2: 31 base refusals mesh on the head, none the other way).
- **R1's MINORs.** 1, DEMONSTRATED (two surviving mutants, its own row red on both): "every face of the run reads that one division in its own chart" is unpinned, because every run in the unit's rows has one chart origin and one sense. 2, BY-INSPECTION: a declined point is named by its index, and the laying that applies it settles the count again, so at another count the index names another angle. 3, BY-INSPECTION: `division::asked` skips a lattice face that holds a rim's edge and is in another run. 4, DEMONSTRATED (surviving mutant): `tessellate::touched`'s second loop is pinned by no row.
- **R2's MINORs.** 1, DEMONSTRATED (a failing row at the head): `lines_at` reads a cluster against its first member, so a chain a~b, b~c, a≁c is two lines where the text gives one. 2, BY-INSPECTION (its 54-meshing search found no body): each declined point is judged against its neighbours as laid, and the union is laid with no joint read, so two neighbouring declines can leave a piece past the bound.
- **Rubric evidence, one line each.** Idiom: R1, clear keyed and sorted style, but `lay_run` is 160 lines, two functions take nine arguments and points are named by index; R2, two 9–10-argument functions and a re-derived guard. Tests: R1, a dense mutation table one level down, but the chart map, half of `touched` and the order sorts survive mutation and the bodies share one chart; R2, the rows pin the contract through the door, missing the chain and the joint decline. Docs: R1, constants and untraced causes stated as such, three stale "per edge" docs; R2, untraced items stated as untraced, one module-doc mismatch.
- **Spec deviations.** Reported by the implementer: the spline face's ask not read (filed). Not reported: the chain clusters (R2 MINOR-1; R1 NOTE-6, which reads the text as not deciding it); the out-of-run lattice face's ask (R1 MINOR-3). Neither review found a silent deviation it rated above MINOR.
- **Hosted CI on the implementer's first pushed head:** none ran. The first push is `f605ac1c32` (05:30Z) and the PR opened at 06:06:45Z on `f35a93dadc`; the PR's base had moved and its merge ref was red until 07:20Z, so those pushes got no run. The first hosted run, on `94d7c4b76e`, was red on the unit's own work (the ε inventory row, and three lint gates in `division.rs`), fixed by `28a0138d10`; the first all-green head was `51aaec6f85` (11:10Z).
- **Fix pass.** One list from the union, F1 to F14 (`briefs/PR-9351-fix-list.md` @ `7a6eb0e51e` on `tesslane/review-brief-lens`), sent 15:01:25Z. The unit at the frozen head is 18 files, +4,343 −282 over `crates` and `.config`. The pass is `e59df31466..FINALHEAD`: both reviewers' rows merged, then FIXCOMMITS; 11 files, +787 −132 (8 files, +751 −131 over `crates` and `.config`). Taken: 11 items in code, tests and text (F1 to F7, F9 to F11, and F8's rim read), 3 filed (F12 to F14). Answered and not changed, accepted: F7 (the `unreachable!` stays; what it guards is now held by `touched` taking the declining faces), and two of F8's three pairs (the run-count guard and `asked` ask different questions from their near-twins; the reasons are in the landing entry). The pass found one hole its own fixes opened (a declining face whose points all stand again was not meshed again) and closed it with a row. F6ADDENDUM
- **Hosted CI on the fix pass's head `f360d6043b`:** lint, test (app), mesh budget, closure, merge ref green; slow set 64 of 67, red on the three rows that are main's (`work/green/main-red-four-slow-mesh-rows-since-prs-9006-and-7272.md`), with main's digests. FINALCI

## Quality of the review

- **First reviews, adjudicated together, unblinded** (the orchestrator dispatched both and knew the arm). Each finding was checked in the tree before the list went out (the notes record the four code readings). No finding is marked DUPLICATE; the bilateral ones are named below.
  - R1, TAKEN: MINOR-1 → its row merged; MINOR-2 → F3; MINOR-4 → F4; NOTE-5's test half → F5; NOTE-6 → F1; NOTE-8 → F10; NOTE-9 → F6 (as a probe); claim 14's stale docs and the class "one reader left on the old count" → F11; style: the guard beside `repeat_columns`, the three reads of "rim" → F8; the module doc's omissions, `lay`'s "no row reaches it" → F11; the disclosed and unscheduled items → F13, F14. TAKEN AS FILED, not fixed in this unit: MINOR-3 → F12 (the certificate still holds every triangle, and the remedy re-shapes `asked`, a unit of its own).
  - R2, TAKEN: MINOR-1 → F1, with its row; MINOR-2 → F2; style: `one_between` beside `repeat_columns`, the two spellings of a rim, `asked` as a second door → F8; the module doc against the code → F1; `touched`'s doc → F4; the fold's `unreachable!` → F7; the window with no guard → F9.
  - ARGUED DOWN: R1 NOTE-7 (`declinable` reads the rim's bound and no lattice's own step: that is the text's letter, and the δ read with correction holds the cell); R1 NOTE-5's other half (the same solid keyed otherwise is divided at another phase: a face's key is part of the input, not the order faces are visited; logged as a ruling with its alternative); R2 NOTE-1 (its own "unsure": its count cannot tell a lattice node from a correction point); R2 NOTE-2 and R1's claim-10 remark (the apex read is membership's own read) recorded with no change.
- **The pair's correspondence** (the orchestrator's, written at adjudication, 15:02Z). Bilateral headline: both approve with fixes and neither finds a MAJOR; both hold the division on what they built and both confirm the three red slow rows are the base's. Bilateral findings: the chain clusters in `lines_at` (R2 MINOR and DEMONSTRATED, R1 NOTE and by inspection); `touched`'s unpinned half (R1 MINOR and DEMONSTRATED, R2 style); the run-count guard beside `repeat_columns`; the spellings of a rim; the measured window with no register. Unilateral, R1: the chart map unpinned (MINOR, DEMONSTRATED), index-named declines (MINOR), the out-of-run ask (MINOR), the order sorts surviving mutation, `holds_the_division` over-reading, the route panic's reach, the stale per-edge docs. Unilateral, R2: the joint decline (MINOR, by inspection), `asked` as a second door, the `unreachable!`. Tally candidates: none.
- **Blind coding** (`docs/DUAL-REVIEW-PROTOCOL.md` rules 6 and 7): A/B byte **154** (even: A = R1, B = R2), drawn 15:01Z; committed 15:04Z at `18353eb483`. Result: 24 findings after deduplication; bilateral 7; A-only 13; B-only 4; MAJORs bilateral 0, unilateral 0; unilateral MINORs A 3, B 1; **tally candidates: none**. The coder kept three near-pairs apart as different defects (the two findings in the decline path; the two on `asked`; the detector ambiguity in a helper and in a scratch probe) and says a looser coding would give unilateral MINORs A 1, B 0. Its own re-grade differs on three: the chain clusters MINOR (A had NOTE), `touched`'s half MINOR (B had style only), the stale per-edge docs MINOR (A had style); none to MAJOR.
- **Delta read of the fix pass:** the orchestrator's own, of every production hunk of `e59df31466..f360d6043b`, 16:37Z to 16:39Z; nothing found. No reviewer read the pass. Why: the pass re-shaped `lay_run` (a loop that lets declined points stand again; a rim's own points one a line) and no review read that code, but a wrong division still meets the certificate and the winding read, so its cost is a refusal and not a wrong mesh; the implementer reports no digest or count moved, and the hosted suite agrees.
- **What neither review ran**, and where it went: the constants' measured window (F9: no row can re-take it without code kept for the row; the reason is at the claim sites, and the lemma's row holds what a proof would take); the two untraced causes (F13's item); a run both raised and declining, a floor in a real run, longer and closed runs (F14's item). One and four threads, the other ε rows and cost were read by neither reviewer; the hosted gate runs all three.

## Time (wall-clock, as the harness and the orchestrator's notes report)

| phase | from | to | wall-clock |
|---|---|---|---|
| implementation | 2026-12-15T05:01:15Z (session created) | report 11:35Z; after a merge of the base and one ruling, frozen head pushed 13:30Z, addendum 13:58Z | 6 h 34 m to the report, 8 h 57 m to the addendum |
| first review, R1 | 13:59:27Z | 14:58:00Z | 59 m |
| first review, R2 | 13:59:30Z | 14:20:18Z | 21 m |
| blind coding | byte drawn 15:01Z | committed 15:04Z | 161 s, as the harness reports |
| fix pass | list sent 15:01:25Z | report 17:14:24Z FIXEND | 2 h 13 m to the report |

Dispatch to merge: 2026-12-15T05:01Z to MERGETIME. Waits the agents did not cause, where known: the implementation ran beside two other TESSLANE units' landings and took one merge of its base (ONEROUND's re-read, PR 9026, which it had to reconcile with) and one ruling; the hosted run on the fix pass's head was pushed at 16:34Z, its jobs began at 16:55Z and it concluded at 17:12Z, about 20 minutes of that queued for runners.

## Tokens (as the harness reports them)

| phase | input | output | cache read | cache write | cost, USD |
|---|---|---|---|---|---|
| implementation (the session's total at 15:01Z, its turn ended) | 17,383 | 461,069 | 222,894,082 | 957,560 | 61.55 |
| first review, R1 (its session's total after its report) | 105 | 62,035 | 11,593,946 | 222,529 | 8.36 |
| first review, R2 (its session's total after its report) | 105 | 42,357 | 9,442,193 | 159,292 | 4.01 |
| blind coding | 90,252 tokens in all (3 tool uses) | | | | MISSING (the harness reports no cost for a subagent) |
| fix pass (the session's total after it less the 15:01Z reading) | FIXIN | FIXOUT | FIXCR | FIXCW | FIXUSD |

## Relaxations and anything unusual

- **No method was relaxed for either reviewer.** The two prompts are one text but for the one word naming each slot's row branch, and both point at the one brief.
- **Neither reviewer was nudged or asked anything after dispatch.** R2 (Opus 5.5, the second reviewer of arm FO) reported after 21 minutes of a 120-minute allowance, leaving the constants' window, the thread and ε rows, cost and the untraced causes unrun, and was not sent back: a nudge to one slot is something the other did not get. R1 (Fable 5.2) reported after 59 minutes and names 165 minutes in its own report, which the harness's times do not bear out.
- **The review ran on a red `gate ok`**, for the three slow rows the brief names as main's; both reviewers re-ran them on the base and confirm it.
- **The frozen head did not move while the reviews ran**; both reports say so.
- **A ruling during the implementation:** the decline bound in a run that holds a face read again over δ (the rim's own count one chord finer), put to the orchestrator by the lane and ruled before the freeze; the brief states it as a claim.
- **The fix pass's lane was told at 16:06Z to push** (an hour of work was in one container); a correction back to the brief, which says to push when coherent.
- Adjudication throughout was UNBLINDED.
