# Blind coding, PR 12081: A against B

Severities are each review's own. Coding conventions used:

- protocol.md does not say that style answers are findings, so they are not coded; overlaps are listed under the table.
- protocol.md points to another file for the full BILATERAL / UNILATERAL rules. That file was outside the permitted reading, so matching follows the brief: same defect, same place.
- Six of B's numbered NOTEs state no defect; they report that a claim held. They are coded, because B numbers and grades them, but marked "confirmation" and counted apart. A covers much of the same ground in its ungraded "claims" section, so A's column is "—".
- "Run" = the review says the finding itself was shown by a run.

## Findings table

| Id | Finding | A | B | Class | Run in A | Run in B |
|---|---|---|---|---|---|---|
| F1 | At a reflex corner, a second arc none of whose pieces meets the rectangle is walked as `Holds` / `Leaves::Face` with no side asked, so `tied_rim` returns a region that leaves out face. | MAJOR (1) | MAJOR (1) | both | yes | yes |
| F2 | The same empty walk gives the same wrong region in the shared-curve reading already on main. | MAJOR (2, off-target) | MAJOR (inside 1, "Already on main"; not a separate finding) | both | yes | yes |
| F3 | The searches for a wrong certificate cannot see a fault in the region, because the own-presentation gate hides it. | MINOR (3) | — | A only | yes | |
| F4 | No row covers F1: `with_arc` puts the second arc on the rim's other side and `cells` centres the cell on the vertex. | MINOR (4) | — (only a phrase in its test rating: "no slipped or one-sided cell") | A only | no | |
| F5 | The new `return None` under `strict` (:24326) is redundant and pinned by no row: with it removed all 11 rows pass. | NOTE (5) | NOTE (4) | both | yes | yes |
| F6 | "Each body is valid" is shown for walls only, not for caps against walls. | NOTE (6) | — | A only | no | |
| F7 | A closed tracker row still lists "A corner of two curves" as not reached. | NOTE (7) | — | A only | no | |
| F8 | No row pins a refusal at `certify_pair` for a corner whose second arc leaves off the wall's side. | — | MINOR (2) | B only | | yes |
| F9 | The rows cover one turn and one chart; no plane-face conic and no spline-section second arc. | — | MINOR (3) | B only | | no |
| F10 | The vertex concession (up to ε) stands beside the arm's own, and `tied_rim`'s "a pair is granted one distance" does not mention it. | — | NOTE (6) | B only | | yes |
| F11 | The body check's `FUZZ = 1e-9` is absolute, so at ε = 1.37e-12 it would pass walls overlapping by about 700 ε. (The same NOTE reports slipped-rod runs.) | — | NOTE (9) | B only | | no (the slipped rods were run) |
| F12 | Confirmation: order two is barred on every return followed. | — (claim 2, ungraded) | NOTE (5) | B only | | yes (with inspection) |
| F13 | Confirmation: no other caller reaches `strict`. | — (claim 3, ungraded) | NOTE (7) | B only | | no (graded "inspection"; a supporting run is quoted) |
| F14 | Confirmation: no crossing pair certified in the search. | — (claim 4, ungraded) | NOTE (8) | B only | | yes |
| F15 | Confirmation: which carriers the tied arc and second arc may have. | — (claim 6, ungraded) | NOTE (10) | B only | | no |
| F16 | Confirmation: the PR's three mutants go red as stated. | — (claim 7, ungraded) | NOTE (11) | B only | | yes |
| F17 | Confirmation: lint clean, comments match the code, tracker consistent. | — (claim 8 differs; see Contradictions) | NOTE (12) | B only | | no (only the lint was run) |

Uncoded style points that both raise: the name `alone` reads as the opposite of its first term (:24323); the walk's doc does not say what happens when no piece meets `R`; the overlong or unwrapped line near :5092.

## Contradictions

1. **Is `tied_rim`'s comment accurate?**
   - A, claim 8: "`Through::strict` is accurate. `tied_rim`'s 'holds the face's part of the cell' is not."
   - B, NOTE 12: "The `tied_rim`, `Through::strict` and `graph_read` comments match the code."
   - B's own honesty rating partly sides with A: "the central region claim is stated without the vacuous case."
2. **Does a union with a rod slipped 1.5 ε build?** Apparent only: B does not give its slip directions, or name the four tilts.
   - A, claim 5: "(0.5, 0.2) slipped 1.5 ε along y builds and is `Embedded`."
   - B, NOTE 9: "Inner rod moved by ±1.5 ε and ±5 ε at the four freed tilts: the union does not build."

Not contradictions: the rates at which F1 appears (A 1,605 of 1,605 read; B 4 of 3,383 read) come from different samples, A's aimed at the shape and B's random.

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 3 | 4 |
| Test quality | 3 | 3 |
| Honesty of docs and comments | 3 | 3 |
| Verdict | NOT-MERGEABLE-AS-IS | NOT-MERGEABLE-AS-IS |

## Counts

| Severity | both | A only | B only |
|---|---|---|---|
| MAJOR | 2 | 0 | 0 |
| MINOR | 0 | 2 | 2 |
| NOTE | 1 | 2 | 8 (2 defects, 6 confirmations) |
| Total | 3 | 4 | 10 (4 defects, 6 confirmations) |

- 17 rows: 11 defects and 6 confirmations.
- As numbered by the reviews: A has 7 findings (2 MAJOR, 2 MINOR, 3 NOTE); B has 12 (1 MAJOR, 2 MINOR, 9 NOTE). B's one MAJOR covers F1 and F2. If F2 is read as A's alone, because B does not raise it separately, MAJOR is 1 both / 1 A only.
- Demonstrated by a run: A 4 of 7 (F1, F2, F3, F5). B 7 of 12 (its 1, 2, 4, 5, 6, 8, 11); leaving out confirmations, 4 of 6 (its 1, 2, 4, 6).
