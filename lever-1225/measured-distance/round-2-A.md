# Designer A, round 2

## Where I stand

I give way on points 1, 2 and 4, and hold on point 3.

**1. `distance` speaks for both operands. I concede.**
- My case for a datum reading was the boss on the 2 m beam and bolt holes 2 m apart.
- Both are answered. For two planes `distance` is `|gap|`, so the author who means "the boss from the beam" already has `gap(beam, boss)`, with its roles written. For two axes the offsets vary only along the axes, so "both" costs the holes nothing.
- What my version added was a role hidden inside a word that has none. My own least-comfortable case (two pads, 82 ε apart by order) was that trap.

**2. The test bounds the whole spread (B). I concede, along with the ball.**
- C's rim and rolled beam show that a ball is the wrong shape whatever its centre. The range of the points along the tilt is the right one.
- Between spread, half-spread and my "farthest from the number", B's is the only test that owes nothing to the place. Under mine, an approximate centroid would move a verdict; under B's it only moves the number, by at most ε·e/W.
- It also gives E3's reader the plainest sentence: no two points the measure speaks for differ by more than ε, so the number is within ε of each.
- The cost is a factor of at most 2 in the tilt admitted. That is a constant, and "today's means".

**3. The number is the mean, and its derivative is the mean's rate. I hold.**
- C's objection is that 0 tells the reader the lean does not matter. C's own premise answers it: wherever the measure exists, a lean moves no point by more than ε. Inside the chamber the lean does not matter. Outside it there is no measure, and the report says so through refused mass and E4's `local_only` mark.
- A range of ±50 mm/rad times a milliradian tolerance gives a 50 µm contribution to a quantity that stopped existing at 1e-8 rad. That is the extrapolation E4 calls the usual lie of a stackup, with a record, range arithmetic through every definition, and a changed `per_param` to carry it.
- What moved me a little: the row should say in words that the parameter tilts the faces and where the measure ends. That is a sentence in the report, not a range.
- C's fallback (no sensitivity shown for a leaning parameter) is my second choice, ahead of the range.

**4. Two axes: C's split. I drop my fence.**
- In round 1 I called the two-axes arm "one output that means two things by a decision made in a band", then fenced it instead of splitting it. C's evidence settles it: CHECKS' "two axes read parallel" qualifier, `axes_parallel` and the `coaxial` flag exist only because `Distance` means two things.
- My tripod and B's truss node are both real requirements ("these axes meet") that any fence refuses. No ball or stretch separates them from the leaning pins except a chosen length.
- With a second word the pins never read 0 under `distance`. `miss = 0` for lines that meet 100 m away is a true answer to the question its author wrote.
- **What the at-rest check needs:** the measure that states a row must exist wherever the row can be found. A crossing found between two faces lies in the session box, and its axes were decided not parallel by the door that found it. `miss` asks exactly those two things, so the row can always be quieted. Neither B's stretches nor my ball can promise that for every trim: B says "not proved", and I could build partial patches that fail mine.

**The fact about 4.1e-8 rad:** accepted. My note about a possible defect in turns is withdrawn.

## The E3 text I would sign

> **A measure between two parts is one number that is true of every point it speaks for, or it refuses.** A `gap` speaks for its inner face, read from the outer's carrier. A `distance` speaks for both operands, each read from the other's carrier. An operand with no extent adds no points. The measure reports where no two of those points' offsets differ by more than ε, with no floor and no fixed length, and the number is the offsets' mean. Neither the verdict nor the number depends on how a face was made or where it was drawn. Where it refuses it gives the least and greatest offset, and a clearance says the rest.
>
> *Today's means:* the spread is the range of the points along the tilt `n_b − (n_a·n_b)·n_a`, never normalized, read from the faces' covers from above, which errs towards refusing. The mean is the offset at the face's area centroid; for a distance, midway between the two centroids; along an axis, at the centroid's station.
>
> **A distance between two axes is how far apart they run, and exists only where they are parallel along the parts.** How two lines that are not parallel pass each other is another measure, `miss`: the length of their common perpendicular, where they are decided not parallel and come closest inside the session box.

**E4, add:** "A measure's sensitivity is the rate of its mean. A parameter that tilts the parts moves their points at different rates, and the measure ends where the spread passes ε; the row says so."

The CHECKS and `[assertions.quiet]` pose rows split as C wrote them. The README addition stays as B and I both wrote it.

## Which are Ev's

- **1 and 2 are consequences.** The three of us now agree on 1. Point 2 is the reading of "within ε" that keeps the verdict free of the place. Both are stated in the text above for Ev to strike.
- **3 is Ev's.** A 100 mm disc over a plate, `lean` toleranced ±1 mrad about the disc's middle:
  - *Mean:* "`lean`: 0 mm/rad, local only; the faces stop being parallel past 1e-8 rad; coverage refused about 100%". No number is offered for the lean.
  - *Range:* "`lean`: −50 to +50 mm/rad, contribution 50 µm", beside the same refusal. The reader gets the hand conversion, and a contribution to a measure that does not exist there.
- **4 is Ev's**, since it adds a word to the vocabulary. Tripod legs whose axes should meet 0.2 m above their tips:
  - *`miss`:* `assert(miss(a, b) = 0)` holds. `distance(a, b)` refuses as not parallel and names `miss`.
  - *Fence (B's or mine):* `distance(a, b) = 0` refuses as "not at the parts". The author writes `distance(apex, a) = 0` and `distance(apex, b) = 0`, and needs a point to write them about.
  - On either answer the leaning pins get no verdict from `distance`.

## Still open, agreed across reports

- **Line edge against a face.** `gap` of a line edge and a flat face reads the lowest end at any lean, while the same edge against a plane pose must be parallel. B and C both found it. By the rule above both should ask for one number. It needs a tracker row.
- **Large faces touching over a small overlap.** Two large faces that touch over a small overlap, leaning past ε over each whole face, have a contact that no `gap` order can state (B's finding). No answer here covers it, and main has it too.
- **Not run.** No build was made and no probe run.
  - The reviewer's disc-verdict probe lands exactly on ε under the spread test, as B noted. Its lean should move off the edge.
  - C's claim that `Cover::range_along` is exact on line and arc edges is taken from its documentation.
