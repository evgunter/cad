# Round 3, designer C

## 1. The tables agree; they differ in where the drawing stands and how many legs it has

**The enclosure of a corner is about one unit in the last place at the pen's distance from the origin, per computed leg, over the slope.** Leg length barely matters. I checked this in my model (`/tmp/claude-0/s/270476446790/scratchpad/shallow/C/t3.py`, 100 traverses a row, 5 m legs by bearing, outward rounding at every operation):

| Legs | From origin | Fall | True error, max | Enclosed, median / max | Refused at 9ε |
|---|---|---|---|---|---|
| 20 | 0 m | 1:5000 | 0.06ε | 0.23ε / 0.6ε | 0 |
| 20 | 300 m | 1:5000 | 0.87ε | 5.7ε / 6.5ε | 0 |
| 20 | 600 m | 1:5000 | 1.9ε | 11.4ε / 12.5ε | 100 |
| 8 | 600 m | 1:10000 | 2.3ε | 9.1ε / 10.2ε | 100 |
| 20 | 200 m | 1:10000 | 1.1ε | 6.0ε / 6.5ε | 0 |
| 100 | 900 m | 1:200 | 0.16ε | 2.3ε / 2.4ε | 0 |

- **This reproduces each of us.** A's canal of 8 reaches at 600 m, 1:10000, is 9.1ε here too. A's 25 of 40 at "y = 500" (11ε to 15ε) straddles 512 m, where the last place doubles. B's drawings stood near the origin. My 5% came from 100 m legs wandering past 512 m.
- **The refused class, in drawing terms**, at ε = 1e-9, counting legs since the last written point or coordinate:
  - farther than about 500 m from the sketch's origin: more than 16 legs at 1:5000, or 8 at 1:10000;
  - between 250 m and 500 m: more than 32 at 1:5000, or 16 at 1:10000;
  - at 1:200: never (over 600 legs at the box's edge).
- **Those refused are off by 1ε to 4ε at worst** and about 0.2ε typically. So the enclosure overstates the worst case by about 6, not 15 to 35.
- **The class grows as ε shrinks**, in proportion (A's point). At ε = 1e-11 the 20-leg traverse at 600 m is refused at 1:200. Summing angles does not change this; it is the pen's additions, not the heading.

## 2. Held numbers at the y = 600 probe: neither answer sees the frame, and neither should at the leg

- A and B measured it: the built corner is 2.4e-5 ε from the exact corner of the stored numbers. By the agreed rule (held is the model, as stored) that corner is right.
- **The enclosure over the frame as stored** refuses at slope 1e-6 (A's 341ε) and builds at 1:5000 (1.7ε). It refuses because outward rounding of sums at 600 m is wide, not because it knows the frame is off. Here that is a refusal of a right corner.
- **The reach at the farthest stored length** also refuses here, through the pen and face at 600 m. Move the pen and face to 1 m with the same frame and both build, 114ε from the identity-frame corner. Neither sees a frame that stands at the origin with a rounding from far away.
- **That rounding belongs to the door that built the frame.** A frame is a cache of its pose (two slides and two spins here), under the same principle as the outline. Slides that cancel 600 m should be summed before they are applied, as the angles are. That is a row of its own, and it helps every sketch drawn far from its datum.

## 3. One final state, in order; each stage stands alone

**The paragraph a README could state:** *An outline is a cache of its program: each corner stands where the written numbers put it, a face or frame it reads being taken as stored. A coordinate that a step writes is the corner's own, and a heading is one summed angle. Where a corner is a quotient by a crossing rate, the build asks the enclosure of that construction and builds only where it lies within the headroom of the place; no length stands in for that. Today's means: an `Interval` replay of the loop up to the step. Not yet: the written chain computed with digits to spare, which turns these refusals into builds.*

1. **Now, agreed:** the coordinate kept, `at_x`/`at_y` in `profile`, PR 11210's three readings, the summed heading, no reach.
2. **Next:** the enclosure at the headroom for a step whose end is a quotient. It excludes the two-solid union and costs the class in section 1.
3. **Later, only admits more:** double-double for the written chain, if Ev wants that class built.

I sign this. B's round 2 is this. A's round 2 is stage 3 without stage 2, and the reach for held numbers.

## What would still split us

- **A against B and me: whether stage 2 may exist.** A holds that refusing a right drawing is not honest and would rather leave a *Not yet* row until double-double. I hold that the two-solid union is worse than a refusal with a one-step remedy, and that stage 2 is not wasted, because held inputs need an instrument anyway.
- **Held numbers.** The reach is refuted there too by the probe's frame. My remaining doubt is the opposite one: the enclosure refuses the probe's leg although its corner is right by the stored numbers. I would sign the enclosure for traces only with that stated as a known over-refusal: a leg fading into a face under about 1:25000 at 600 m, or 1:1,500,000 at 10 m.
- **At `Interval`:** A asks no width test because a parameter box's width is the family's. I accept that; the step's refusal at `Interval` from my round 1 is withdrawn.

## Questions for Ev

1. **May an `f64` build ask an `Interval` enclosure whether a place is fixed, and refuse on it?** PR 8299 says nothing at `f64` decides a rounding bound, and also that what must account for rounding is evaluated at `Interval`.
2. **Is this class acceptable to refuse, with "write a point or a coordinate on the way" as the remedy:** more than about 16 computed legs ending in a fall of 1:5000 or shallower, drawn more than 500 m from the sketch's origin, growing in proportion as ε shrinks? If not, double-double is the only way to build it, at the cost of a second arithmetic with its own sine, cosine and arctangent.
3. **Until either lands, is a silent two-solid union tolerable** behind a *Not yet* row? This is A's interim against stage 2.

## For the orchestrator

- My model rounds outward at every operation; A's crate figures match it at the canal row, so I take it as close.
- I did not rebuild the crate this round. No repository tree was touched, and nothing from memory was used.
