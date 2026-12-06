## For Ev

**Recommendation (likely):** four decisions, replacing item 1 as asked. Item 2 is settled as (a).

**Terms.**
- A *box* is a product of parameter intervals; a *member* is one point of it.
- An *expression* is the record of how a value was made from the parameters: the value as a function on the box.
- The *interval* of a value is the range computed operation by operation; it treats two values that share a parameter as unrelated.
- A *read* is any place a value is consulted.

**The decisions.**

1. **Over a box of real width, a value is its expression. Its interval is a cache: the cheapest certified enclosure of that function, with no standing of its own.** Nothing reads the interval except as one enclosure behind the door in 2.
   - *Rejected:* "the interval is the value, and the expression is consulted when it fails". The answers are the same today, but any new reader may take the interval's word alone, as about forty sites did before each was found.
2. **Every read uses any certified enclosure of the expression over the box. A read is:** the sign of a margin, the validity of a value, the choice of a selection's arm, and the range a measurement reports to you. The method is not named.
   - *Rejected:* naming the normal form. On the tour's first drive it decides 0 of 37,294 undecided margins; a first-order enclosure taken from the same expression decides 23,144.
   - *Rejected:* leaving reported ranges out. E12's own example reports [−2e-9, 2.0e-4] for a true [5.8e-5, 1.4e-4].
3. **No document is evaluated over a box of real width at plain `Interval`.** Only the symbolic scalar can widen a parameter into a box. The driver's "expression off" mode goes, and tests that use it are re-cut at the symbolic scalar or at zero width.
   - *Rejected:* keeping that mode as a test instrument. `[simple.checks]` says no mode exists only so a check can read it.
4. **`Interval` is two things:** the arithmetic every enclosure is computed in, and the enclosure of one real at a point (rounding). E1 says so.
   - Untouched: boxes in a chart's own (u, v) domain, whose coordinates are independent.
   - *Rejected:* leaving E1 as it stands. Measured, it certified nothing at study widths.

**Text changes ("old → new").**
- **ERROR-DESIGN E1.**
  - Old: "Interval turns out to be the **sound integration kernel for ANY input measure** — each leaf evaluates through the existing Interval `Real` (three-valued per-leaf answers via decorations) and the measure integrates over leaf verdicts"
  - New: "interval arithmetic turns out to be the **sound integration kernel for ANY input measure**, applied to the function the document computes and never to its values one at a time (a value's interval alone is its marginal, sound but vacuous under shared parameters, as a distribution would be wrong) — each leaf evaluates the document's expression in the parameters, every read of it enclosed over the leaf in interval arithmetic (three-valued per-leaf answers via decorations), and the measure integrates over leaf verdicts"
- **ERROR-DESIGN E6, leaf protocol.** "replay the recipe at `T = Interval` over the leaf box" → "replay the recipe at `Sym<Interval>` over the leaf box"
- **ERROR-DESIGN E12, Decision** (PR 7852's diff sentence, replaced whole):
  - Old: "Everything else is read where it is consulted: over a box, a margin's sign, a value's validity and the choice of a selection's arm are each read on the intersection of the value's enclosure and any certified enclosure of the value's expression over the box's brackets; where the expression gives none, on the value's. A zero read so is measured, not proven."
  - New: "Everything else is read where it is consulted. Over a box a value is its expression, and a margin's sign, a value's validity, the choice of a selection's arm and a measurement's reported range are each read on the meet of certified enclosures of that expression over the box's brackets, of which the value's own interval is the cheapest and is never read alone; where the value has no expression (found by iteration), on its interval. A zero read so is measured, not proven."
- **DESIGN `[scalars]`.** Insert after the "Interval scalar" bullet: "- **Over a parameter box of real width the scalar is `Sym<Interval>`**: a value there is its expression, every read encloses it ([ERROR-DESIGN E12]), and `Interval` is the arithmetic those enclosures are computed in; plain `Interval` encloses one real at a point."
- Nothing else changes. `chosen_point`, the face anchor's choice read off a value, needs your ruling in its own PR, not this one.

**Possible split, if the others will not sign 1 as worded:** whether 1 is a separate decision or the reason behind 2. I hold that it is one statement: 2 says how a read works, 1 says nothing may bypass it.

Confidence:
- 2: sure.
- 1, 3 and 4: likely.
- The reported range: likely materially wide (E12's own example); the count beside this round says by how much.

## For the orchestrator

- **What moved me.**
  - C, on reported measures: they are reads. That was missing from my round 2.
  - C's (A)/(B) framing: it is my round-2 position ("a value is its expression"), now stated as the decision. "Cheap first reading", "engineering, eager or lazy" and "cache" are one position *only if* nothing may read the interval outside the door. That condition is decision 1, and it is where we could differ.
  - A's keeping plain `Interval` replay as a test instrument: I cannot sign it, because of `[simple.checks]`.
  - C's "refused by the type": I sign it as "only the symbolic scalar can widen a parameter". That is checkable at `authored::<Interval>`.
- **Which counts would change what.**
  - *What the interval decides that the expression could not* (opaque atoms, hulls). Near zero outside iteration atoms means the cache is cost only; that is engineering and changes no decision.
  - *Reported ranges against member spread.* If they are near member spread, the reported-range clause in 2 is tidy rather than urgent, but it stays.
  - *Dependence lost at plain `Interval`.* If it is near zero where plain `Interval` builds, that would undercut decision 3. I expect the opposite.
- **Still owed, unchanged.** A row for `chosen_point`'s missing re-entry text (DL5.2) and its missing call-site gate. A row for `Dual<Interval>` over a box (`editor-core/src/clearance.rs`), unmeasured.
