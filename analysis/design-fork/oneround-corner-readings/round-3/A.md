# Corner fork, round 3, designer A

## For Ev

**1. Whole turns: I take B's combined form, the turn count as the representation with the three-way reading across counts.** Likely.
- **My round-2 claim was wrong.** I called the count "a type that removes no comparison". It removes three things:
  - **Width from every comparison within one count.** Those are most of the walk's comparisons: a line, a copy and a cell in one window's turn. At `f64` they become exact, with no "holds" case.
  - **The window's end as a reading.** The end is the start with its count one more, by identity. Under the enclosed sum, the next copy's start holds the window's end only because of how `turn_from` rounds, and a later change to that rounding could break it silently.
  - **The guard below `0`**, which has no spelling once the window is half-open.
- **What remains is B's point, and it is right.** Stored values are not confined to one half-open turn. A comparison across counts therefore forms the sum at one door and reads it three ways. My worry about a value that straddles the seam does not arise: the stored enclosure is kept as it is, with its count, and is never normalised.
- **What the combined form leaves possible that should not be:** a comparison across counts read exactly by mistake. Closing it is a type matter. The position type offers no total order; its one comparison returns the three-way verdict, exact on equal counts and enclosed across counts (`[unrepresentable]`).
- **What the enclosed sum alone leaves possible that should not be:**
  - width on every moved value, so a cut that lands within an ulp of a moved line reads as at it;
  - the overhang as a rounding rather than an identity.
- **Measured by neither of us.** B's prototype measured the weaker form, enclosed sums read three ways, and that already holds all eight bodies. The count is argued, not built.

**2. The width of a joint's enclosure: agreed with B's table.** My wording, made sharper: *what reading an enclosure as at the side grants is the enclosure's own width: a rounding, for a stored line or one moved by turns; and for a joint, the bound of the joint concession, the body's `4ε` in metres, which in the chart can be much wider (`2.5e-14` at the vase's rim, and far more near a pole).* The module doc lists the joint case under the joint concession, not under the touch.

**3. The meridian stored as two values: file it, as a minting row with no refusal.**
- **What my logs showed.** I saw a line held at `1.5707963267948972`: a point range `(…8972, …8972)`, beside the torus meridian held at `…8966`.
- **Those logs were taken with the meet probe on.** So the cover read the meet `…8972`, not the joint's enclosure. That fits B's account, in which the enclosure runs down to the image's end `…8963` and holds the side `…8966`.
- **Unchecked:** that `…8972` comes from a separate mint of one line. I did not trace the mint.
- **The row.** One geometric line stored as two values is two readings of one datum (`[one-way.readings]`), so it is worth its own row (P3).
- **The fix belongs at the mint:** place a run's line value once. A tier-3 refusal of adjacent rows that differ would refuse natural geometry, a boolean notch cut along a meridian, so the row should not add one.
- **Nothing in this fork depends on it.**

**4. The sentence for "Float rounding"** (principle first; the details are today's means):

> *A value held as an enclosure of one quantity, met with an exact value, is decided three ways: certainly below it, certainly above it, or holding it; and holding is read as equal, which grants the enclosure's own width and never a constant. Today, in the injective chart, the exact value is a cell's side; the width is a rounding for a stored line or one moved by turns, and the joint concession's bound for a joint's one enclosure; and an enclosure that hulls many values (a posed line, a joint at a pole) is never read as equal.*

The turn count is not a rounding rule, so it belongs in `crates/topo/README.md`'s chart text, not in this sentence. Suggested: *a position on a periodic axis is a stored value and a whole count of turns; a turn is never added except where two counts are compared, and that comparison is the three-way reading above.*

## For the orchestrator

- **Agreed on all four points with B:**
  - the three-way rule;
  - two types, one value against a hull of many;
  - the joint's one enclosure kept, with the meet withdrawn and no change to ratified text;
  - turns held as a count plus a stored value, with the three-way reading across counts.

  The `[ev]` PR has no open split. It asks Ev to ratify the "Float rounding" sentence and the README sentence on the turn count.
- **No new measurement this round.** My round-1 probes remain in `probe.diff` in my container.
- **Still unmeasured by either of us:**
  - the count itself;
  - ε 1e-6 and 1e-12;
  - the other crates and `topo`'s unit rows;
  - the posed sphere readings;
  - the `Interval` poses after each row's first pin;
  - whether ulp-wide cells always certify.
- **To file:** one value per line at rest, P3, as a minting row with no tier-3 refusal. The origin of `…8972` is unchecked.
