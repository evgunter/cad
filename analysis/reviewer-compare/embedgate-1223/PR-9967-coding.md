**1. Correspondence** (D = DEMONSTRATED, I = BY-INSPECTION; "style" = raised in a style section with no severity)

| # | Finding | A | B | Coding | Class | Evidence |
|---|---|---|---|---|---|---|
| 1 | `TTT s` placeholder, nextest.toml:1766 | MINOR | MINOR | BILATERAL | doc | A I, B I |
| 2 | Conic read-alone arm has no cone row | NOTE | NOTE | BILATERAL* | test-gap | A I, B I |
| 3 | `chart_regular` doc stale ("two shared edges") | NOTE | style | BILATERAL | doc | A I, B I |
| 4 | Run conditions spelled twice in `reading_in` | style | style | BILATERAL | style | A I, B I |
| 5 | `SharedRun` names no longer accurate | style | style | BILATERAL | style | A I, B I |
| 6 | `on_vertex` in `leaves_curve` unpinned | MINOR | - | UNILATERAL A | test-gap | D (surviving mutant) |
| 7 | Torus wall branch returns `None` before the new arm; docs claim every periodic chart | MINOR | - | UNILATERAL A | claim/doc | I |
| 8 | Body understates change 3's scope | MINOR | - | UNILATERAL A* | claim | I |
| 9 | Conic row's doc buries the widening | NOTE | - | UNILATERAL A | doc | I |
| 10 | Same argument retold at about six sites | style | - | UNILATERAL A | style | I |
| 11 | `near` tests `one_run` twice | style | - | UNILATERAL A | style | D (A's own mutant half-changed it) |
| 12 | Doc comments not re-wrapped | style | - | UNILATERAL A | style | I |
| 13 | `held` wiring unpinned end to end; body's mutant row overstated | - | MINOR | UNILATERAL B | test-gap | D (two surviving mutants) |
| 14 | Change 3 drops an accidental guard on a carrier that misses | - | NOTE | UNILATERAL B | code | I |
| 15 | Body's "ten others" red; B got 12 | - | NOTE | UNILATERAL B | claim | D |
| 16 | `far_read`/`far_through` drift | - | style | UNILATERAL B | code | I |
| 17 | Third spelling of the vertex lift | - | style | UNILATERAL B | style | I |
| 18 | `past_read` argument held by convention | - | style | UNILATERAL B | style | I |
| 19 | `held` carried through three types | - | style | UNILATERAL B | style | I |
| 20 | `is_unread` passes on any refusal | - | style | UNILATERAL B | test-gap | I |

*Judgement calls:
- **Row 2:** A frames it as the order-two depth row drawing only a cylinder, B as no row exercising the read-alone arm on a cone. Read as two gaps, it becomes one unilateral each.
- **Row 8:** B's NOTE 7 says widening could in principle lose a main certificate, but never says the body misstates the scope.

Confirmations of claims and "not checked" items are not coded.

**2. Counts**
- Bilateral 5, unilateral to A 7, unilateral to B 8 (20 rows).
- Severity divergences: none between rated severities. Row 3 is a NOTE in A and an unrated style item in B.

**3. Tally candidates: none.** Neither report raises a MAJOR, so every unilateral finding fails (a). Rows 6 and 13 would meet (b) and (d) but are MINOR. On (e), neither report mentions an interruption or a glimpse; the texts alone cannot establish fairness.

**4. Contradictions**
- **Is `held` pinned?**
  - A: "Both halves are pinned: dropping `held` reds its new row, and dropping the image's half reds 9 existing rows."
  - B: "Dropping `held` at `graph_pieces` leaves all 813 `injective::` rows green."
  - Possibly a difference of mutation site. B says the pin "holds only for a mutation inside `graph_run`"; A does not say where it mutated.
- **Does every one-shared straight angle now get a run?** This is a tension, not a direct denial.
  - A: on a torus, a shared wall image with a curved non-wall next edge "returns `None` before the new arm. So that straight angle is still unread at every depth".
  - B: "One-shared corners at an undecided lean go from no reading to a run", with no exception.
- **`on_vertex`:** not a contradiction. B calls it "demonstrated", but its listed mutant is only the one in `curve_onward`; A's survivor is in `leaves_curve`.
