# The corner readings (PR 9588, unit on `oneround/corner-readings-cand`)

- Protocol: `1a8bbd36424`.
- Letter **H**, tier **dual**, logged in `work/oneround/log.md` at 05:49Z on 2026-12-24, before this draw.
- Drawn 2026-12-24T11:06Z: byte **14**, arm **OO: the second reviewer is a second Opus (5.6)**.
- A concurrent pair on the frozen head `53a61dc5ac02a52b310fa76b027fc628cfa9a417`, one brief for both (`briefs/review-corner-readings.md` on `oneround/briefs`).
- Exposure: commits of the unit's branch carry a trailer that names the implementer's model (Opus). Both reviewers see the same history.

## The blind coding

- Coder's labels drawn 2026-12-24T14:18Z: byte **45** (even: A = R1), so **A = R2, B = R1**.
- R1: `108111edeb` on `oneround/review-corner-readings-fcaa1dbd`; dispatched 11:07Z and started 11:28Z, report 14:16Z; Opus 5.6, as its session reports it. Tokens: 128,685 out, 533,584 written to cache, 27,320,480 read from it, 9,705 in. 14 mutants, bodies head and main, probes: executed.
- R2: `8b27c48eb3` on `oneround/review-corner-readings-a7a956b5`; dispatched 11:07Z and started 11:28Z, report 12:49Z; Opus 5.6, as its session reports it. Tokens: 82,768 out, 375,303 written to cache, 21,181,516 read from it, 1,890 in. 14 mutants, body attacks, probes: executed.
- Implementer, up to its frozen head: Opus 5.6 now, since 2026-12-18. Tokens to 14:20Z on 2026-12-24: 789,630 out, 2,671,591 written, 235,258,887 read.
- Both waits before 11:28Z were the account's limit of running sessions.
- `B.md` differs from its report in two phrases: its rows to lift were called "R1" and "R2", which reads as a reviewer's label.

## The orchestrator's correspondence, written before the coding (unblinded)

- Bilateral: the periodic sheet's drop (R1 F1 MAJOR, R2 M1 MAJOR); the joint box (R1 F2 MAJOR, R2 M2 MAJOR); a wide end that names the edge (R1 F3 MINOR, R2 M3 MAJOR); the seam's window (R1 F4 MINOR, R2 M4 MAJOR); readers with no fast row (R1 F5, R2 N1); `rect_corners`' reason (R1 F6, R2 N2); stale sentences (R1 F8, R2 N4 and N5).
- Unilateral, all MINOR or NOTE: R1 F7, F9, F10; R2 N3, T1, T2, T3.
- Tally candidates: none, since no MAJOR is unilateral.

## The blind coding's result, 2026-12-24T14:19Z

Bilateral 8, unilateral A (R2) 4, unilateral B (R1) 3, tally 0. In `coding.md`. It confirms the correspondence above on every MAJOR. The coder was a fresh subagent that read the two stripped reports and the instrument.

## The reads of the fix pass (2026-12-26)

Both reviewers read the fix pass at `83a679031f` from one brief (`briefs/review-corner-readings-fix.md` on `oneround/briefs`), concurrently, in their own sessions. Not coded blind: this is a second round, and the row's counts come from the first.

- R1: NOT-MERGEABLE-AS-IS; 1 MAJOR (DEMONSTRATED at the departure: `rect_corners` names a shared vertex in an enclosure of any width), 1 MINOR, 3 NOTE, 6 style. Report `add7072035`.
- R2: APPROVE-WITH-FIXES; 0 MAJOR, 3 MINOR, 3 NOTE. Report `b27e92ee75`.
- The MAJOR is unilateral, R1's. R2's R3 and R5 name other readers of the same class (`vacuous`, `joints`, `run_on`) at lower severity, and not `rect_corners`. TAKEN.

## The reads of the answer to L1 and N1 (2026-12-27)

Asked 12:23Z, each in its own session, on `git diff c97e00794a 19a9f62f46` alone. The two briefs differ in the reader's own finding and in one question on N2, so nothing here is counted.

- R2: report 13:55Z, `bd693036a6` (`cure.md`). NOT-MERGEABLE-AS-IS; 1 MAJOR (DEMONSTRATED, on a face made by hand: `vacuous` empties a cell from the gap between two readings of one vertex), 1 MINOR, 2 NOTE. N1 cured. TAKEN, all four. About 91 minutes as the reviewer states it, tokens missing in the report; Opus 5.6 as its session reports it.
- R1: report 14:26Z, `976cb364be` (`l1-answer.md`). APPROVE; 0 MAJOR, 0 MINOR, 3 NOTE. L1 cured. TAKEN, all three; its A2 is R2's C3. It did not find R2's MAJOR: asked where the empty cell's ground is secured, it answered "as far as I can show". About 2 h 05 min as the reviewer states it, tokens missing in the report; Opus 5.6 as its session reports it.
- R2, the answer to its C1 (`3bd492ad72`): report 16:06Z, `2478e028e2` (`edge-there.md`). Can merge; 0 MAJOR, 1 MINOR (D1, two corners parted in opposite directions), 1 NOTE (D2). Both TAKEN. About 70 min, tokens missing; Opus 5.6 as its session reports it. The orchestrator reads the change that answers D1.

## Landed

PR 9588 merged on 2026-12-27 at 19:48:36Z (`3b289eb4f8`). The row is on main: `docs/opus-first-log/rows/PR-9588.md`.
