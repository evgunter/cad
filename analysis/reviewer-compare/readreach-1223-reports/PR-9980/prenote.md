# PR 9980: correspondence pre-note and figures (orchestrator, unblinded, written before the blind coding)

Frozen head ae2d3b0f44. R1 Fable 5.2, R2 Opus 5.6 (each session's `last_served_model`, read when its report arrived). Implementer Opus 5.6.

**Bilateral**
- `same_number` / `same_frame` answers "same" for two reals over one bracket. R1 MINOR (M3), R2 MINOR (M1, red at the comparator).
- The pocket's door-shut pin stays red with PR 10148 applied. R1 MINOR (M2), R2 MINOR (M2).
- The tilted-cut and pocket rows cannot see an unsound enclosure. R1 NOTE (N1, 2 %), R2 NOTE (N1, 10 %).
- Brackets recorded late re-walk everything. R1 within MINOR M4, R2 NOTE (N4).
- Style: four spellings of "the same number"; the comparison written out three times; `told_reading`/wrapper prose.

**Unilateral, R1**: M1 MAJOR (at a step, the ends leave out f64 members; DEMONSTRATED); cost by number of axes (within M4, MINOR); a parameter minted before its session (N2, NOTE); E12's arm lacks a *Not yet* (N3, NOTE).

**Unilateral, R2**: false contracts at `Sym` on `Bounds::ends`, `unasked_ends`, `structure_ends`, `LaneBox` (M3, MINOR); the moved rim's row is weak (N2, NOTE); `RoundZero` missing from the table (N3, NOTE); a value carried between sessions (N5, NOTE).

**Adjudication (unblinded).** R1 M1: ARGUED DOWN as a defect (ERROR-DESIGN E12 has a member be a real value), TAKEN as a doc fix and as a check of the readers that choose structure from such ends. Everything else TAKEN, except the late-bracket cost (no production path; one line of doc). Tally candidate: R1 M1 alone, and by the adjudication it is no code defect.

**Figures, from `get_session`**
| | R1 | R2 |
|---|---|---|
| dispatch | 19:25:38Z | 19:25:41Z |
| report delivered | 20:40:38Z | 21:53:31Z |
| output tokens | 125,234 | 118,894 |
| cache write | 362,820 | 698,548 |
| cache read | 36,563,788 | 26,429,544 |
| input | 2,024 | 4,845 |

**Relaxations**: none. R1 ran several builds at once where the brief asked for one at a time, and says so. R2 discarded one build that had reused the base's libraries. Both saw the subject line of d967795981.
**Exposure**: the PR body carried an answered question about the reviewers' models for part of the reviews (put back by the lane's stale copy, 19:2xZ to 21:07Z). It names no implementer model. PR comments said that the pair is "the usual" one.
