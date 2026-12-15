# PR #9355: blind correspondence coding (rules 6–7)

The coder read only A.md, B.md and DUAL-REVIEW-PROTOCOL.md. Both reviews are at frozen head `67e1d0259b`, and both verdicts are APPROVE-WITH-FIXES.

Severity labels: MAJOR / MINOR / NOTE are the findings' own labels. "style" means a Style-section item, and A's style items are numbered S1–S12.

## Matched findings

| # | Defect | A | A sev | B | B sev | Code | Evidence | Divergence |
|---|---|---|---|---|---|---|---|---|
| 1 | Distance-path call site `clearance.rs:2797` has no pin | F1 | MINOR | F2, F1(i) | MINOR | BILATERAL | both DEMONSTRATED (mutant survives) | none |
| 2 | Soundness-bearing checks survive mutation together (headline) | F2 | MINOR | F1 (+ style Q3) | MINOR | BILATERAL | both DEMONSTRATED | none |
| 2a | North-pole clause of step 2 unpinned | F2(a) | MINOR | F1(a) | MINOR | BILATERAL | DEMONSTRATED both | none |
| 2b | `one_sphere_value` origin/axis/`u_ref` comparisons unpinned | F2(b) | MINOR | F1(b) | MINOR | BILATERAL | DEMONSTRATED both | none |
| 2c | Capped-cell gate `clearance.rs:3279` unpinned | F2(c) (also the same-face gate) | MINOR | F1(d) | MINOR | BILATERAL | DEMONSTRATED both | none |
| 2d | Cell/pair turn ladder beyond k = 0 unpinned | F2(e) | MINOR | F1(e) | MINOR | BILATERAL | DEMONSTRATED both | none |
| 2e | Mark copies beyond j = 0 unpinned | F2(f) | MINOR | F1(f) | MINOR | BILATERAL | DEMONSTRATED both | none |
| 2f | `inside` station check unpinned | F2(h) | MINOR | F1(g) | MINOR | BILATERAL | DEMONSTRATED both | none |
| 2g | Site widened to override `Refuse`/`Cusp` survives | F2(d) | MINOR | — (B claim 4 is by inspection only) | — | UNILATERAL A | DEMONSTRATED | — |
| 2h | Pole-joint latitude condition dropped survives | F2(g) | MINOR | — | — | UNILATERAL A | DEMONSTRATED | — |
| 2i | Closed-form meridian slack widened to 0.5 survives | F2(i) | MINOR | — | — | UNILATERAL A | DEMONSTRATED | — |
| 2j | `sv` range check deletion survives | — | — | F1(h) | MINOR | UNILATERAL B | DEMONSTRATED | — |
| 3 | Second `one_sphere_value(ox, oy)` call is dead under `injective` | S6 | style | F1(c) + style Q7 (dead) | MINOR / style | BILATERAL | B DEMONSTRATED (deletion survives); A by inspection | A style vs B MINOR (B files it inside the F1 mutant set) |
| 4 | `sphere_frontier` closed-form and latitude-line arms are run by no row | F3 | MINOR | — | — | UNILATERAL A | DEMONSTRATED (dump run) | — |
| 5 | `clearance.rs` module doc ("where a verdict is loose", ~100–126) does not name the new reading | F4 (first bullet) | MINOR | style Q4/Q5 (clearance) | style | BILATERAL | by inspection | A MINOR vs B style |
| 6 | `injective.rs` "ε concessions" / arms docs omit the new reading's concessions | F4 (second bullet) | MINOR | style Q4/Q5 (injective) | style | BILATERAL | by inspection | A MINOR vs B style |
| 7 | "A few ulps" summary overstates; the real bound rests on premise P | F5 | NOTE | — (B style Q2 remarks that step 5 leans on an unenforced "by P", a different point) | — | UNILATERAL A | by inspection | — |
| 8 | `one_sphere_value` asks `is_certified()` but does not require it (NaN bits compare equal) | F6 | NOTE | — | — | UNILATERAL A | by inspection | — |
| 9 | Walk row is not vacuous (touching site off makes it go red) | F7 | NOTE (positive) | claim 5 (not a finding) | — | BILATERAL (observation, not a defect) | both DEMONSTRATED | — |
| 10 | Census note omits pole latitudes `s.hi()`/`n.lo()` | F8 | NOTE | — | — | UNILATERAL A | by inspection | — |
| 11 | "12 rows green" needs the slow set | F9 | NOTE | — (B mentions `slow=true` only for census in claim 6) | — | UNILATERAL A | by inspection | — |
| 12 | Mutant evidence predates the final head; positive row red in all eight from the harness defect, so the body overstates | — (A F7 accepts the mutants from lane logs; A S9 sees the same red-in-all-eight fact as a test-design gap) | — | F3 | MINOR | UNILATERAL B | by inspection (B did not rerun) | — |
| 13 | Meridian mark's `v` taken from the joints' hull, not the row's boxes; unchecked | S10 | style (unsure) | F4 | NOTE | BILATERAL | by inspection both | A style vs B NOTE |
| 14 | Walk row runs on `Facts::default()`, a state production cannot reach | — | — | F5 | NOTE | UNILATERAL B | by inspection | — |
| 15 | Near-pole reading still declines; disclosed "Owed" | S12 (scheduled, nothing owed) | style | F6 | NOTE | BILATERAL (observation, not a defect) | — | A style vs B NOTE |
| 16 | `sphere_frontier` duplicates `pole_boxes`, and its doc wrongly says "as `pole_boxes` refuses it" | S1 | style | style Q1 | style | BILATERAL | — | none |
| 17 | Reader preamble duplicates `sphere_pole_slivers`; `copy` restates `apart` | S2 | style | style Q1 | style | BILATERAL | — | none |
| 18 | `off` closure written twice in `Bound::pair` | S4 | style | style Q1 | style | BILATERAL | — | none |
| 19 | `walked` hand-builds the `Bound` literal, the fourth copy in tests | S5 | style | style Q1 | style | BILATERAL | — | none |
| 20 | Reader's doc-comment proof is longer than the code | S8 | style | style Q2 | style | BILATERAL | — | none |
| 21 | Second chart-equality gate beside `declared_chart` (no key shortcut, no NaN rule) | S3 | style | — (B style Q7 wants one `Frame` equality, which is a different remedy) | — | UNILATERAL A | — | — |
| 22 | Other reader-listing docs stale (`BoundReport::across`, bare-rectangle readers, `Off`) | S7 | style | — (B names only the module docs and the comment at 2766–2779) | — | UNILATERAL A | — | — |
| 23 | `clearance.rs:2766-2779` comment omits `one_sphere` | — | — | style Q4/Q5 (part) | style | UNILATERAL B | — | — |
| 24 | Positive row asserts `read` before the walk, so reader mutants mask the walk assertion | S9 | style | — | — | UNILATERAL A | — | — |
| 25 | Two test modules both named `one_sphere_rows` | S11 | style | — | — | UNILATERAL A | — | — |
| 26 | "Owed" has no unit/issue of its own; witness speed-ups have no guard | — (A S12 says it is scheduled, by the row and an issue) | — | style Q6 | style | UNILATERAL B (contradicts A S12) | — | substantive disagreement |
| 27 | Gate should compare `Frame`s by type equality; `ox` should not be threaded into the reader | — | — | style Q7 | style | UNILATERAL B | — | — |

