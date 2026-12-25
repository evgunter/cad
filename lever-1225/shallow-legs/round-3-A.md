# A, round 3

**I can sign one final state: ask the enclosure at the headroom, with written numbers owed and held numbers taken as stored.** I drop both double-double and my reach for held numbers. What changed is that the refusals of good drawings I found come mostly from how the pen and the sums are *posed*, and that can be cured. After the cures below, none of my drawings refuses at ε = 1e-9.

## 1. Why the tables differ (sure of the cause)

**It is the drawing's distance from the origin, plus padding.** My rows stood at y = 500 and 600; B's and C's started at the origin. A pen held as `y` is re-rounded at 600 m on every leg, so eight short reaches pay eight roundings at 600 m. README W1 already calls that a defect: "width in proportion to the distance from the world's origin".

Three poses, in order of effect:
- **(a) Offset.** Hold each pen coordinate as the last *written* coordinate plus the displacement since, and take the gap as (written target − written base) − displacement.
- **(b) Summed heading.** Already agreed.
- **(c) Sided rounding.** `interval-transcendentals/src/round.rs` steps an inexact sum outward on *both* sides, although the error term that it has just computed says which side needs it. Using the sign halves the width of each sum. The products' residual has a sign too.

Model, 60 drawings a row; each cell is the worst enclosure and the count refused past 9ε. "Padded" steps outward at every operation, a little wider than the crate.

| Drawing (all headings summed) | Worst true error, as held → (a) | Padded, as held | Padded, (a) | (a) and (c) |
|---|---|---|---|---|
| canal, 8 × 100 m by length, 1:10000, y = 600 | 2.2ε → 0.0003ε | 9.1ε, 60 | 0.003ε, 0 | 0.001ε, 0 |
| 20 × 60 m by deflection, 1:5000, y = 500 | 1.9ε → 0.5ε | 19ε, 60 | 8.7ε, 0 | 2.6ε, 0 |
| 20 × 60 m by bearing, 1:10000, y = 500 | 3.6ε → 0.6ε | 26ε, 60 | 7.1ε, 0 | 4.6ε, 0 |
| 20 × 100 m by bearing, 1:10000, from the origin | 1.4ε → 1.4ε | 12ε, 6 | 12.5ε, 7 | 6.3ε, 0 |
| 20 × 100 m by deflection, 1:5000, from the origin | 1.0ε → 1.0ε | 14ε, 37 | 14.5ε, 38 | 4.3ε, 0 |

On the crate's own `Interval`, the canal's half-width is 9.1ε as held and **0.001ε** with (a). With (c) on sums alone it is 4.5ε.

**The class in a drafter's words.** With (a) and (b): *a run of about 2 km drawn by lengths and angles, with no height written on the way, that ends in a leg falling less than about 1 in 5000 to 1 in 10,000.* With (c) as well, I found none that shallow, and a refusal needs a slope nearer 1 in 20,000 on such a run. Distance from the origin no longer matters. The way out is one written coordinate on the way. At a finer ε the class widens in proportion, and so does the true error.

## 2. Held numbers at the y = 600 probe: the enclosure does not see it (sure)

I ran the probe's stored frame, pen and wall through the crate's `Interval`:

| | Width | Off the written corner |
|---|---|---|
| slope 1e-6 | 1.8e-6ε | 114ε |
| slope 1e-7 | 1.6e-6ε | 1136ε |

- **The step would build.** My 341ε came from a model that padded exact sums, and the crate does not pad those. So C's reliance on that figure, and B's expectation of an outward rounding there, both fail. A trace whose sums happen to be inexact would refuse, but by accident.
- **My reach** refuses the probe only because the pen also stands at y = 600. The same frame with pen and wall near its origin has a lever of 1e6 m, inside R, and is missed. So it is unsound too, and I withdraw it.
- **What follows:** no instrument that reads stored numbers can tell how they were made. All three of us already say that held is the model. So the step builds, the text says so, and the remedy lies *where the frame is made*: that frame stores `cos(π/2)` as 6e-17 and picks up a last place at 600 m. It needs its own row.

## What I would sign

> **An outline is a cache of its program, so its corners are the ones that the program's written numbers give.** Each number is posed so that it depends on what was written near it: an end at a written coordinate has that coordinate, a pen is the last written coordinate and the displacement since, and a heading is one summed angle. Where a later piece is built from a place found by dividing by a crossing's rate, the `f64` run asks the enclosure of that construction over the same numbers, and builds only where all of it lies within the headroom of the place. So a corner is never read as definitely apart from geometry that it truly meets, by its own rounding. What a body or a frame holds is taken as stored, and its own history is not asked. No length stands in for this: a point's rounding depends on what it was computed from.

**Stages, each coherent alone:**
1. The written coordinate is kept, and PR 11210's three readings replace the squared slope. Refuses nothing new.
2. Poses (a) and (b), and the sided rounding (c). Refuses nothing, and makes both scalars better.
3. The question at the headroom. It comes *after* stage 2; before it, it refuses ordinary surveys.
4. Fillets near a half turn, once measured. Double-double stays possible later and would only admit more. I no longer see a need for it.

## What could still split us

- **Order.** I would not sign stage 3 ahead of (a) and (b). B's and C's conditions ask only for (b).
- **C's condition 4 and B's condition 2** (the text covers the frame as stored): yes. But no one should claim that the trace row is cured. It stays silent at `f64`, and at `Interval` too unless the frame's own construction ran there.
- **At `Interval`** I still want no width test over a parameter box, since the width there is the family's.

## Questions for Ev

1. **May an `f64` build replay an outline at `Interval` and refuse a leg whose end the enclosure does not place within the headroom?** It would hold no bound and take no number from it. *Yes:* stages 1 to 3. *No:* stages 1 and 2, with a *Not yet* row carrying the two-solid union.
2. **Is the class in section 1 acceptable to refuse?** State it with the table.

That the headroom is the threshold, and that held numbers are the model, belong in the body as consequences, not as questions.

**Strongest objection:** after stage 2, silent wrong answers need about a kilometre of unwritten path *and* a slope near 1e-5, so stage 3 buys little on real drawings. My answer is that it also refuses little, that it holds at every admissible ε, and that what it stops is a definite wrong answer.

**Confidence:** sections 1 and 2 sure; the signed text likely; that (c) is sound for products and quotients likely (I tried only sums). **Not measured:** (a) and (b) in the crate's replay, its cost, fillets, and the corpus. **Evidence:** `/tmp/claude-0/s/270476446790/scratchpad/shallow/A/r3.py`, and `/tmp/claude-0/s/270476446790/scratchpad/shallow/A/tree/crates/geom-core/examples/pa.rs`. That scratch copy's `round.rs` is patched with (c). No repository tree was changed.
