# Blind coding: reviews A and B of PR #9774

Coded under rules 6 and 7. Criterion (e) is left to the orchestrator.

Criteria columns: (a) unilateral and MAJOR; (b) class is code / test-gap / contract-API; (c) one row per underlying defect, "merged" where several mentions were folded; (d) demonstrated by execution. "Logs" means read from existing run logs or metadata, not a probe; it is coded as not meeting (d).

| # | Defect | A | B | Correspondence | Class | Evidence A | Evidence B | a | b | c | d |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | The widening (non-point one-record sphere is read) has no committed row; restoring the value gate leaves 22/22 green | 1 MINOR; also claim 4, Ratings | 1 MINOR; also claim 4, Ratings | BILATERAL, same severity | test-gap | DEMONSTRATED | DEMONSTRATED (also a candidate row, green on head, red on mutants) | no | yes | merged | yes |
| 2 | "One body, no motion" is enforced only by `debug_assert`; `Window.record`'s doc states it as a fact | 4 NOTE + STYLE Q2 | 6 NOTE + STYLE Q2 (second half) | BILATERAL, same severity | code (A) / doc (B) | BY INSPECTION | BY INSPECTION | no | yes | merged | no |
| 3 | Reading now reaches interval / wide-bracket data; not stated, no row | 5 NOTE | 5 NOTE; also Deviations | BILATERAL, same severity | test-gap (doc facet) | BY INSPECTION | BY INSPECTION | no | yes | merged | no |
| 4 | Record-identity test spelled twice (`one_sphere`, `declared_chart`), no shared home | STYLE Q1 | STYLE Q1 | BILATERAL | code | BY INSPECTION | BY INSPECTION | no | yes | yes | no |
| 5 | Kind check made in both `one_sphere` and `LocalMemo::frontier`; the code does not say so | STYLE Q1/Q7 | STYLE Q1 | BILATERAL | code (doc facet) | BY INSPECTION | BY INSPECTION | no | yes | yes | no |
| 6 | Stale "one sphere as values" sentence in the open two-lunes tracker row | 2 MINOR; also claim 6, Deviations | not raised as a defect (claim 6 says "the tracker note" remains) | UNILATERAL-A | doc | BY INSPECTION | - | no | no | merged | no |
| 7 | Pins-table runs are on probe commits, not the frozen head; body silent | 3 NOTE; also claim 5, Deviations | - | UNILATERAL-A | claim | labelled DEMONSTRATED (logs: run metadata) | - | no | no | merged | no |
| 8 | Dispatch premise wrong: single lune balls were not read on main either, so the widened class is ordinary bodies | 6 NOTE | - | UNILATERAL-A | claim | logs | - | no | no | yes | no |
| 9 | `Window.record` caches a value derivable from `face` and `body`; fields can disagree | STYLE Q7 | not raised (claim 6: "in the right place") | UNILATERAL-A | code | BY INSPECTION | - | no | yes | yes | no |
| 10 | `one_sphere` checks only `x`'s kind; the invariant covering `y` is not stated | STYLE Q7 | - | UNILATERAL-A | doc | BY INSPECTION | - | no | no | yes | no |
| 11 | Tilted-rows assertion, presumably vacuous on main, is now load-bearing and unremarked | STYLE Q3/Q4 | - | UNILATERAL-A | doc | BY INSPECTION | - | no | no | yes | no |
| 12 | Honeone note cites `declared_chart` by a stale line number (predates the PR) | STYLE Q4 | - | UNILATERAL-A | doc | BY INSPECTION | - | no | no | yes | no |
| 13 | Two-records row uses `rechart_in_place` without dropping stranded rows | STYLE Q3 | - | UNILATERAL-A | test-gap | BY INSPECTION | - | no | yes | yes | no |
| 14 | Cost measurement lives only in the PR body, with no guard | STYLE Q6 | - (see 15) | UNILATERAL-A | claim | BY INSPECTION | - | no | no | yes | no |
| 15 | Cost understated: 1.9 to 3.7 times more time per split, and longer runs where the budget is still spent | - (see 14) | 3 MINOR; also claim 5, Ratings | UNILATERAL-B | claim | - | logs | no | no | merged | no |
| 16 | Tier 3 accepts two records of one sphere, and such a body can go from Embedded to Refused; body lists it as unverified and says "None found" | not raised (claim 3 leaves the tier 3 item open) | 2 MINOR; also claim 3, STYLE Q6, Deviations | UNILATERAL-B | code (verdict change), claim facet | - | DEMONSTRATED | no | yes | merged | yes |
| 17 | Body states main's verdict at the other three ε; main was run only at default ε | - | 4 NOTE; also claim 5, Ratings | UNILATERAL-B | claim | - | logs | no | no | merged | no |
| 18 | "Two faces of one sphere" still states the scope at 11 sites; the gate is now one record | - | STYLE Q4/Q5; also Ratings | UNILATERAL-B | doc | - | BY INSPECTION | no | no | merged | no |
| 19 | Walk half of the two-records row passes on any unrelated refusal; does not assert a split | - | STYLE Q3 | UNILATERAL-B | test-gap | - | BY INSPECTION | no | yes | yes | no |
| 20 | One row carries four claims; two mutants redden the same test name | - | STYLE Q3/Q7 | UNILATERAL-B | test-gap | - | BY INSPECTION | no | yes | yes | no |
| 21 | `one_sphere`'s doc is about as long as its body | - | STYLE Q2 (first half) | UNILATERAL-B | doc | - | BY INSPECTION | no | no | yes | no |
| 22 | No row found naming `window_of`'s uncertified-datum refusal, which the deleted row used to cover | - | prose, claim 4 | UNILATERAL-B | test-gap | - | BY INSPECTION | no | yes | yes | no |
| 23 | Finiteness and equality are not re-checked elsewhere "as such" (correction to the claim; harmless) | not raised as a correction (claim 1: finite check "not needed") | prose, claim 1 | UNILATERAL-B | claim | - | BY INSPECTION | no | no | yes | no |
| 24 | Body says the first three commits carry a co-author trailer; all three PR commits to the head do | - | prose, Deviations | UNILATERAL-B | claim | - | BY INSPECTION | no | no | yes | no |

