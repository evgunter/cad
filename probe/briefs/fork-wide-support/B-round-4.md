## For Ev

**No real split remains. I sign A's two decisions as written, and take one text per passage from A or C. I write nothing new.**

**The three points.**
1. **The interval's standing.** The other two replies are right, and my "never read alone" was stronger than the rule needs. The meet of all the enclosures lies inside the interval, so a definite answer from the interval alone is the answer the full read would give. What must hold is only that no read stops at the interval's non-answer (undecided, or "may be invalid"). I sign A's words: "it may settle a read, never leave one unsettled".
2. **Plain `Interval` over a box.**
   - No shipped code evaluates a document over a parameter box of real width at plain `Interval`. The driver's expression-off mode is removed, and the driver's leaf runs at `Sym<Interval>` by its signature.
   - Tests may still call the generic evaluator there as a comparison. That is sound, only nearly empty, and keeps no mode in shipped code for a check's sake.
   - I withdraw "only the symbolic scalar can widen a parameter" as a rule. It stays an implementation detail.
   - I sign C's statement of this.
3. **Which sentence is the decision.** One sentence carries it: "over a box a value is its expression". That every read encloses the expression follows from it, and the two belong together, as A's decision 1 has them.

**Decision list I sign: A's, as written.**
- **1.** Over a box a value is its expression. Every read (a sign, a validity check, a branch choice, a measurement's reported range) encloses it, and the interval may settle a read but never leave one unsettled. Rejected: the interval as the value, with the expression as a fallback.
- **2.** `Interval` keeps three roles: the arithmetic every enclosure is computed in, the enclosure of one real at a point, and boxes in a chart's own coordinates. It loses one: evaluating a document over a parameter box. The expression-off mode goes. Rejected: keeping it as a box lane.

**Texts I sign, one per passage.**
- **E1: C's**, as written. Its last sentence states why an interval alone is not the value over a box, and that reason is what you asked. A's is thinner on that point.
- **E6: C's**, with its clause "no leaf is certified at `Interval` alone". The other two E6 texts agree except for that clause. E6's sentence "Measure enclosures are containment-true over the whole leaf" stays as it is.
- **E12's Decision sentence: A's** (both edits to the PR's sentence). It adds "a value is its expression", the reported range, and the sentence on the interval's standing, so the decision text itself carries point 1.
- **DESIGN `[scalars]`: A's.** It names the three roles in the same words as decision 2.
- **DESIGN's "evaluate the same function with a different scalar type (intervals, duals)": A's change.** That sentence is now inaccurate for intervals over a box. Its origin is unknown before the 10-16 restructure, so it should be shown to you as a change rather than made silently.

Confidence: the list, likely; the texts saying no more than the list, likely.

## For the orchestrator

- **Corrections to my round 3.**
  - "Never read alone": withdrawn, for A's wording.
  - "Site re-spellings made for the box's sake go with it": I keep C's condition. Each one is removed only where a measurement shows nothing is lost, and PR 7724's bounded roots stay. That is a unit's acceptance condition, not text for Ev.
- **Before the diff is final.** Check that DESIGN's error-propagation sentence exists as A quotes it on main (I did not check), and check C's note on whether `LeafPrior::Numeric` has a zero-width consumer before the mode is removed.
- **Still owed, unchanged.** `chosen_point` on PR 7835 (A's "owed separately" wording is fine). Rows for `Dual<Interval>` over a box (`editor-core/src/clearance.rs`) and for the `gather-carries` census at plain `Interval`.
