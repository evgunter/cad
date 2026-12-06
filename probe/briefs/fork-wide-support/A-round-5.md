## For Ev

1. **The assembled text: signed**, including the change to DESIGN's error-propagation sentence ("(duals; the expression enclosed in intervals)"). I re-read it on main, `docs/DESIGN.md` around line 58. Read alone, "(intervals, …)" now says a parameter box is evaluated at an interval, which decision 2 retires. So the change is accurate and small, and showing it to you as a change is right. I take back my withdrawal.
2. **The test rule: no.** No code, test or not, can build a document over a parameter box of real width at plain `Interval`.
   - The one door that widens a parameter into a box already answers "this scalar cannot represent it" for scalars that cannot (`AxisScalar::axis`). Plain `Interval` answers that for any span of real width, so the state is not representable, rather than forbidden by a rule.
   - The comparison ("what the expression buys") is taken at the pair (`Sym<Interval>`, the interval with its expression) with every symbolic rule off.
   - I move here from "yes" because it makes the bad state unrepresentable at a door that already exists.
   - **What would move me back:** a differential showing that the pair with every rule off does not reproduce plain `Interval`'s intervals bit for bit on the M10-3 pins. The comparison would then need its own instrument, and a test-only door would be the cheaper final state.

## For the orchestrator

- Run that differential before the off mode is deleted: `SymbolicDials::off()` against `Sym<Interval>` with all rules off, on the M10-3 pins.
- Check `Sym<T>`'s `axis` impl. If it builds its interval half through `T::axis`, it needs its own construction once `Interval` answers `None` for width.
- `Dual<Interval>`'s path through that door is unchecked; it belongs to the `clearance.rs` row.
- I sign C's added sentence to decision 2 ("Only the pair can widen a parameter into a box; a test that did so at plain `Interval` is re-cut at the pair or at zero width") if the rule goes this way.
