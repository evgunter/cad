# Blind coding of reports A and B

Read: the two reports and rule 6 only. No code was run, and no reviewer's claim was checked.
"Executed" means that the report says it was shown by running something.

## 1. Labelled findings, one row for each underlying defect

| # | defect | coding | severity A | severity B | class | executed A | executed B |
|---|---|---|---|---|---|---|---|
| 1 | When the two walls' seams meet the rim a few degrees apart, their crossings can come in another order on the trims than on the rim, and the order check refuses an intact body as `BodyNotIntact` (A M1, A S1) | UNILATERAL A | MAJOR | - | code | yes | - |
| 2 | A one-vertex rim where both walls' seams meet at that vertex, not in one plane, refuses with the untrue "does not cross ... exactly once" (A M2, B MINOR 2) | BILATERAL | MINOR | MINOR | code | yes | yes |
| 3 | Near a tangent seam the crossing solve goes to the wrong section of the band, so a crossing that exists is refused with that same sentence (B MINOR 1) | UNILATERAL B | - | MINOR | code | - | yes |
| 4 | A seam in the strip that does not meet the rim refuses `RingClearance`, and the PR does not say so (A M3; B MINOR 5 and claim 2) | BILATERAL | MINOR | MINOR, as one item of its MINOR 5 | doc or claim only | yes | yes |
| 5 | The rest of the PR's refusal table is incomplete (B MINOR 5; A claim 7) | BILATERAL | unlabelled, claim 7 | MINOR | doc or claim only | in part | in part |
| 6 | The new "no two crossings share their record" assertion cannot see a lost sense, and its comment and the PR overstate it (A M4, S2; B MINOR 3, S9) | BILATERAL | MINOR | MINOR | test-gap | yes | yes |
| 7 | No row holds the choice of closure (A M5, B MINOR 6) | BILATERAL | MINOR | MINOR | test-gap | yes | yes, not on tee and shaft |
| 8 | No row holds the `in_a_section` check (A M5, B MINOR 6) | BILATERAL | MINOR | MINOR | test-gap | yes | yes, not on tee and shaft |
| 9 | No row holds the order check (A M5) | UNILATERAL A | MINOR | - | test-gap | yes | - |
| 10 | No row holds the host rule, which decides a persisted name (A M5) | UNILATERAL A | MINOR | - | test-gap | yes | - |
| 11 | No test holds seven refusal sentences of `fitted.rs`, so one row of the PR's table is unheld (B MINOR 6) | UNILATERAL B | - | MINOR | test-gap | - | no, a text search |
| 12 | The PR does not say that a grown band can now be carved though nothing reads it against its own far parts (B MINOR 4) | UNILATERAL B | - | MINOR | doc or claim only | - | no |
| 13 | `Host` and `Mate` of a fitted band's trims can swap under a radius edit (A N1) | UNILATERAL A | NOTE | - | contract-API | yes at the kernel, not at a document | - |
| 14 | `BandSlit` may change its name when an edit reorders keys (B NOTE 8) | UNILATERAL B | - | NOTE | contract-API | - | no |
| 15 | `name_blend` can now refuse where it named before, and the PR does not say so, nor that a seam-edge line's sense is `Through` (A N2) | UNILATERAL A | NOTE | - | contract-API | no | - |
| 16 | A crossing minted twice by a fault is now a silent tie (B NOTE 7) | UNILATERAL B | - | NOTE | code | - | no |
| 17 | The order of the requests can change which refusal is given (B NOTE 9) | UNILATERAL B | - | NOTE | contract-API | - | yes |
| 18 | Refusals of a fitted band say "annulus" (A N3, S3; B S7) | BILATERAL | NOTE | unlabelled, style | code (message text) | no | no |

Rows where the coding is a judgement:

