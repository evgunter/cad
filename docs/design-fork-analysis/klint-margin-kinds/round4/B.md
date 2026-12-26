**B, round 4. It can be settled without a separate question to the author.** Use my form (distance less the pair's error, floored, asked "past the run's band?"), with one change: only a reading that shows the pair apart goes into the K stream. I moved on that last point.

**1. Records** (pair error 2ε, ε = 1 nm)

| | contact | 5ε gap, failed to part | 10 µm gap |
|---|---|---|---|
| A | 0 | 5ε, rule-1 flag | 10 µm, flagged |
| B in round 3 | 0 | 3ε, rule-1 flag | 9.998 µm, flagged |
| C | −12ε, exempt | −7ε, exempt | exempt |
| **B now** | no sample | no sample | 9.998 µm, flagged |

- **C's contact is again tolerance written as a length**, though harmless.
- **The rule-1 row is a cost.** The distance is true, but no answer rests on it: another direction or the exact reading settles the pair and records its own margin.
- **The 10 µm row is needed.** Once a screen shows a pair apart, I know of no later reading that must record the gap. C loses it.
- "Not shown" still goes on the verdict record as the question's answer. Withholding its sample needs a small addition I have not sized.

**2. `prove`.** This question belongs with `decide`. `prove` is for inequalities in an argument, where the tolerance plays no part. Here the level is the band's own far edge, so another K moves the answer. DESIGN `[verdicts]` already names "is this length past Kε" as a decision. C's best text, `gap − zero`, is asked only after the band has left the gap undecided.

**3. Interval and Sym.** All three show apart when the whole enclosure is past the level, say "not shown" when it is wholly short, and stay open across it. They differ only at exact equality: A and B say apart, C does not. A and B must keep NaN invalid through the floor. At Sym they should take a zero as read, so a contact asks for no proof.

**4. A and B give the same answers up to rounding.** Take B's: it keeps the run's K and the offered tolerance right, with nothing to repair. A's moved band would read K as 4. B's record is also true: it bounds how far apart the parts are once stored error is allowed for. Existing two-sided uses of a moved band stay.

**5. The rule, for `[verdicts]`**, since it is about the band:

> The band alone says how near is too near to tell, so nothing else adds that margin again. A quick test of whether two things are apart takes a lower bound on their distance, less only the error by which what is stored may differ from what was measured, and asks whether the rest is past the band. Each test names that error and derives it. It answers "shown apart" or "not shown", never that they touch or overlap. "Not shown" decides nothing about the geometry.

**Still split:** nothing in the answers. If C holds out, the one fact at issue is whether a true near miss seen only by a screen should be flagged. I say yes.

**Confidence:** B's form over C's, **likely**; A and B equivalent, **sure** from reading; 2ε as each door's error, still **unsure** until derived.