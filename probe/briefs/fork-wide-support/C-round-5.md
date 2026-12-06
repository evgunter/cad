## For Ev

**1. The assembled text: signed, with one passage I would leave as main has it.**
- Decisions (A's list), E1, E6 with its clause, E12's Decision sentence with A's two edits, and the `[scalars]` sentence: signed as assembled.
- DESIGN's "Error propagation is 'evaluate the same function with a different scalar type' (intervals, duals) instead of a rewrite": leave it. It sits in the list of what follows from the model being a pure function, and it is still true: over a box the document is evaluated at a different scalar type, the interval-with-expression pair. Neither decision needs it changed, and its author withdrew the change for that reason. If the other two keep it, I do not object to its being shown to you as a change; I would not make it.

**2. The test rule: I move to "yes, through a door only test builds compile", which is one of the two replies' state exactly.**
- Final state: in shipped code plain `Interval` cannot widen a parameter into a box (the per-scalar door answers "cannot represent it" for any span of real width); a test can, through a door that exists only in test builds, the way the kernel already admits a test's own numbers. The comparison rows ("what does the expression buy") keep their instrument.
- What I cannot sign is "yes" with nothing stopping shipped code: if the generic evaluator simply admits it everywhere, the lane decision 2 removes is still buildable outside tests.
- What would move me back to a plain "no": the differential showing that the pair with every symbolic rule off computes the same intervals bit for bit. The test door would then have no use and should go. That has not been run, so I do not rest on it.

## For the orchestrator

- If the third reply holds "tests call the generic evaluator at a type it admits" without a test-only door, the line for Ev is: "may shipped code be able to do what only tests are meant to?" I expect it meets: that reply's own decision 2 says no shipped code evaluates a document over a box at plain `Interval`, and a test-only door is the mechanism that makes that sentence true.
- The DL5.2 precedent for a test door: "a test's number or setting … through the test's door, which only test builds compile" (`crates/geom-core/README.md`).
- Read on main for the DESIGN sentence: `docs/DESIGN.md`, the bullet list under the pure-model principle ("What follows from holding this from day one").
