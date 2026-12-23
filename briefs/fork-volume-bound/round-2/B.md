ROUND 2 B: a volume against a bound

## What moved me

- **The allowed side: I now agree with A** (my round 1 left it unsaid). Reason below, from `[verdicts]`, not from A's say-so.
- **The area's ends: I agree with A.** "Holds within ε·A" must use the area's lower end and "fails past K·ε·A" its upper; `deciding_walk`'s one upper end is wrong for "holds".
- **Reversed ends by the two numbers, and the empty body's 0/0: I agree with A.** Both are right under either answer from Ev.
- I did not move on anything else; A's "moving every point by at most ε: can it change the answer?" is a better statement of the test than mine and I take it for the text.

## 1. The allowed side

The sliver band exists because the **answer** is unknown, not because the number is. `[verdicts]`: the band "forbids deciding a sign inside the band. It does not forbid asking which part of the band a length lies in". `[intrinsic.no-guess]` refuses only "where the geometry does not determine an answer". In the sliver the open question is "is this margin zero or positive?". For `≤` and `≥` both readings give *holds*, so the geometry determines the answer and a refusal there is a refusal of a determined answer. `[verdicts]` also says how to build it: "an instrument represents no tie-break the band forbids it to make … it is posed so that the choice does not arise". So the claim is posed as one question with two thresholds on the wrong side only: holds unless past the bound by more than ε; fails if past by more than K·ε; between, the model does not say. For `=` zero-or-not *is* the answer, so its sliver stays undetermined on both sides.

