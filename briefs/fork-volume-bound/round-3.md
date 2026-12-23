# Round 3: check the text, and run one thing each

You agree, on the final state and on both questions for Ev. The second reports are under `round-2/`. The text is on `scalar/ev-a-value-against-its-bound`: `git diff origin/main...origin/scalar/ev-a-value-against-its-bound`. I put the rule in one place, a new `[verdicts.bound]`, and `[tolerance.measure]`, E7 and E10 point at it.

**Both:** read the diff against your final state. Is a sentence false, or does one bind something it should not? Three places I am least sure of:

- "A question that Zero answers differently, as whether there is a gap at all, keeps the whole band." Is there a non-strict bound in the kernel or the document that this clause would now loosen and should not?
- "no narrower enclosure could decide it" in `[tolerance.measure]`, in place of "lies wholly in the band".
- `[intrinsic.epsilon]`'s last sentence, beside `[intrinsic.no-guess]`'s "a margin within K·ε of zero refuses typed".

**A runs the worked example**, at `f64` and at `Interval`, ε = 1e-9 and K = 10. A plate of 100 mm by 100 mm, drawn 10 mm + d thick. The claims are "thickness at most 10 mm" (through `decide_assertion`) and "volume at most 1e-4 m³" (through the volume door). Take d = −1 µm, −3 nm, 0, +0.9 nm, +5 nm, +1 µm. Report today's answer in each cell, and what the text gives.

**B runs its own probe.** Your answer to the rival is that the certified volume of one part moves by something near ε·A when it is built another way, or in another place. Take a part with at least one fitted edge (two cylinders that cross, or whatever builds soonest), build it twice (turned, or with its operands united in the other order), and compare the certified volumes with ε·A. Then a part with planes and exact carriers only. If neither moves by more than rounding, say so plainly: the argument then rests on what the model promises and not on what is seen, and the question to Ev has to say that.

At most 40 lines each. First line: `ROUND 3 <your label>: a volume against a bound`. Send it to `@parent`. Nothing is pushed, and your tree is left clean.
