## For Ev

**I sign C's decision list as written** (two decisions). Item 2 is settled as (a).
1. Over a parameter box, every read uses a certified enclosure of the value's expression as well as its computed interval. A read is a sign, a validity check, a branch choice, or the range a measurement reports. No method is named.
2. An interval is the enclosure of one real at a point, the enclosure of a function over a box of its own coordinates, and the arithmetic every enclosure is computed in. It is not the value of a quantity over a parameter box: there the value is its expression, and no leaf is certified at an interval alone.

**Texts I sign:**
- **E1:** C's.
- **E6:** C's, including "no leaf is certified at `Interval` alone".
- **E12's Decision sentence:** C's (the PR's sentence plus "and a measurement's reported range").
- **`[scalars]`:** C's.
- **DESIGN's "Error propagation is 'evaluate the same function with a different scalar type' (intervals, duals)":** leave it as main has it. `Sym<Interval>` is a different scalar type, so the sentence stays true. I withdraw my change to it.

**No real split remains, with one small point Ev may want to rule on:** whether a test may still widen a parameter into a box at plain `Interval`.
- (a) Yes, through a test-only door, to show what the expression buys (the M10 rows).
- (b) No: those tests are re-cut at the pair or at zero width.

I lean to (a). `[simple.checks]` forbids a shipped mode kept for a check's sake, not a test calling the generic evaluator at a type it admits. In shipped code neither option allows it.

## For the orchestrator

- **On 1 (the interval half's standing):** one rule. A definite answer from the interval is sound, because the intersection lies inside it. What must hold is that no read stops at its non-answer.
  - The words for that are C's "the first enclosure tried; right when it answers; never the last word when it does not", or mine, "may settle a read, never leave one unsettled".
  - B's "never read alone" would forbid a correct answer for no gain. I cannot sign it as a rule. As a description of the door it is harmless.
- **On 2 (plain `Interval` over a box), the final state:**
  - **Non-test code cannot do it.** The driver's leaf runs at `Sym<Interval>` by signature, and in non-test builds the parameter door widens a parameter into a box only at the symbolic scalar (B's checkable rule, at `authored::<Interval>`). `SymbolicDials::off()`, `LeafLane::Numeric` and `LeafPrior::Numeric` go once a check finds no zero-width consumer; C did not check that.
  - **A test may do it through a test door** (option a above).
- **On 3 (how many decisions):** C's two. "A value is its expression" is decision 2's content and decision 1's reason, so one statement is not split into two questions.
- **I sign C's condition on removing site re-spellings:** each is removed only where a measurement shows nothing lost, and PR 7724's bounded roots stay.
- **Still owed as rows, not decisions:**
  - `chosen_point` (DL5.2 sentence and call-site gate);
  - `Dual<Interval>` over a box (`clearance.rs`);
  - the gather-carries census at plain `Interval` over a joint box.
