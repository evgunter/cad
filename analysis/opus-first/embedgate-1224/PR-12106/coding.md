# Blind coding, PR 12106, reviews A and B

Unit of coding: a review's own numbered finding. Severities are each review's own.
protocol.md does not say that style answers are findings, so Q1 to Q8 are not coded; where one bears on a row it is noted.
protocol.md names the BILATERAL / UNILATERAL criteria but does not contain them (they are in a file outside this read set), so matching uses the brief's rule: same defect, same place.

## Findings table

| id | finding | A | B | class | demonstrated by a run |
|---|---|---|---|---|---|
| F1 | `a_curve_read_over_its_other_axis_hides_no_crossing` (`second_axis_rows.rs:225`) is red at ε = 1e-6: its cell is fixed at 1e-4 while the inner circle moves as √ε, and it postdates the body's three-ε run. | MAJOR (1) | MINOR (1) | both | A yes, B yes |
| F2 | The straight-spline "one sum within ε" holds for the `straight_net` plane but not for the pair: `departure` still certifies pairs up to 1.9 ε, so the row and body overstate. Both call the underlying gap a known one. | MINOR (4) | MINOR (3) | both | A yes, B yes |
| F3 | `settles_the_piece_it_met_on` (`ops.rs:1314-1344`) can return the operand's census finding in place of the finish's meeting; its row tests only `pieces_meet`. | MINOR (3) | NOTE (6) | both | A no, B no |
| F4 | In `shell_cavity_embedded.rs:527-539` the reworked half of a cavity row can no longer fail, since the operand's finish alone satisfies it, and the body's claimed gain (same record at both scalars) is pinned by no row. | MINOR (2) | — | A only | partly (code read, premise run) |
| F5 | Text is stale or incomplete: `injective.rs:413-425` still says `2·zero`, and the separator lists omit `across_the_columns` and `straight_net`. | MINOR (5) | — | A only | no |
| F6 | The gate's embedding-question harness in `revalue_corpus.rs`, with four planted rows, was dropped without a word in the body, and two open tracker rows still cite the deleted `ASKED` table. | NOTE (6) | — | A only | no |
| F7 | "Straight" turns on the last bits: a control point 4e-16 m off gets a plane chosen from rounding that parts nothing. | NOTE (7) | — (style Q5 only) | A only | yes |
| F8 | On a spline wall the two seam reds give a definite wrong name: `BoundaryMeetsItself` at one point of the seam, "0 m apart". | NOTE (8) | — | A only | yes |
| F9 | F1's row cannot go red for the reason it gives: none of 112 swept cells of its fixture certifies at any depth, 0.5 ε included, and it has no certifying control. | — | MINOR (2) | B only | yes |
| F10 | `test_support::answered_unasked` is a third way to a finished-typed body with the question unasked, in test builds only; the body's "every door asks" should name it. | — | NOTE (4) | B only | no |

Coding judgements:
- **F3**: B's NOTE 6 is headed as a confirmation ("never returns a body") and reports the replaced finding neutrally ("Both refuse"). It is matched because it states the same behaviour and the same row gap at the same place. If read as a confirmation only, F3 becomes A only.
- **F7**: B's style Q5 states the same defect (a net 1e-300 off is "not straight" and loses the certificate; run). If style answers counted, F7 would be both.
- **F9**: same row as F1, different defect, so not merged.

Confirmations, counted apart:
- **B, numbered NOTEs**: 5 (doors hold by type), 7 (lifted refusal held on the family run; run), 8 (dips), 9 (hand resolutions), 10 (body's sample reproduces; run). Five in all, two by a run. NOTE 7 adds a coverage remark: the PR's rows jump from half a band to 0.3 rad.
- **A**: no numbered confirmations; its confirmations are in "The claims, in order".

Not counted:
- A's own "Not counted" item: `a_pinch_on_one_point_key_is_told_by_its_tie` is red at 1.37e-12 on the head and on `cba753801f6`, and the known reds omit it.
- A's sub-point in finding 4 that "had no separator" is untrue of the row's own straight fixture. Not raised by B.

## Contradictions

No direct contradiction of fact. Four points of tension:

1. **The body's gain on the shell's refused cavity.** A: it "is asserted by no row: the two refused records are never compared". B: "The gain, `a_cavity_that_passes_leaves_nothing_and_a_refused_one_its_battery`: green", taking that row as reproducing the gain. B does not say the records are compared, so the denial is implied. A did not run `sweep`; B ran the row.
2. **What the rows pin.** A (ratings): "The rows name what turns them red". B (MINOR 2): "That row cannot go red for the reason it gives". A's is general, B's is about one row. Relatedly, A supports `across_the_columns` with "A torus back through the disc, 1.1 to 3 ε deep, was never certified"; B found its sweep of the row's fixture certified at no depth, so there non-certification shows nothing. Whether A's fixture was the same is not stated.
3. **Dropped rows.** A (6): the gate's harness "with four planted rows, went at stage 5". B (NOTE 9): "By test name, no gate-only or main-only row is missing without a successor". Compatible if main's comparison is the successor, which A calls "a fair replacement".
4. **Doors.** A: "Doors: hold", with `moved_by` as "a third mint". B: "A third way to a finished body, in test builds only". B agrees that production doors hold; A does not mention the test door.

Severity differs on F1 (A MAJOR, B MINOR) and F3 (A MINOR, B NOTE).

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| Idiom and structure | 4 | 4 |
| Test quality | 3 | 3 |
| Honesty of docs and comments | 3 | 4 |

## Counts

Ten distinct findings: 3 both, 5 A only, 2 B only.

| class | MAJOR | MINOR | NOTE | total |
|---|---|---|---|---|
| both, by A's severity | 1 | 2 | 0 | 3 |
| both, by B's severity | 0 | 2 | 1 | 3 |
| A only | 0 | 2 | 3 | 5 |
| B only | 0 | 1 | 1 | 2 |

| review | MAJOR | MINOR | NOTE | findings | demonstrated by a run |
|---|---|---|---|---|---|
| A | 1 | 4 | 3 | 8 | 4 (F1, F2, F7, F8), plus F4 in part |
| B | 0 | 3 | 2 | 5 | 3 (F1, F2, F9) |

B has five further confirmation NOTEs, two of them by a run.
Demonstrated MAJORs raised by one review only: none as a defect. F1 is in both, but only A calls it MAJOR.
