# Blind coding of A.md and B.md (PR 12089)

Basis: `protocol.md` names the BILATERAL / UNILATERAL coding but defers its text to a document not supplied. Coded here on the brief's rule: one row per numbered finding, matched only on the same defect at the same place, each review's own severity. `protocol.md` does not make style answers findings, so they are not coded; overlaps with them are noted below the table.

## Findings table

| id | finding | A | B | class | demonstrated by a run |
|---|---|---|---|---|---|
| F1 | No row holds `conic_off_plane` to being a bound: reading the height at the span's midpoint alone leaves the rows green. | MINOR (1) | — | A only | A: yes |
| F2 | `Rests`'s soundness argument does not hold as written for a sphere read in a pose, where the envelope is the stored row's but the side is the pose's line; no row covers it. | MINOR (2) | — | A only | A: yes, in a fixture (its reading only "likely") |
| F3 | The proved-zero step has no row, and its stated reason ("as wide as the box") is wrong on the bodies tried. | MINOR (3) | — | A only | A: yes |
| F4 | `rest_facts.rs`'s module header is stale: the two new facts are missing or misdescribed. | MINOR (4) | — | A only | A: no, inspection |
| F5 | The topo README's embedding text ("held within ε separately") is not updated for the summed reading or for a family, and `sign_on`'s doc omits the held reading. | NOTE (5) | MINOR (3) | both | A: no; B: no, inspection |
| F6 | "What it does not reach" is short: it omits non-coordinate rims and a full-round rim tangent to its caps. | NOTE (6) | — | A only | A: in part (full-round rim run; non-coordinate rims by inspection) |
| F7 | The sum is conservative: a wall slid along the cap's plane counts in full though it does not move `ψ`. | NOTE (7) | — | A only | A: yes |
| F8 | Nothing goes red if the production image number (`Facts::of`, `images`) is wrong: envelope forced to 0, or a slit's lesser row, stays green. | — | MINOR (1) | B only | B: yes |
| F9 | Two comments in `tier3.rs` ("builds nothing on it", "A report, and nothing more") are stale now that the certificate is kept. | — | MINOR (2) | B only | B: no, inspection |
| F10 | "Decided off the plane" means past K·ε, not past ε; the row tries only 100 ε and the PR body reads stronger. | — | NOTE (4) | B only | B: yes, in a fixture |
| F11 | The conic bound drops the jets' `error`, which `focal_section_envelope` charges. | — | NOTE (5) | B only | B: no, inspection (its 400-circle run found no violation) |
| F12 | `RowCertificate::envelope()` reads the number without its statement. | — | NOTE (6) | B only | B: no, inspection |
| F13 | The timing disagrees: 15.8 s in `nextest.toml`, 10 s in the PR body. | — | NOTE (7) | B only | B: no (two texts compared) |

Not matched, though near:
- F1 and F8 are both green-mutant test gaps, but on different numbers in different functions.
- F4 and F9 are both stale comments, in different files.

Overlaps with uncoded style answers:
- F13 is also in A, as a style remark ("Small mismatches"). Were style coded, F13 would be both.
- Style remarks in both: a whole `RowCertificate` kept to read one `f64`; `Rests`'s argument longer than its code. B also gives `conic_off_plane`'s `Result<_, Infallible>` under Ratings, A under Style.

## Contradictions

1. **Stepped shaft over radius, before the PR, ε 1e-9, half width 1e-6.** Direct, if the two shafts are alike; neither review gives dimensions.
   - A: base "refuses radius, height and placement at 1e-6, and height at 1e-9".
   - B: stepped shaft over radius, half widths 0, 1e-6 and 1e-4: before, "embedded".
2. **Whether `Rests`'s argument is right as written.**
   - A: it "does not hold as written for a sphere read in a pose"; "the doc should argue the pose, or `off` should refuse one".
   - B: "`Rests`'s argument matches the code and the filed rows". B lists a sphere wall as not checked.
3. **Whether the rectangle's side is always past the image's line.** Partial: B marks its remark "Unsure".
   - A (claim 1, stored chart): "`move_side` puts the rectangle's side at the line's outward bound, even outside the cell, so every member's rim is inside".
   - B (style): that is `move_side`'s bound "for a clipped rectangle; nothing in `Rests::off` checks it, and a whole patch keeps its cell".

Apparent only: B says "the off-plane number is covered: the fourth row goes through `edge_on_plane` and `Facts::of`"; A says no row holds `conic_off_plane` to being a bound. B speaks of the wiring and A of the value being a bound, so both can be true.

## Ratings

| | A | B |
|---|---|---|
| Idiom / structure | 4 | 4 |
| Test quality | 3 | 3 |
| Honesty of docs and comments | 4 | 4 |
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

Distinct findings: 13.

| severity | both | A only | B only |
|---|---|---|---|
| MAJOR | 0 | 0 | 0 |
| MINOR | 0 | 4 | 2 |
| NOTE | 0 | 2 | 4 |
| split (A NOTE, B MINOR) | 1 | — | — |
| total | 1 | 6 | 6 |

Per review: A has 7 (4 MINOR, 3 NOTE); B has 7 (3 MINOR, 4 NOTE).

Demonstrated by a run:
- A: 4 of 7 in full (F1, F2, F3 MINOR; F7 NOTE), and F6 (NOTE) in part.
- B: 2 of 7 (F8 MINOR; F10 NOTE).
- Demonstrated MAJORs: none in either.