Coding notes:
- **A F2 says "ten" checks but lists nine, (a)–(i).** B F1 lists nine, and one of them, (i), is the distance site, which A files separately as F1. The two sets share six mutants (2a–2f).
- **Dedup.** B's style Q3 is B F1/F2 under another name and is not coded separately. B F1(i) is the same defect as B F2.
- **Rows 9 and 15** are shared observations, not defects. They are coded for completeness.

## Counts

Defect-bearing items only, so rows 9 and 15 (observations) are excluded, and row 2 is a headline whose sub-items are counted instead.

- **Bilateral: 16** (rows 1, 2a–2f, 3, 5, 6, 13, 16, 17, 18, 19, 20)
- **Unilateral A: 13** (rows 2g, 2h, 2i, 4, 7, 8, 10, 11, 21, 22, 24, 25, plus the same-face gate inside A F2(c), which B's F1(d) does not name; it is counted with 2c, so **12** if that is folded in)
  - Taken as 12: 2g, 2h, 2i, 4, 7, 8, 10, 11, 21, 22, 24, 25.
- **Unilateral B: 6** (rows 2j, 12, 14, 23, 26, 27)

Final: **16 bilateral / 12 unilateral A / 6 unilateral B.**

Unilateral MINORs (rule 6, recorded both directions):
- A: 2g, 2h, 2i (DEMONSTRATED) and 4 (DEMONSTRATED).
- B: 2j (DEMONSTRATED) and 12 (by inspection).

## Severity divergences

- Row 3: A style, B MINOR (as a surviving mutant).
- Rows 5 and 6: A MINOR, B style.
- Row 13: A style (unsure), B NOTE.
- Row 15: A style, B NOTE. This is an observation.
- Row 26 / A S12 is a substantive disagreement, not a severity one. A says the Owed work is scheduled by the row and an issue; B says it has no unit or issue of its own.

Neither review raised any finding as MAJOR.

## Tally

**Tally candidates: none. Tally = 0.**

Rule 6(a) needs a unilateral MAJOR, and neither review raised a MAJOR. The demonstrated unilateral MINORs (A: 2g, 2h, 2i, 4; B: 2j) are recorded but do not count. On fair pair (6(e)), nothing in either report shows an interruption, truncation or method relaxation, but the coder cannot check rule 4 from the reports alone.