## Counts

- Distinct defects: 24
- Bilateral: 5 (rows 1 to 5). No severity divergence.
- Unilateral A: 9 (rows 6 to 14): 1 MINOR, 2 NOTE, 6 STYLE.
- Unilateral B: 10 (rows 15 to 24): 2 MINOR, 1 NOTE, 4 STYLE, 3 prose.
- Tally candidates: **0**. Neither review raised a MAJOR, so every row fails (a).
- Closest to the tally: row 16, which meets (b), (c) and (d) and fails only (a).

## Contradictions

1. **Live-gate runs.** A: "both blockers green, seven red on both". B: 9 red on the base, 7 plus the probe on the head. The base counts differ as written.
2. **Coverage lost with the deleted row.** A: it went with the comparison, except for the widening pin. B: the uncertified-datum case now has no row that B could find (`unsure`).
3. **Whether the measurements say what the body says.** A: yes, with one omission (row 7). B: yes, except rows 15 and 17. Neither lists the other's exceptions.
4. **Evidence for the widening.** B: the only evidence is the two-lunes probe. A, finding 6: the single lune balls also show it (123 and 121 splits on main, 63 and 65 here).
5. **Author's mutant diffs.** A: branches deleted, diffs could not be checked. B: "I read their diffs and logs".
6. **`Window.record` (judgement, not fact).** A: a derivable cache. B: in the right place.

Not a contradiction: A's "now not asked is empty" is limited to the corpus that ran, and B's counterexample (row 16) is a body B built outside it.

## Hard calls

- **Row 16, class.** B asks only for a PR body correction and says it does not block, which points to claim. Coded code because what was demonstrated is a changed verdict. No effect on the tally: (a) fails either way.
- **Row 16, unilateral.** A repeats that the tier 3 item is unverified, but raises no defect and does not mention a changed verdict.
- **Row 6, unilateral.** B says "the tracker note" remains, without naming the file or calling it stale. That is not raising the defect. Read strictly as "mentioned", it would be bilateral (6 / 8 / 10).
- **Rows 14 and 15, not merged.** Both concern the cost note, but A's point is a missing guard and B's is that the figures mislead. Fixing one leaves the other.
- **Row 2, merged.** A frames a weaker release guard and B an overclaiming doc. Both trace to one invariant that only a `debug_assert` holds.
- **Row 23, unilateral.** A notes that the finite check is unneeded but does not say the claim needs correcting.
- **"Logs" evidence (rows 7, 8, 15, 17).** Coded as not meeting (d), although A labels row 7 DEMONSTRATED. All four are claim class and fail (a) and (b) regardless.
