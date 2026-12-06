## For Ev

**Recommendation (likely): (b), take `chosen_point` out. I now agree with the third reply's form ("slide-internal" below), which is narrower than mine.** The ratified sentence you would decide, in the place row of the geom-core README's re-entry clause:

> "A place may be read off a value only inside an operation whose result is the same at every place it could have been, and it does not leave that operation."

**Terms.**
- *Anchor:* before a curved face is measured, its cylinder's stored axis point (any point of the axis would do) is slid along the axis to the spot nearest the face. That way no reading multiplies rounding by the distance to a far point.
- *Slide:* the one function doing this.
- *Place:* a plain number the code chose; your rule is that it never becomes a value.

**What changes.**
- `chosen_point` goes from every scalar.
- The slide reads one number off the face's point (the middle of its interval), uses it to move the origin, and returns the moved surface. The number exists nowhere else: no type carries it out, and no other code can ask for it. The moved surface is the same cylinder whichever number was read.
- Every number main computes today is unchanged. The three rows at tolerance 1e-12 still pass, and the depth-varying volume over a box still reads.

**Why not my earlier form** (a place type with no accessor, taken by the slide). A type outlives its first use. Any later author can write a second function that takes a place, including one that simply turns it back into a point, and that rebuilds exactly what you objected to. The slide-internal form has no type to misuse.

**Why not take it out with nothing in its place** (the other reply). Those three bodies would refuse at 1e-12 although the refused quantity, a circle's offset from the axis, is provably the same at every point of the width that refused it. That refusal is an artifact of where the measure chose to stand, not a fact about the geometry or the build's arithmetic. A recorded anchor (the verb stores an axis point near its face) does not replace the slide: a face cut from a long cylinder by a Boolean lies far from any point the verb recorded.

**What each leaves possible.**
- *Slide-internal:* one number read off a value, in one function, used only by an operation proved indifferent to it.
- *A type:* a second consumer one signature away.
- *Nothing:* refusals of invariant quantities at the tightest tolerance.

**Confidence.**
- (b): likely.
- Slide-internal over a type: likely.
- That the 1e-12 refusals are wrong: likely.

## For the orchestrator

1. **A's objection** ("an identity-like map at the place rebuilds the constant") stands against my place type. Any future evaluator taking a place could be the identity. It does not stand against C's form. The slide's output is a point of the moving axis, the foot of a constant point; at `Sym` that is a moving expression, not a literal posing as the value. So nothing a reader gets back claims a moving quantity is constant. B's form and C's form are two final states, and I take C's. C needs the at-rest door (PR 7835's round-4 shape, bounded on the bracket read in one constructor) because `face_anchored` is `U: Decide`. That is unchanged and fine.
2. **Which width refuses: correcting my round 10.** PR 7659's body says the width is PR 7349's polar unit enclosure of a lifted line direction, levered by the face's mean start read about 400 m along its seam lines. That is rounding levered by a far reading, not an iterated vertex's nanometre enclosure as I wrote. A's account is the right one. The refusal is still not the build's arithmetic: with the anchor exact the same rows read 1.19e-12 and pass, so the extra width is the instrument's. Hence wrong, as above. A's recorded anchor costs a change to every cylinder-minting verb, ties stored data to the measure's convenience, and misses faces split far from the recorded point. The slide covers all three.
3. **The PR 7155 line.** Under C, one number is read once in one function and comes back only as an invariant result. Under A, none is read, at the price in 2. Under B, one is read and can travel.

Unchecked: that the at-rest door can reach `geom_brep::surface_anchored_at` from `topo` without widening its bound; the depth-varying box volume under arm X with the door (not run, and it decides only the box rows).
