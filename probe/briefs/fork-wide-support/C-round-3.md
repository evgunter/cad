## For Ev

**The three of us now hold one position, and I withdraw the separate decision I asked you for last round.** What is left for you is item 1 with one word added, and two sentences that say what an interval is for.

**Terms.** A *box* is the set of parameter values a study covers; a *member* is one point of it. Over a box each computed number is a function of the parameters; its *expression* is the record of how it was made, i.e. that function. An *interval* keeps a number's range. The *pair* (`Sym<Interval>` in the code) holds both. A *read* is a place a value is consulted.

**What moved me.**
- Last round I put a choice to you: "the function is the value and the interval a cache with no standing" against "the interval is the value and the expression a door", and asked for a gate under the second. Reading the other two, this is not a choice. Computing the expression operation by operation in interval arithmetic *is* the interval half; it is one enclosure of the same function, the cheapest, done early. Whether it is computed eagerly or on demand returns the same enclosures and is engineering.
- I also overstated the risk. When the interval half alone gives a definite answer, that answer is correct: it is a sound enclosure. Its only failure is to give none (undecided, or "may be invalid"). So nothing needs to be forbidden from reading it; what must hold is that no read *stops* at its non-answer. Item 1's sentence says exactly that, for every read. No gate is needed.
- "The type refuses a box at plain `Interval`" was too strong. The evaluator is generic and a plain-interval replay over a box is sound, only nearly empty. What should go is the *shipped* mode that certifies there.

**Where I stand on the five points.**
1. *Plain-interval replay over a box:* no shipped code certifies a leaf that way; the driver's expression-off mode is removed. Tests may still run it as a comparison. (One reply says "test instrument", one "gone": these are the same state once "gone" means from shipped code.)
2. *The range a measurement reports:* it is a read and goes through the same door. Item 1's sentence should name it.
3. *What you are asked:* the list below.
4. *The operation-by-operation value inside the pair:* one position in three wordings. It is the first enclosure tried; right when it answers; never the last word when it does not.
5. *Other roles:* an interval over a box of a chart's own coordinates (a (u, v) cell of a surface) is the classical use and is served; I would name it in the text so that nobody reads "not over a box" as covering it. A derivative carried beside an interval over a box certifies nothing today and is unmeasured: a tracker row, not a decision. `chosen_point` is your separate ruling.

**The decisions, as one list I believe all three can sign.**
1. **Over a parameter box every read uses a certified enclosure of the value's expression as well as its computed interval: a sign, a validity check, a branch choice, and the range a measurement reports.** The sentence names no method. *Rejected:* reading the interval alone (measured: it certifies nothing at real widths); carrying first-order dependence inside every value (a second, lossy copy of the expression).
2. **The text says what an interval is for: the enclosure of one real number at a point, the enclosure of a function over a box of its own coordinates, and the arithmetic in which every enclosure is computed. It is not the value of a quantity over a parameter box; there the value is its expression, and no leaf is certified at an interval alone.** *Rejected:* leaving E1 saying each leaf is evaluated at the interval, which has not been true of the shipped driver since E12 and is what your question caught.

Not asked of you: eager or on-demand computation of the interval half; which enclosure method runs first.

**The text, old → new.**
- *E1, second paragraph.* Old: "Interval turns out to be the **sound integration kernel for ANY input measure** — each leaf evaluates through the existing Interval `Real` (three-valued per-leaf answers via decorations) and the measure integrates over leaf verdicts". New: "interval arithmetic turns out to be the **sound integration kernel for ANY input measure** — over a leaf each value is a function of the parameters, held as its expression (E12), and each leaf evaluates by enclosing those functions in interval arithmetic (three-valued per-leaf answers via decorations), and the measure integrates over leaf verdicts. An interval alone encloses one real at a point, or a function over a box of its own coordinates; it is not the value of a quantity over a parameter box, because it keeps each quantity's range and forgets which quantities move together".
- *E6, leaf protocol.* Old: "replay the recipe at `T = Interval` over the leaf box (parameters = intervals; witness data verbatim per E8)". New: "replay the recipe at `T = Sym<Interval>` over the leaf box (parameters = symbols over their intervals; witness data verbatim per E8); no leaf is certified at `Interval` alone".
- *E12, Decision* (the PR's sentence, one phrase added). Old: "a margin's sign, a value's validity and the choice of a selection's arm are each read". New: "a margin's sign, a value's validity, the choice of a selection's arm and a measurement's reported range are each read".
- *DESIGN `[scalars]`, the "Interval scalar" bullet, appended:* "It encloses one real, or a function over a box of its own coordinates, and is the arithmetic every enclosure is computed in; over a parameter box of real width a document is evaluated at `Sym<Interval>` (ERROR-DESIGN E1, E12)."

**No split remains from my side.**

**What the count would change.** If a reported measurement's range is close to its members' spread, the phrase added to E12 is tidiness and could wait; if it is several times wider, it is needed now. The interval half's share of reads and of time decides only eager against on-demand. If plain intervals turned out to lose almost nothing to dependence at study widths, decision 2 would be wrong; every measurement so far says the opposite.

**Confidence.** The merged list: likely. That my last round's choice was not a real one: sure. The four texts say no more than the two decisions: likely.

## For the orchestrator

- **Your reading of the three is right.** On point 4, they do not differ on whether anything may read the interval half alone: all three allow it when it answers.
- **Words I could not sign in the others' replies.** B's decision 1 "Site re-spellings made for the box's sake go with it": I sign it only with round 1's condition (removed where a measurement shows nothing lost; PR 7724's bounded roots stay). A's "E1 … changed to 'through `Sym<Interval>`'" alone is too thin: it renames the scalar without saying why, and the why is what Ev asked.
- **E6's second sentence** ("Measure enclosures are containment-true over the whole leaf") stays true under the new text and needs no change.
- **Removing the driver's expression-off arm** touches `SymbolicDials::off()`, `LeafLane::Numeric` and `LeafPrior::Numeric` in `editor-core`, and the tests that use them to show what the tier buys (`m10_3_driver_interval`, `m10_4_stackup_interval`, `intent_s5_a_relation`). Those tests can call the generic evaluator at `Interval` directly. I did not check whether `LeafPrior::Numeric` has a consumer at zero width that must stay.
- **`[simple.conditioned]`'s** "the `Interval` lane exists for what must account for it" is about rounding at a point and is consistent with decision 2; no change.
- **Rows to file, not decisions:** `Dual<Interval>` over a box in `editor-core/src/clearance.rs` (unmeasured dependency loss in a derivative's sign); the `gather-carries` census run at plain `Interval` over a joint box (moves to the pair).
