# Blind coding: PR 12045, reviews A and B

Read: `protocol.md`, `A.md`, `B.md` only. Severities are each review's own.
"Demonstrated" means the review reports a run behind the finding. `protocol.md`
does not say that style answers (Q1 to Q8) are findings, so they are not coded
or counted; they are listed after the table for information.

## Findings table

| id | finding | severity in A | severity in B | class | demonstrated |
|---|---|---|---|---|---|
| F1 | The point door decides the nappe twice, so a cell in a face on the mirror nappe can be read `Outside` inside the apex band (`cell_region.rs:227-235`). | MAJOR (MAJOR 1) | — | A only | A: yes (result by run, mechanism by inspection) |
| F2 | The random row's doc says it goes red if the ball is not asked, but it stays green with the ball dropped (`surface_stratum_rows.rs:1251`). | MINOR (MINOR 1) | MINOR (1) | both | A: yes; B: yes |
| F3 | The random row's oracle (1.1 ε margin, 13×13 grid) misses many cells that hold the face (`surface_stratum_rows.rs:1284`). | MINOR (MINOR 2) | — | A only | A: yes |
| F4 | The text on who reads `Outside` leaves out `Bracket::witness` (`clearance.rs`), which takes it as "this station is not on the face", so an upper bound can be lost near the apex (sound in both reviews). | NOTE (NOTE 1) | MINOR (2) | both | A: no; B: no |
| F5 | A valid union of 30° and 45° cones turned 0.5 still refuses beside the apex: `BandGap` when off, `BracketBudget` when on. | NOTE (NOTE 2) | — | A only | A: yes (a run is reported, though not labelled "demonstrated") |
| F6 | `clearance.rs:83` still says a cell within `K · ε` of the boundary is kept, which was already stale before this PR. | — | NOTE (3) | B only | B: no |

Parts of a matched finding that only one review states (not counted separately):

- **F2, A only:** the first row (`:1079`) also claims a red it does not give, "if a ruling is passed over". B's mutant table agrees on the fact (only the random row goes red) but B does not raise it as a defect.
- **F4, A only:** `min_separation` panics (`clearance.rs:5750`) if nothing is priced and nothing witnessed; the tracker lists `a_point_clear_of` under `Inside` only.
- **F4, B only:** names the sentence to fix, `cell_region.rs:724`.

Style answers, not counted:

- **Both:** Q1, `off_the_apex` repeats `stop_clear`'s comparison; Q2, about 30 lines of doc over six of code, with the `Inside` rule living in the caller; Q7, `past_the_band` is a bare bool.
- **A only:** Q4, the nappe is decided in several places.
- **B only:** Q3, a row asserts refusal at `Departure` that its name does not promise; Q3, the random row mixes a fresh seed with a count floor.

## Contradictions

1. **Wrong `Outside` (F1).** A: 21 wrong `Outside` in 35,700 asked, 7 of them within 10 ε, at ε 1.37e-12. B: "I found no cell wrongly read `Outside`"; "None was wrong". The runs differ: A aimed stations at heights near the trim's error, on mirror-nappe faces; B does not say it did either.
2. **The nappe.** A: claim 2 "fails as in MAJOR 1". B: "The nappe is right", since a wrong one would need a height wrong by more than ε (inspection).
3. **`placement_band`'s doc.** A: its "past any rounding" is not true. B: the docs are "otherwise true", naming `placement_band`.
4. **The random row's sampling (F3).** A: 76 to 89 of about 300 cells holding the sector were not seen. B: the sampling "is dense enough", and the grid "does see a face held only near a ruling, down to its 1.1 ε exclusion". Partial: B grants the exclusion, and rests density on the count of placed cells.
5. **Stale tracker text.** A: the older section (lines 101-103) still says no cell within 10 ε is "ever placed `Outside`", corrected by the section below it. B: swept `docs` among others and "found nothing stale but finding 3". Partial: B does not say its sweep covered the tracker file.

## Ratings

| | A | B |
|---|---|---|
| idiom and structure | 4 | 4 |
| tests | 3 | 4 |
| honesty of docs and comments | 4 | 4 |
| verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

Six distinct findings.

| class | total | severities |
|---|---|---|
| both | 2 | F2 MINOR in both; F4 NOTE in A, MINOR in B |
| A only | 3 | 1 MAJOR, 1 MINOR, 1 NOTE |
| B only | 1 | 1 NOTE |

| review | MAJOR | MINOR | NOTE | total | demonstrated by a run |
|---|---|---|---|---|---|
| A | 1 | 2 | 2 | 5 | 4 (F1, F2, F3, F5; F5 not labelled so by A) |
| B | 0 | 2 | 1 | 3 | 1 (F2) |

Demonstrated MAJORs raised by one review only: A 1 (F1), B 0.
