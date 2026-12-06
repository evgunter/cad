## For Ev

**1. Assembled text: signed**, every passage as listed.
- On E6's clause "no leaf is certified at `Interval` alone": it is redundant once the signature says it, but harmless. I sign it either way.
- I sign the change to DESIGN's error-propagation sentence. Read in place (line 59), "(intervals, duals)" names plain intervals as the way error is propagated, and that is what you asked about. Leaving it would keep the old reading.

**2. Test rule: no.** No document is built over a parameter box of real width at plain `Interval`, in a test or anywhere else.
- Where it is enforced: the one door that widens a parameter into a box (`AxisScalar::axis`, which already answers "cannot represent it" for some scalars) gives that answer at plain `Interval` for a span of real width.
- The comparison those tests exist for is still available. Run the pair (`Sym<Interval>`, the value with its expression) with every symbolic rule off: by its own contract it computes the same intervals.
- Untouched: intervals at a point, and boxes in a chart's own coordinates. Neither passes through that door.
- I return to my round-3 state. Round 4's "yes" was me signing a wording without weighing the door.
- I would take the other side only if one differential failed: the pair with every rule off against the plain run, on the M10-3 pins, not giving the same intervals bit for bit. Then plain `Interval` would be the only instrument for that comparison, and a test-only door would earn its place.

## For the orchestrator

- **Run that differential before the off mode is deleted.** It is `SymbolicDials::off()` against the pair with every rule off; the M10-3 pins are where to run it.
- Unchecked: whether the pair's own `axis` delegates to `Interval::axis` for its value half. If it does, it needs its own construction once `Interval` answers no for a real-width span.
- If the test rule does not meet this round, the line for Ev is: "may a test widen a parameter into a box at plain `Interval`, to show what the expression buys (yes: a test-only door), or is that comparison taken at the pair with its rules off (no)?"
