## For Ev

**No split is left; what remains is wording, and I sign the others' texts with one phrase changed.** (Labels A, B, C are the three replies; mine is C. A *box* is the parameter values a study leaf covers; an *expression* is a value as a function of the parameters; a *read* is a place a value is consulted; the *pair* is an interval with its expression, `Sym<Interval>`.)

**1. The interval half's standing: one rule, and "never read alone" are the wrong words for it.** The rule: the interval computed operation by operation may settle a read; it may never leave one unsettled. A definite answer from it is correct (it is a sound enclosure, and the intersection behind the door lies inside it), so there is nothing to forbid. B's own sentence shows the literal reading cannot hold: it says the interval "is never read alone" and, in the next clause, that a value with no expression is read "on its interval". I sign A's words: "it may settle a read, never leave one unsettled".

**2. A document over a box of real width at plain `Interval`: nobody can build one, test or not. I move to B's state.** I said last round that tests might keep it as a comparison. B's rule is better and already has its mechanism: the one place a parameter is widened into a box is a per-scalar door that answers "this scalar cannot represent it" (it does so today for the plain floating-point scalar). Plain `Interval` gives that answer for any span of real width; only the pair widens. The comparison the old mode existed for ("what does the expression buy") is still available at the pair with its symbolic rules switched off, which computes the same intervals. Boxes in a chart's own coordinates and intervals at a point never pass through that door and are untouched.

**3. How many decisions: two, A's list.** "Over a box a value is its expression" and "every read encloses it" are one decision: the first is the reason, the second is what the code does, and neither is checkable without the other. The second decision is what `Interval` is for. B's four are the same content cut finer; B's third (no plain-interval box) belongs inside A's second.

**The decision list I sign: A's, as written, with one sentence added to its Decision 2** after "The driver's leaf runs at the pair by its signature": "Only the pair can widen a parameter into a box; a test that did so at plain `Interval` is re-cut at the pair or at zero width."

**The texts I sign.**
- **E1: B's**, as written.
- **E6, leaf protocol: A's**, as written. I drop my appended clause ("no leaf is certified at `Interval` alone"): the signature already says it.
- **E12, Decision: B's whole sentence, with four words changed.** "of which the value's own interval is the cheapest and is never read alone" → "of which the value's own interval is the cheapest: it may settle a read and never leaves one unsettled". The rest as B wrote it, including "where the value has no expression (found by iteration), on its interval".
- **DESIGN `[scalars]`: A's** appended sentence, as written. It is the only one of the three that names the chart-coordinate role, which is what keeps "not over a box" from being read too widely.
- **DESIGN's error-propagation sentence: A's** change ("(duals; the expression enclosed in intervals)"). It is accurate and small. Its original wording has no traceable origin in your own words, so it is worth your eye but not a decision.

**Confidence.** That 1 is wording and not a different rule: sure. Moving to B's state on 2: likely. Two decisions, not four: likely.

## For the orchestrator

- **Your reading of the one position is right.**
- **Checked on main for point 2:** `editor-core/src/analysis.rs` has `trait AxisScalar { fn axis(lo, hi) -> Option<Self> }`, documented "or `None` when this scalar cannot represent it", with impls for `f64`, `Probe`, `Interval`, `Sym<T>`, `Dual<T>`; `Sym<T>` overrides the named door (`axis_of`). So B's rule is a change to `Interval`'s impl (answer `None` for `lo < hi`) plus `Sym<T>` building its interval half directly, not a new mechanism. Not checked: whether `Sym<T>`'s impl delegates to `T::axis` for the value (it would then need its own construction), `Dual<Interval>`'s path through the same door (the `clearance.rs` row), and how many tests widen at plain `Interval` (I listed three files in round 2; there are more `*_interval.rs` suites).
- **"At the pair with rules off computes the same intervals"** rests on `Sym`'s doc ("computes the value at `T` VERBATIM") and `SymRules`; I did not run a differential. If one is wanted before the off mode is deleted, it is the existing `SymbolicDials::off()` against `Sym<Interval>` with every rule off, on the M10-3 pins.
- **The one phrase I could not sign anywhere:** B's decision 1, "Nothing reads the interval except as one enclosure behind the door". Read literally it would require routing every bracket read in construction code (levers, budgets, structure selection) through the door, which no reply intends.
