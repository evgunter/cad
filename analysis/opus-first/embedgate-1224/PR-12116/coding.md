# Blind coding: PR 12116, reviews A and B

Coding notes. Severities are each review's own. `protocol.md` does not say style answers are findings, so none is coded; overlaps between a style answer and a finding are noted below the table. `protocol.md` refers to a separate document for detailed BILATERAL / UNILATERAL criteria, which was not read; the matching rule used is "same defect at the same place".

## Findings table

| id | finding | A | B | class | demonstrated by a run |
|---|---|---|---|---|---|
| F1 | No row pins the check that the piece holds the corner's parameter range (`under_graph(piece)`, `injective.rs:28019`): all six rows pass with it dropped. | MINOR (MINOR 1) | MINOR (MINOR 1, second guard) | both | A yes, B yes |
| F2 | No row pins `on.holds(regular, false)` (`injective.rs:28017`): all six rows pass with it dropped. | MINOR (MINOR 2) | MINOR (MINOR 1, first guard) | both | A yes, B yes |
| F3 | The bowed half of the liveness row cannot go red for "read under a plane alone", because the bowed strut is planar; no row shows the corner parting anything on a curved strut (`pointed_wall_rows.rs:160-181`). | MINOR (MINOR 3) | — | A only | A yes |
| F4 | The row `a_corner_at_a_point_is_read_only_where_its_side_is_the_struts_own` holds at bow 0 only; at bow 0.3 the same walls are parted (`pointed_wall_rows.rs:286-317`). | NOTE (NOTE 4) | — | A only | A yes |
| F5 | The PR body contradicts itself: it says each "red when" was run, and marks the axis and end swaps "(not run)". | NOTE (NOTE 5) | — | A only | A yes (the swaps were run and go red; the contradiction itself is read from the text) |
| F6 | Where the graph runs on along the other face's next edge, `γ` steps at the junction, so "concedes nothing" may leave that gap out (A cites `:28019`, B `:27874`). | NOTE (NOTE 7) | NOTE (NOTE 4) | both | neither (inspection, both unsure) |
| F7 | The exactness argument cites the wrong function: `collapsed_sides` alone does not make `Φ_x` exactly zero; `spline_ends`' `one_real` and `own_boundary`'s `one_value` do (`injective.rs:27866`, PR body). | — | MINOR (MINOR 2) | B only | no (inspection) |
| F8 | Two doc sentences are stale: `sign_on`'s "one rule" (`:27916`) and `Along::under_graph`'s "has none read" (`:6892`) do not know the corner. | — | MINOR (MINOR 3) | B only | no (inspection) |
| F9 | A graph over a spline strut never reads the other face's distance by value, even on a straight strut, which a tracker row's "always has a value" seems to contradict (`:27875`). | — | NOTE (NOTE 5) | B only | partly (the certified neighbour was run; the cause is "likely") |
| F10 | The PR's rows are all unweighted, so nothing in the tree covers a rational wall (`pointed_wall_rows.rs:49`). | — | NOTE (NOTE 6) | B only | no (read from the rows) |

B's MINOR 1 is one numbered finding covering two guards; it matches A's MINOR 1 and MINOR 2 and is split into F1 and F2.

**Confirmations, counted apart (all A):**
- NOTE 6: rational walls give no false certificate (run). It also reports that coarse cells are cut.
- NOTE 8: the pair concedes the other face's one ε, as claimed (inspection).
- NOTE 9: corrections to the dispatch and confirmations of comments; it names no defect in the PR. Coder's judgement: it is not purely a confirmation, since two bullets correct the brief.

B's confirmations are in its unnumbered-severity "Claims" section, not in NOTEs.

**Overlaps with uncoded style answers:**
- F8 is stated in substance by A's style item S1 (same two doc comments). If style items were coded, F8 would be "both", with no severity in A.
- A's S2 and B's Q7 make the same point (`params` used as a proof of exactness).
- A's S7 and B's Q2 both remark on the length of the new `sign_on` doc.

## Contradictions

1. **Whether the range check (F1) can be reached.**
   - A: on fixtures whose strut span ends short, "the head refuses all twelve; the mutant parts ten."
   - B: with the check dropped, "so did my oracle [pass]. I found no pair that reaches either one, so this is a test gap and not a hole", offering "say at the code that they are defensive".
   - B reports a failed search rather than impossibility, but A's fixtures reach the check. The two agree that `on.holds` was not reached.
2. **Whether every "red when" is true (F3).**
   - A: the bowed half of the liveness row "cannot go red for 'read under a plane alone'".
   - B: "Every 'red when' in the unit table is true."
   - Partial: both count 4 rows red with the reading off; A's objection is to one half of one row.
3. **What the PR body says was run (F5).**
   - A: "the body overstates 'each was run'".
   - B: "The body discloses what it doesn't reach and what it didn't run."

Possible, not established from the reports alone:
- Distance by value: A NOTE 8 says `one_spread` reads the side "by value on a straight graph and concedes it on a curved one"; B NOTE 5 says a graph over a spline strut never reads it by value, a straight one included. They conflict only if A's "straight graph" includes a straight spline strut.
- Tracker rows (style): A S8 says two disclosed gaps cite none (the leaning loft at `Interval`; no body reaching a curved strut to a point); B Q6 says the 4 mm loft and the turning middle section both have them. These may be different gaps.

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| Idiom and structure | 4 | 4 |
| Test quality | 3 | 4 |
| Honesty of docs and comments | 4 | 4 |

## Counts

| severity | both | A only | B only | total |
|---|---|---|---|---|
| MAJOR | 0 | 0 | 0 | 0 |
| MINOR | 2 | 1 | 2 | 5 |
| NOTE | 1 | 2 | 2 | 5 |
| total | 3 | 3 | 4 | 10 |

No matched finding differs in severity between the reviews.

Demonstrated by a run, over the distinct findings each review raised:
- **A: 5 of 6** (F1 to F5; not F6).
- **B: 2 of 7** (F1, F2), and F9 in part. By B's own numbering, 1 of 6 (MINOR 1), and NOTE 5 in part.
- Unilateral and demonstrated: A 3 (1 MINOR, 2 NOTE); B 0, and F9 in part.

Confirmations counted apart: A 3 (NOTES 6, 8, 9), B 0.
