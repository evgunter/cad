# Blind coding, PR 10803, reviews A and B

Read: `protocol.md`, `A.md`, `B.md` only. `protocol.md` refers its BILATERAL / UNILATERAL rules to another document, which was not read; the matching rule used is "same defect at the same place". `protocol.md` does not say style answers are findings, so Q1 to Q8 are not coded.

## Findings table

"Run" says whether the review rests the finding on something it ran.

| id | finding | sev. in A | sev. in B | class | run |
|---|---|---|---|---|---|
| F1 | The PR body and the sweep row's doc read as "thin tubes", but only the round tube is reached: lens and crescent tubes still refuse `Budget(Pairs)` at 1e-4, and a similar open tracker row is not linked. | MINOR | — | A only | A: yes |
| F2 | The first sentence of `graphs_of`'s header (`injective.rs:27794`), "one shared edge, or two that are arcs of one circle", is stale or incomplete. | MINOR | MINOR (within MINOR 1) | both | no |
| F3 | The comment at the new arm (`:27963-27964`), "where the two are no one circle", states a condition the code does not test; two arcs of one circle, one listed by each side, also get there. (B adds the same slip in the heading at `:27868`.) | MINOR | MINOR (MINOR 1) | both | no |
| F4 | "So it parts only what stays near the named rim" (`:27868-27880`) is true of the torus, not of the rule in general. | MINOR | — | A only | A: yes |
| F5 | Membership is by key alone: a hand side keyed to the top rim but lying on the bottom one is parted (predates the PR). | NOTE | — | A only | A: yes |
| F6 | The "either" and "first" mutants die only on "graph offered", never on "parted"; the agreement test in `one_side_edge` is a cost and liveness guard, and its doc does not say so. | NOTE | — | A only | A: yes |
| F7 | The "turned" split counts in the PR's table differ by 8 from those the reviewer measured. | NOTE | — | A only | A: yes (measured counts) |
| F8 | The closed row `a-thin-rod-a-hundred-units-out…` rests on a measurement only partly pinned: only the 100° rod at 1e-6 has a row, not the whole or 170° rod at that width. | NOTE | NOTE (NOTE 5) | both | no |
| F9 | `a_thin_tube_turned_off_its_stored_pose_is_embedded` pins a refusal below ε 1e-9, against its name, and spends the whole pair budget (485 s for the two re-pinned rows). | NOTE | — | A only | A: yes (measured time) |
| F10 | The doc of `a_narrow_sector_of_a_thin_rod_…` overstates what goes red without the graph: the turned 20° sector at 1e-4 is `Embedded` in 53,994 splits, and only the mirrored one refuses. | — | MINOR (MINOR 2) | B only | B: no (the PR's own numbers) |
| F11 | The soundness paragraph (`:27872-27878`) is stated as exact and never mentions the ε concession beside the listed edge. | — | NOTE (NOTE 3) | B only | B: no |
| F12 | The re-pinned sector row bounds splits only when `!posed`, so the gain for turned rods could be lost with the row green. | — | NOTE (NOTE 4) | B only | B: no |
| F13 | The class is wider than thin tubes and part of it stays dear: a crescent ring costs 18,067 to 19,969 splits, on and off alike. | — | NOTE (NOTE 6) | B only | B: yes |

Matching notes:
- **F1 / F13 is the one close call.** Both observe that crescent tubes sharing two rims are not helped. A's defect is overclaiming prose at named places; B names no place and alleges no overclaim. Kept apart under the strict rule. If merged, it is one "both" row, MINOR in A and NOTE in B.
- F4 and F11 concern the same paragraph but different defects.
- B's MINOR 1 states two defects that A lists separately, so it fills two rows (F2, F3).
- B also reports turned counts unlike the PR's (F7), but under Claims, explained by a different turn and not raised as a finding. Not coded for B.

## Contradictions

No finding of one review is denied by the other. Two points need care:

1. **Concessions: opposed wording, not clearly opposed substance.**
   - A: "The two faces' concessions add to 2ε, as with one shared edge."
   - B: "Concessions do not add (likely; inspection). Near the other edge both signs are strict."
   - A adds across the two faces, B speaks of the two edges. On the edges they agree; A also says "Nothing is conceded at the other edge unless a whole face lies within ε of the graph."
2. **Whether the re-pinned sector row catches a loss of the change: possible tension.**
   - A: "At the default ε the two re-pinned rows pass on and off, as expected."
   - B (NOTE 4): "The mirrored case would still catch a full loss."
   - B gives no ε there. The two agree if B means the small ε, 1.37e-12, where A also has the row failing with the change off.

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 3 | 4 |
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

Distinct findings, 13 rows:

| severity | both | A only | B only |
|---|---|---|---|
| MAJOR | 0 | 0 | 0 |
| MINOR | 2 (F2, F3) | 2 (F1, F4) | 1 (F10) |
| NOTE | 1 (F8) | 4 (F5, F6, F7, F9) | 3 (F11, F12, F13) |
| total | 3 | 6 | 4 |

No matched finding differs in severity.

As each review numbers them:
- A: 9 findings (0 MAJOR, 4 MINOR, 5 NOTE).
- B: 6 findings (0 MAJOR, 2 MINOR, 4 NOTE), filling 7 rows.

Demonstrated by a run:
- A: 6 of 9. F1, F4, F5 and F6 are labelled "demonstrated" or "run"; F7 and F9 carry no such label but rest on the reviewer's own measured figures. By label alone, 4 of 9.
- B: 1 of 6 (F13).
- None of the three "both" findings is demonstrated by either review.