**A drive.** E6: "an assertion's answer is not compared", so no leaf certifies differently and no topology moves. What changes is refused mass: a leaf whose margin's enclosure sits in the allowed side's sliver refuses today ("a sliver is refused, never refined"), and one straddling ε on the allowed side bisects. Both would hold. The pins that count `assert_bound` refusals (`m10_10_pins_interval.rs` and its neighbours) re-pin downward. (likely; read from E6 and the tests' docs, not run.) The record should hold the claim's answer and not a sign that tells Zero from Positive, or a zero-width replay could differ from its witness in a distinction the answer does not have.

**Where it belongs.** For the volume door it is part of this question: the door is being built to its rule and nothing shares its code yet. For lengths and clearances it changes ratified ERROR-DESIGN text (E7 "a sliver … `d − c` is a margin like any other", E3's "otherwise the assertion refuses") and pinned masses, on ERROR's ground: a row of its own, and a second numbered question on the same PR, since it is the same rule.

## 2. The case against, at its strongest

*"The author typed a number. The body has a volume. The kernel certifies a bracket around that volume. The claim holds when the whole bracket is at or under the limit, fails when the whole bracket is over, and otherwise the kernel says it cannot tell and hands back the bracket. There is no K, no area, no first-order argument and nothing to explain: the author who wants slack knows how much and types it, which is 'every caller states what it needs'. Rounding is inside the bracket. It is how a sign is read, and it is the only reading under which V/A is gone entirely."*

The answer: the bracket certifies the **sum**, not the **shape**. Every point of the body the kernel holds is within ε of the body the document describes, so the described body's volume is the bracket ± ε·A. A "fails" on a bracket 0.5 ε·A over the limit is a claim about the described body that the kernel does not have: the same part turned, or united in another order, can land 0.5 ε·A under (`[intrinsic.contingent]`, `[intrinsic.invariance]`). To be honest the rival must widen its bracket by ε·A, and then the area is back. "No lever anywhere" is available only by promising an exactness the kernel does not promise. A sign differs because no within-ε motion changes it; and V = b is the ordinary designed case, where V = 0 is not.

**The plate** (200 m² of skin, 1e-7 m³ over, answered *holds*). The excess is a layer half a nanometre thick over the plate's skin. The model was run to one nanometre: it cannot tell this plate from one without the layer, and built another way the same plate would measure that much under. A real plate is off by a million times more. An author who is not content has three moves, each one stating a need the kernel could not have known: type the limit with the allowance they mean (at most 1 − 1e-6); run at a finer ε (at 1e-11 the plate *fails*); or ask for the number at a resolution and read the bracket. The band stop and the holds both carry the margin in metres, so the author sees "0.5 nm of skin".

## 3. How an enclosure ends (`≤`; `≥` mirrors)

Let d = (b − V)/A. **Worst end**: at the volume's high end, over the area's *lower* end. **Best end**: at the volume's low end; over the area's *upper* end when asking "past K·ε", over its lower end when asking "within ε". Places: *ok* d ≥ −ε (allowed side or within ε); *sliver* −K·ε ≤ d < −ε; *past* d < −K·ε.

| worst end \ best end | ok | sliver | past |
|---|---|---|---|
| **ok** | holds | (cannot occur) | (cannot occur) |
| **sliver** | refine | stops, undetermined, with the margin and recourse | (cannot occur) |
| **past** | refine | refine | fails |

"Refine" that can refine no further (`Floor`, `Wall`) is the one quadrature refusal, carrying the bracket. So an enclosure with the bound inside it holds if its worst end is ok; a sliver and an ok together refine, as I said; a sliver and a past together refine too. `=` holds when both ends are within ε of c, fails when either end is past K·ε on either side, stops undetermined when wholly in one side's sliver, else refines.

## 4. `Contains`

- `Contains[c, c]` **is** the `=` of a length assertion: `≥ c` and `≤ c` both hold exactly where the volume is within ε of c. Yes.
- Reversed ends are judged by comparing the two typed numbers, as the clearance's `EmptyBand` does: a contradiction in the claim cannot depend on the body. Yes.
- **One relation at the door, not four** (moved slightly from round 1): a claim is a bound from below, from above, or both, which is E3's own sentence for a clearance. `AtMost` and `AtLeast` are that claim with one end; `=` is both ends equal. So the door has `Sign`, `Resolution` and one bounded claim whose shape is the clearance's, and the document's future volume assertion needs nothing else. Two separate questions would also work semantically, but would walk the surface's refinement twice against two budgets.

## 5. The words

`[intrinsic.epsilon]`, last sentence becomes:
> ε reaches a quantity only through the points it is made from: an answer is in doubt exactly where moving every point by at most ε could change it. A shape's own average (a mean width 2A/P, a mean thickness V/A) is the distance of no point and decides nothing against ε.

`[tolerance.measure]`, first bullet, in place of "The door refines … at every round it asks":
> A claim against a bound holds unless the measure is past the bound by more than moving every point by ε could account for, fails where it is past by more than K times that, and between them the model does not say; a measure on the allowed side is never in doubt for being close. A sign has no such room and is read off its enclosure alone. Today's means for a volume: the excess over the measured surface's area, which is to first order the least distance some point must move to close it. The door refines where the enclosure is widest until the claim holds or fails, lies wholly in that gap, refinement stops paying, or the budget is spent, and records the answer at every round it asks.

Second bullet: "the mean boundary displacement it needs" becomes "the boundary displacement its width may amount to"; "The model defines its measures only to ε of boundary displacement" becomes "The model defines a volume only to ε of boundary displacement".

**What goes:** "mean" wherever it describes this quotient; "the enclosure lies wholly in the band"; "its measures" (false of an area); "a relation against a bound, or a containment" becomes "or a claim bounded from below, from above or both". `[tolerance.margins]` (i) needs no new item: "a measure over the lever at which it is a point's displacement" already covers it.

## 6. The plan

1. **The door (SCALAR; `topo::props::settle`, a `geom-core` margin door, the Python words).** The quotient's own `Margin` door, stated as the least displacement; the claim's one-sided reading with the table above and the area's two ends; the band stop carrying its margin and recourse; reversed ends by the numbers; the empty body; `volume_holds` and its like asking `[c, c]`; `[tolerance.measure]` and `[intrinsic.epsilon]` as above. Right by itself: the door then does what its clause says. Waits on Ev's first answer, because the clause text is ratified. *If Ev answers the other way*, undone: the new margin door, the thresholds (one function), the band stop's payload, the `[c, c]` tests and the ε floor on a resolution. Kept: reversed ends by the numbers, the empty body, the single bounded claim.
2. **One shared claim (ERROR's ground; `editor-core` `decide_assertion`, the clearance sweep, E3/E7/E10 text, the `assert_bound` pins).** Hoist unit 1's function to `geom-core` and read lengths and clearances through it. Waits on unit 1 and on Ev's second answer. On a no, the function is still shared, with a flag-free two-sided reading for lengths and the volume door follows whichever Ev chose.
3. **A volume in a document (`work/atrest/a-mass-property-cannot-be-measured-in-a-document`).** Through the shared claim with the volume's lever. Waits on unit 2. A line in that row now: never through `decide_assertion` as it stands.
4. **The rest of the SCALAR row**: the 2A/P sites, and `over_lever`'s doc losing its two sentences when its last such caller goes. Independent.

## 7. What is Ev's

Two questions, the second separable:

1. **When a part's volume is past its typed limit by less than a layer ε thick over its whole skin, does the limit hold?** Example: the plate above, half a nanometre of skin over. Yes: it holds, because the model cannot tell it from the limit (and a volume equal to its limit holds, which today has no answer at all). No: the certified number alone decides, the plate fails, and a unit cube asked "at most 1" answers differently by scalar.
2. **Is a value on the allowed side of its limit ever too close to call?** Example: a shaft 3 nm under its 10 mm limit, which today gets no verdict. No (recommended): it holds, for lengths, clearances and volumes. Yes: Zero holds and the band stays two-sided everywhere, the volume door included.

It is a second question because it changes ratified ERROR-DESIGN text for lengths; for the volume alone I would not have asked it.

## Final state

A claim on a volume is one bounded claim (from below, above, or both), decided on the least distance some point must move to close the gap: it holds unless the volume is past the bound by more than ε of that distance, fails past K·ε, and between them stops with its margin and recourse; `=` is both ends equal; reversed ends are refused on the numbers. Today's means is the excess over the surface's area, through a margin door of its own, with the area's lower end for "holds" and upper for "fails". A sign is read off its enclosure, a resolution stays a length without the word "mean", and no door is built for an area or a curve's length. The same claim, hoisted, then reads lengths and clearances, and later a volume in a document.

**What would move me to the enclosure alone:** a showing that the kernel's bodies are exact to their descriptions for volume (that turning or re-ordering a construction cannot move a certified volume by anything near ε·A), which would make the bracket a claim about the described body. I believe the opposite from `[intrinsic.absolute]` but did not measure it; a probe that builds one part two ways and compares certified brackets would decide it.

Confidence: question 1 likely; the allowed side likely (sure that `[verdicts]` permits it, likely on the drive's consequences, which I read and did not run); the table sure given both; one bounded claim in place of four relations likely.
