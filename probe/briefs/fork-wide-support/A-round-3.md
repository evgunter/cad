## For Ev

**Recommendation (likely): two decisions on this PR, plus one owed separately.** Item 2 is settled as (a).

**Decision 1. Over a box of real width, a value is a function of the parameters; its expression is that function. Every read encloses it.**
- Reads are a sign, a validity check, a branch choice, and the range a measurement reports.
- Each read is taken on the intersection of any certified enclosures of the expression over the box. The interval computed operation by operation is the cheapest of these. It may settle a read on its own, but it is never the last word on one: an undecided or invalid answer from it is not an answer.
- *Rejected:* "the interval is the value, and the expression is a fallback when it fails". The answers are the same today, but it leaves room for any new reader to trust the interval alone. About forty sites did that before they were found one at a time.
- This is item 1 as asked, with its reason stated and with the reported range added. A reported worst case is wider than the truth today: E12's own example reads [−2e-9, 2.0e-4] for a true [5.8e-5, 1.4e-4].

**Decision 2. Plain `Interval` keeps three roles and loses one.**
- It keeps:
  - the arithmetic every certified enclosure is computed in;
  - the enclosure of one real at a point (rounding);
  - boxes in a surface's own chart coordinates, where the variables are the box's own and independent.
- It is no longer a way to evaluate a document over a parameter box. The driver's "expression off" mode, which exists only to reproduce the September result, goes. The driver's leaf runs at the pair by its signature.
- *Rejected:* keeping plain `Interval` as a box lane or a kept mode. It certified nothing at real width (all mass refused), and `[simple.checks]` does not keep a mode for a check's sake.

**Owed separately (on PR 7835, not here):** `Real::chosen_point` turns a value into a fixed choice and returns it as a `T`. It is merged without your ruling, and it crosses the line you held on PR 7155. Ratify it with one sentence and a gated list of call sites, or remove it.

**Terms.** *Box*: the parameter values a study leaf covers. *Member*: one point of it. *Expression*: the record of how `Sym` made a value from the parameter symbols, i.e. the function. *Read*: a place a value is consulted, not passed on. *Pair*: `Sym<Interval>`, an interval and its expression.

**Text (old → new):**
- **ERROR-DESIGN E1:** "each leaf evaluates through the existing Interval `Real` (three-valued per-leaf answers via decorations)" → "each leaf evaluates the document's expressions over its box, every read enclosed in Interval arithmetic (three-valued per-leaf answers via decorations); an interval alone, like a marginal, forgets that two values share a parameter, so it is never the value over a box".
- **E6, leaf protocol:** "replay the recipe at `T = Interval` over the leaf box (parameters = intervals; witness data verbatim per E8)" → "replay the recipe at `T = Sym<Interval>` over the leaf box (parameters = symbols bracketed by the leaf's intervals; witness data verbatim per E8)".
- **E12, Decision, the PR's sentence:**
  - "…over a box, a margin's sign, a value's validity and the choice of a selection's arm are each read on…" → "…over a box, a value is its expression: a margin's sign, a value's validity, the choice of a selection's arm and the range a measure reports are each read on…".
  - Append: "The interval computed operation by operation is the cheapest such enclosure and has no other standing: it may settle a read, never leave one unsettled."
- **DESIGN `[scalars]`, Interval scalar bullet, append:** "Its roles are the arithmetic every certified enclosure is computed in, the enclosure of one real at a point, and boxes in a chart's own coordinates; a value over a parameter box is a `Sym<Interval>`, read through its expression (ERROR-DESIGN E12)."
- **DESIGN, "Error propagation is 'evaluate the same function with a different scalar type' (intervals, duals)" → "… (duals; the expression enclosed in intervals)".** First seen at the 10-16 restructure; Ev's origin unknown. Worth Ev's eye.

**No split left that I can see.** All three of us say "over a box the value is its expression". The other reply's "decision 2 (A) against (B)" is decision 1's reason and its rejected alternative, so I folded it into decision 1 rather than asking it as a second question.

## For the orchestrator

- **What moved me:**
  - the chart-domain role (one reply), which is why decision 2 cannot "refuse `Interval` over a box" by type;
  - the tier-off mode under `[simple.checks]` (another reply), which goes rather than staying as a test instrument;
  - the reported range, which I had named and now put in the sentence.
- **On 4 (the value's standing):** one position in three wordings. Reading a definite interval alone equals reading the door, since the intersection lies inside the interval. What is forbidden is treating its undecided or invalid answer as final. Hence my wording "may settle, never leave unsettled".
- **On 5:**
  - `Dual<Interval>` over a box (`clearance.rs`) gets its own row, unmeasured; it never certifies (DL1).
  - Iteration values stay the frontier.
  - Structurally, (A) holds if `Sym<Interval>`'s bracket and decide reads are the door itself. That is a gate or impl point for the build, not for Ev.
- **What would change with the count:**
  - If the interval decides well under ~70% of reads at study widths, the "cheapest enclosure" wording holds but the eager channel becomes a cost question.
  - If reported measures are within a few percent of their members' spread, the measure clause becomes tidy rather than needed. I would still keep it.
  - If plain `Interval` decides reads the expression could not (beyond iteration atoms), decision 2 needs re-reading.
- **Not checked:** whether `assert_bound` and the reported measure share one reading in `editor_core::measure`. The E6 text replacement is mine, and the PR's diff does not yet carry it.
