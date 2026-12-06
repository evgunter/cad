# The over-wide support: round 5 (sign the assembled text; one rule left)

The three round-4 replies are beside this file (`A-round-4.md`, `B-round-4.md`, `C-round-4.md`; `git fetch origin boxfinish/briefs`). Read the other two. Round 4 settled: the interval half "may settle a read, never leave one unsettled" (all three); two decisions, not four (all three); "a value is its expression" and "every read encloses it" are one decision.

**The assembled text**, taking for each passage the text most of you named. Each of you named another's text for at least one passage, so check the whole of it.
- **Decisions: A's list** (round 3), as written.
- **E1: C's** (round 3).
- **E6, leaf protocol: C's** (round 3), with its clause "no leaf is certified at `Interval` alone". Two named it with the clause; its author would now drop the clause as said by the signature.
- **E12's Decision sentence: A's two edits** (round 3): "…over a box, a value is its expression: a margin's sign, a value's validity, the choice of a selection's arm and the range a measure reports are each read on…", and appended "The interval computed operation by operation is the cheapest such enclosure and has no other standing: it may settle a read, never leave one unsettled." The PR's "where the expression gives none, on the value's" stays as the PR has it.
- **DESIGN `[scalars]`: A's** appended sentence (round 3).
- **DESIGN's "evaluate the same function with a different scalar type" (intervals, duals): A's change** ("(duals; the expression enclosed in intervals)"), shown to the owner as a change. Two named it; its author withdrew it ("`Sym<Interval>` is a different scalar type, so the sentence stays true"). The sentence on main, in full: `docs/DESIGN.md` line 59 and the lines around it; read it there before you answer.

**The one rule that did not meet** (two of you changed sides on it in round 4, in opposite directions): may a TEST build a document over a parameter box of real width at plain `Interval`?
- Yes: `[simple.checks]` forbids a shipped mode kept for a check's sake, not a test calling the generic evaluator at a type it admits; the comparison rows ("what does the expression buy") keep their instrument.
- No: the one place a parameter is widened into a box is a per-scalar door (`editor-core/src/analysis.rs`, `AxisScalar::axis`, "or `None` when this scalar cannot represent it"), and plain `Interval` answers `None` for a span of real width, in tests as anywhere; the comparison is taken at the pair with every symbolic rule off, which computes the same intervals (not yet run as a differential).

**What to answer** (≤ 20 lines, `## For Ev` first, unsigned, naming no model and no lane; `## For the orchestrator` after; ONE message to the orchestrator, session `session_013QoYWYDafoXFXBkoDoWM5w`):
1. The assembled text: "signed", or the passage and the words you cannot sign.
2. The test rule: your final state having read the other two, and what would have to be true for you to take the other side. If it does not meet this round it goes to the owner as one line with both states.