- **1 against 2.** A calls its M2 "the same class as M1": two seams that share, or nearly share, a place on the rim. If they were one defect, row 1 would be BILATERAL and the tally empty. I coded two. The sites differ (order check; closure), so do the error classes (`BodyNotIntact`; `UnsupportedChain`), and B's cause for row 2 is that the closure must lie on both seams' half-planes, with no word of order. B also found that a turn of 0.01 degrees cures row 2, whereas row 1 is a window of about 10 degrees.
- **1 against 3.** Both are intact bodies refused because of where a seam lies. I coded two: row 3 is one seam near tangency with the solve on the wrong section, row 1 is the order of two seams' crossings.
- **2 against 3.** They share a sentence, but B gives them different causes, so two rows.
- **4 and 5.** Row 4 could be folded into row 5. I kept it apart because A raised it as its own finding with its own cases. The reviewers differ on it: A minds that an invisible seam decides, B says that the refusal is as it should be. A calls the refusal safe and the disclosure missing, hence doc or claim only. Either way it is BILATERAL.
- **5.** A names the order refusal, row 2's, `RingClearance` and "two seams of one support"; B names the last three and also `FaceClearance`, `ReachSpent`, `Unfitted`, the touching seam and "another band of the request takes this edge". Only B says that the printed recourse does not help.
- **7 to 11.** A M5 and B MINOR 6 are bundles that overlap in part, so I split them by the thing unheld. As bundles they would be one BILATERAL row.
- **7.** The plants differ ("always the first"; preference inverted), but the unheld decision is the same.
- **9.** It concerns the check of row 1, but as a missing test and not as a false refusal, so it has its own row.
- **13 and 14.** Both are names that hang on edge-key order. They are different names set at different places, so two rows.
- **18.** Could be read as doc only; no tally effect.

## 2. Style and unlabelled items

**Both**
- The carve is told in `cycle.rs` and again in the head of `surgery.rs` (A S4, B S2).
- A later split or boolean that meets the band refuses on its surface kind, and the PR does not say so.
- The full gate has not run on this head, because the PR is a draft.

**A only**
- S5: a four-line `cfg_attr` stands four times.
- S6: the doc of `sense` makes a claim with no bound.
- S7: `halves` has a silent else.
- S8: `plan` is one long function.
- Leaving slits out of the birth record stays green.
- The hole's rims and the shaft's ends are not accepted in one request (A takes this as main's own limit).

**B only**
- S1: `try_map_images` keeps a `BandRow` whose direction a reversal would falsify; a trap, no caller wrong today.
- S3: the public `band_faces` doc is stale.
- S4: "hostless host" docs are stale.
- S5: the mixed rim keeps its own trim loop.
- S6: `meridian_splits` and `rim_feet` docs are untrue for the fitted caller.
- S8: `trims: [None, None]` in every arc.
- S10: one sentence serves four states (A touches this only through row 2).
- The only document-level guard of the new bodies' names is skipped unless `CAD_PY_SLOW=1`.
- The drilled ball and the out-of-square rods have no volume check.

## 3. Tally by rule 6

There is one UNILATERAL MAJOR, row 1 (A M1).

- **(a) Unilateral, and raised as MAJOR: yes.** B nowhere mentions the order check, `BodyNotIntact`, or two seams close together that are not coincident. This rests on keeping row 1 apart from rows 2 and 3.
- **(b) Class: yes, code.** An intact body gets a refusal, and the refusal says that the body is broken. That the PR does not disclose it is secondary.
- **(c) Dedup: counts once.** A M1, A S1 and M1's mention in A's claim 7 are one defect.
- **(d) Executed: yes, on A's word.** A reports refusals at 1.1, 1.15, 1.2 and 1.22 rad, builds at 1.04 and 1.24, the same refusal on a tee, and 2 of 60 random shafts. B neither confirms nor contradicts it.
- **(e) Fair pair: nothing against it in the reports.** Both read as complete, name the same commit and end in a verdict.

**It enters. Tally: A 1, B 0**, on condition of (e).

What the reports alone cannot decide:
- whether either review was interrupted, or the pair fails item 4, which I was not given to read;
- whether A's M1 reproduces, and whether rows 1 and 2 share a root cause in the code;
- whether MAJOR is the right severity. Rule 6 counts the severity as raised.

Unilateral MINORs, recorded and not tallied: A rows 9, 10; B rows 3, 11, 12.

## 4. Counts as labelled

| | MAJOR | MINOR | NOTE | verdict |
|---|---|---|---|---|
| A | 1 | 4 | 3 | APPROVE-WITH-FIXES |
| B | 0 | 6 | 3 | APPROVE-WITH-FIXES |

Rows: 18, of which 7 BILATERAL (2, 4, 5, 6, 7, 8, 18), 5 UNILATERAL A (1, 9, 10, 13, 15) and 6 UNILATERAL B (3, 11, 12, 14, 16, 17).
