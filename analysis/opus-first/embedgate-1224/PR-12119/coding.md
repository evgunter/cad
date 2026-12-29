# Blind coding, PR 12119: A.md and B.md

**Coding basis.** `protocol.md` names BILATERAL / UNILATERAL coding but keeps its detailed rules in another file, which was not read. It does not say that style answers are findings, so Q1 to Q8 are not coded; nor are statements under "The claims". Where such a statement bears on a row, the row says so. The unit is a numbered finding. A numbered finding that names several places has a sub-row for each part, and sub-rows are not in the headline counts.

## Findings table

| id | finding | severity in A | severity in B | class |
|---|---|---|---|---|
| F1 | The widening in `present_chart` also changes `strip`, which already sets `toward`; the PR does not say so, a few strip certificates are lost (recovered by the pair's own cells), and no row covers it. | MINOR (A1), demonstrated | MINOR (B1), demonstrated | both |
| F2 | Docs left false or incomplete by the change. | MINOR (A3), by inspection | MINOR (B2), by inspection | both |
| F2a | part: `departure`'s doc claims to list every reading and omits `parted_past_a_width`. | in A3 | in B2 | both |
| F2b | part: `beside_line`'s doc still says the rectangle widens by no more than the cell's width. | in A3 | in B2 | both |
| F2c | part: `strip`'s doc "a line the cell stops short of clips nothing" (2811-2812) is now false. | in A1 | in B2 | both |
| F2d | part: `crates/topo/README.md:1094-1097` still says "*Not yet*" of growing to a straight edge on a curved face. | in A3 | — | A only |
| F3 | The comment on `crossed` says these sides are kept apart from the clips, but the code pushes them into `clips`, where later readings treat them as clips. | MINOR (A2), by inspection | NOTE (B5), "sure" | both |
| F3a | part: no row pins the joint/corner reason; the `crossed` mutant goes red only through the `way_is_clear` row. | not in a finding; said under claim 9 | in B5, from a mutant run | both (A's outside its findings) |
| F4 | Two mutants survive all five rows: the refusal also taken, and `stands_past_its_width` always true. | NOTE (A4), demonstrated | MINOR (B4), demonstrated | both |
| F5 | The row `a_ball_back_across_the_wall…` stays green with the whole question off, so its headline is not what it tests. | NOTE (A5), demonstrated | — (same observation in style Q3, not coded) | A only |
| F6 | The cure does not reach a sphere read in a pose (`present_posed` sets `toward: None`), and nothing says so though the tracker row is closed. | — | MINOR (B3), "likely", by inspection | B only |
| F7 | When a strip splits, `parted_past_a_width` asks the same question again word for word; a cost only. | — | NOTE (B6), measured in its oracle | B only |
| F8 | `way_is_clear`'s line test (`:10985`) wants the enclosure strictly inside the way though its doc says "meets the way", so a line astride the cell's own side passes. | — | NOTE (part of B7), "likely", by inspection | B only |

**Confirmations, counted apart**

| id | confirmation | in A | in B | class |
|---|---|---|---|---|
| C1 | `way_is_clear` guards no soundness, as its doc says (both also remark on its length). | NOTE (A6), "likely", by inspection | NOTE (B7, first part), by a run: 11,388 pairs, no answer changed | both |

B7 is split: its first part is C1, its line-test part is F8.

## Contradictions

No finding of either review is denied by the other. Two smaller points differ:

1. **What `a_ball_back_across_the_wall…` guards.** A: "Its other halves guard against a wrong or replacing reading." B: "It guards against over-certifying only." Both agree that it is green with the feature off.
2. **Two shared edges, the mechanism; possibly wording only.** A: "the unread one can only withhold a sign." B: "the widened question is asked near both at once and never near one alone. That can only refuse." Both conclude it is safe, and neither tested it.

Not contradictions: the strip losses (A 8, B 6) and the deepest crossings (A 0.06 ε in the cell and 0.23 ε at the edge, B 0.95 ε) come from different oracles. The two give different lengths for `way_is_clear` (A about 55 lines, B 45).

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 3 | 3 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 3 | 3 |
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

Headline rows F1 to F8; sub-rows and C1 excluded.

| class | count | severities |
|---|---|---|
| both | 4 | F1, F2: MINOR in both. F3: MINOR in A, NOTE in B. F4: NOTE in A, MINOR in B. |
| A only | 1 | 1 NOTE (F5) |
| B only | 3 | 1 MINOR (F6), 2 NOTE (F7, F8) |

- **MAJORs:** none in either review.
- **A:** 5 findings (3 MINOR, 2 NOTE) and 1 confirmation.
- **B:** 7 findings (4 MINOR, 3 NOTE) and 1 confirmation.
- **Sub-rows:** 4 both (F2a, F2b, F2c, F3a), 1 A only (F2d, inside a MINOR).
- **Demonstrated by a run, A:** 3 of 5 (F1, F4, F5), all labelled so by A.
- **Demonstrated by a run, B:** 3 of 7 (F1, F4, F7). B labels F1 and F4 so; F7 is counted because B reports measured repeats. F3 is by inspection, with only its part F3a from a run.
- **Unilateral and demonstrated:** A only, 1 NOTE (F5); B only, 1 NOTE (F7).
