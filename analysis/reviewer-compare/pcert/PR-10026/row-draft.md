# PR 10026: a closed spline chart is read in its cover past the seam

- **Protocol:** a1a39cc344c
- **Unit:** PCERT, `a-closed-spline-charts-image-across-its-seam-is-read-on-the-extension`, with `a-lifted-copy-on-a-closed-spline-chart-has-no-placement-term`. Kernel code in geom-core's tensor composite, geom-brep's certificates and wedge, topo's quadrature and sectors.
- **Letter:** H. **Tier:** dual, because it widens what a soundness certificate accepts. **Review:** FULL, a concurrent pair on one frozen head, one brief.
- **Draw:** byte 22, 2026-12-23T10:14:09Z → R1 is Opus, R2 is Fable. Frozen head `d0b1c60587`.
- **Models:** implementer Opus 5.6; R1 Opus 5.6; R2 Fable 5.2; fix passes Opus 5.6 (the implementer's session); R1's delta review Opus 5.6 (the same session); blind coder Opus 5.6 (a fresh agent); orchestrator Opus 5.6. Each as the harness reports it served.

## The implementation

| | R1 | R2 |
|---|---|---|
| verdict | NOT-MERGEABLE-AS-IS | APPROVE-WITH-FIXES |
| MAJOR / MINOR / NOTE | 1 / 4 / 2 | 1 / 3 / 4 |
| idiom and structure | 4: one reading serves limb 2 and the fitted door, and the cover has its own module | 3: one home for closure and the escape, but a second locator and four spellings of the wrap |
| test quality | 3: strong at the door, blind where a moved break is inexact | 3: the gap, both-sides and lifted-copy rows go red, eight mutants survive |
| doc and comment honesty | 3: candid about limits, but the key soundness comment is false | 3: candid about what does not finish, but the seam-end comment and the sweep's claim overstate |

- **R1's MAJOR**, DEMONSTRATED: a span along a seam is charged the other side's row only at its two ends, so a row 8.0e-2 m off its wall certifies at 2.4e-14 on a domain whose length rounds.
- **R2's MAJOR**, BY-INSPECTION: three readers of a placed row's raw coordinates (`chart_station_jets`, `sector_face`, `offset_meters`) are neither fixed nor filed.
- **Spec deviations:** reported: the volume lane's refusal. Not reported: the missed readers, against the spec's "fix or file each" (both).
- **Hosted CI on the first pushed head:** the gate never ran (a draft, in busy mode).
- **Fix pass:** every item of the adjudicated union; 8 commits, +1,367 −339 summed over them, tracker rows included. A last pass off the delta review: 4 files, +326 −56.

## The findings

| finding | R1 | R2 | adjudication |
|---|---|---|---|
| a span along a seam charged at its ends alone | MAJOR, DEMONSTRATED | MINOR, DEMONSTRATED | TAKEN |
| the sweep of pointwise readers is incomplete | MINOR, DEMONSTRATED for one reader | MAJOR, BY-INSPECTION | TAKEN |
| closure ignores the weights | in its MAJOR, DEMONSTRATED | NOTE | TAKEN: nothing accepts on it, written on the row that owns it |
| parts of the seam mechanism unpinned | MINOR, DEMONSTRATED | MINOR, DEMONSTRATED | TAKEN |
| the extra turn, and an image astride the domain's end, unpinned | not raised | in the same MINOR, DEMONSTRATED | TAKEN |
| the volume pad unpinned | MINOR, BY-INSPECTION | in the same MINOR, BY-INSPECTION | TAKEN |
| the README is cited for a rule that it does not state | MINOR | not raised | TAKEN |
| seven of the rows are in the slow set | not raised | MINOR, BY-INSPECTION | ARGUED DOWN: they run on every PR that edits their files |
| the suites predate the last merge of main | NOTE | in its report | TAKEN: run again on the fix pass |
| an image touching `u = hi` from inside is charged no gap | NOTE, BY-INSPECTION | not raised | TAKEN: said in the module |
| the volume lane refuses a case that main answered | says that none is lost | NOTE, unsure | TAKEN: run on main, disclosed, accepted |
| the wide window's `+∞` is a cost guard | not raised | NOTE, DEMONSTRATED | TAKEN |
| new loud refusals | not raised | NOTE | TAKEN: disclosed |
| spellings of the wrap | style | style | TAKEN |
| the `LazyCell` reading | style | not raised | ARGUED DOWN |
| the `InfSpeed` arm, the `Inventory` label, the re-exports' visibility | not raised | style | ARGUED DOWN |

- **R1's delta review**, on `dc1c10705`: APPROVE-WITH-FIXES, 0 / 1 / 2, all TAKEN. The MINOR, DEMONSTRATED: a placed rim that starts a rounding before a creased seam is charged the seam's corner and reads in band. It came in with the fix pass.
- **Adjudication:** by the orchestrator, UNBLINDED.
- **Correspondence:** blind coding byte 173 → A is R2, B is R1. 31 findings: 12 bilateral, both MAJORs among them; 14 unilateral to R2 (3 MINOR, 3 NOTE, 8 style); 5 to R1 (1 MINOR, 1 NOTE, 3 style). **No tally candidate.** Three contradictions of fact: the largest false accept (R2 put it at the band's zero, R1 ran one of 8.0e-2 m), a net closed in points and not in weights (R2 called it sound without running one, R1 ran one that is not), and the volume lane's lost answer (R2's doubt was right).
- **Kept:** `A.md`, `B.md` and `coding.md` under `analysis/reviewer-compare/pcert/PR-10026/` on `analysis/reviewer-compare/pcert-1223`.
- **Executed:** both. R1: 10 mutants, a composite fuzz, a table along seams, the door on head and base, wedge verdicts, splits. R2: 18 mutants, and a fuzz of 4,112 spans.

## Time and tokens

| phase | wall-clock | input | output | cache write | cache read |
|---|---|---|---|---|---|
| implementation | 5 h 52 min (05:00:51Z to 10:53:01Z) | 20,417 | 262,641 | 1,329,865 | 59,708,228 |
| R1 | 37 min (10:14:53Z to 10:52:15Z) | about 620 | about 60,842 | about 303,955 | about 11,798,284 |
| R2 | 25 min (10:14:55Z to 10:39:47Z) | 313 | 112,106 | 626,710 | 24,512,620 |
| fix pass, its last mutant runs included | 3 h 8 min (10:54Z to 14:01:47Z) | 19,299 | 131,872 | 495,121 | 22,979,043 |
| R1's delta review | 28 min (14:03Z to 14:30:45Z) | 1,800 | 63,373 | 557,633 | 8,118,741 |
| last pass | LAST | | | | |
| blind coding | missing | missing | missing | missing | missing |

R1's first figures are its session's total less its delta review's.

- **Dispatch to merge:** 05:00:51Z to about MERGE

## Relaxations

- The pair was dispatched before the implementer's report; the head held still.
- The fix pass was dispatched before the blind coding returned.
- R2 did not read the fix pass. The orchestrator read the last pass.
