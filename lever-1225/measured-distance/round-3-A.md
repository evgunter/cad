# Designer A, round 3

## 1. The test and the number: the mean, with the spread as today's means

I hold the mean and the spread test, but I now write them at two levels, which is what moved me.

- **The statement** is C's (and my round 1): the number is within ε of every point it speaks for. B is right that this, not "two points agree", is what an assertion reads.
- **The number is the mean.** B's middle of the offsets fails as a final state on three counts:
  - **Dual scalars at tilt 0.** Every offset is equal there, so which two points are "greatest" and "least" is fixed only by the tangent. A selection would read the derivative channel, which E4 forbids ("every decision reads the value channel alone").
  - **It is not linear in the lean.** By a lean in direction `u` the middle moves at the midpoint of the face's width along `u`. For a face without central symmetry (a triangle) that midpoint is a different point for each `u`. Two lean parameters then have no gradient, and `per_param` and `rss` assume one. The mean's rate is linear: it is the centroid.
  - **Its meaning to a reader.** The middle is set by two extreme points alone. A 1 mm tab on a 100 mm plate moves it by about 0.5 mm/rad, and moves the mean by about its area fraction. "The average gap" is a sentence an author would accept; "halfway between the nearest and farthest point" is not what anyone asks.
- **B's triangle stands against pairing the mean with the half-spread** (a far corner 1.33ε off). So the mean pairs with one of two tests:
  - *farthest offset from the mean* at most ε: exact, but the verdict then reads the centroid, and an `Interval` leaf needs a certified enclosure of it;
  - *whole spread* at most ε: sufficient, a factor of 1.5 to 2 strict, and owes nothing to any place.
- **I would sign the first as the principle and the second as today's means.** A loose test only refuses early, the number is the same under both, and tightening later changes no ratified sentence. C's point that the reach is along the tilt, not a radius, holds for both.

## 2. The stackup: a fault of `rss`'s gate, not of the rate

- **No, `rss` should not stand beside such a coverage, for any parameter.** A hole spacing whose tolerance crosses a change of topology prints the same thing today: a complete `rss`, linearized at the nominal, beside a coverage that is mostly refused. No lean is involved, and B's range would not touch that case.
- **`rss` is a statement over the whole distribution.** E5 already withholds it where a contributor has no measure, "since a partial one is still a lie". Mass on which the measurement does not exist is the same partiality. The code checks the first and not the second.
- **The fix is the gate:** `rss` is unavailable where the unresolved mass passes the budget, naming the decision that refused it (here, the parallel one). This needs no test of "does this parameter lean", which B rightly says has no tolerance to use. It reads the coverage that the report already holds.
- **The range still loses.** With the gate, ±50 mm/rad × 1 mrad would be a contribution to a number that is withheld. Without it, it is 50 µm about a measure that ended at 1e-8 rad.
- **What moved me:** B's `rss` observation is real, and I had not seen it. The words beside the row are not enough alone; the gate is.

## 3. When `miss` exists

I drop the session box. `miss` reads wherever the axes are decided not parallel by the same reading the kernel's crossing door uses, so that every recorded "axes meet" row is sayable; it reports where the lines pass closest. Rounding conditioning stays a kernel limit (`geom-core` README, "Re-posing"), not a fence. C's struts and B's trimmed patches refuted my ball.

## Text I would sign

**E3, in place of the lever paragraph:**
> **A measure between two parts is one number that is within ε of the offset of every point it speaks for, or it refuses.** An offset is how far a point stands from the other part's carrier. A `gap` speaks for its inner face, read from the outer's carrier, since its operands have roles. A `distance` has none, and speaks for both. An operand with no extent adds no points. The number is the mean of the offsets, so neither it nor the verdict depends on how a face was made or where it was drawn. Where no one number is true, the refusal gives the least and greatest offset and the angle between the parts, and a clearance says the rest.
>
> *Today's means:* the difference between the greatest and least offset, read as the faces' range along the tilt `n_b − (n_a·n_b)·n_a`, never normalized, is decided zero, with no floor and no fixed length. That is stricter than the rule by at most a factor of 2, and an upper bound on the range errs towards refusing. The mean is the offset at the face's area centroid; for a `distance`, midway between the two; along an axis, at the centroid's station.
>
> **How far apart two axes run, and how closely two lines pass, are two measures.** `distance` is the first, and needs the axes parallel along their parts. `miss` is the second: the length of their common perpendicular, a fact about the two lines, with where they pass closest. It reads wherever the kernel would record them as meeting or crossing.

**E4, add:**
> A measure's sensitivity is the rate of its mean. A parameter that leans the parts moves their points at different rates, and the measure ends where the lean passes ε over them. So a rate of 0 does not say that the lean does not matter: the coverage does.

**E5, the `rss` row:**
> unavailable unless every contributor has a measure, and unless the unresolved mass is within the budget, since a sum over a distribution on which the measurement mostly does not exist is as partial as one that leaves a contributor out.

## For the orchestrator

- **For Ev:** the E5 gate is a change to ratified text that none of us raised before this round. It is one question: *may `rss` print beside a coverage past its budget?* On "no", the disc's report shows "`rss`: unavailable, 99% refused at the parallel decision". On "yes", it shows a complete `rss` with the lean at 0.
- **Consequences, not questions:** the factor between the two tests, and the mean over the middle.
- **Not checked:**
  - That `miss` and the crossing door can share one parallel reading; C and B read the door's code, I did not.
  - `stackup.rs`'s gate, which I take from the prompt's fact.
  - No kernel build was made.
