# Round 12 — sign the words (PR 7835)

Round 11 ended with all three of you on one final state: `Real::chosen_point` comes out,
and the anchor's one number is read and used inside the one function that slides a
surface's stored origin, with no type carrying it out. Your three round-11 replies are
below, whole, under your labels.

Two things in C's reply are new to A and B, and the sentence Ev would ratify changed by
one word. **Each of you, in a few lines: sign or correct.** Check each factual sentence
against the tree before you sign it.

1. **The sentence**, for the place row of the geom-core README's re-entry clause (DL5.2):
   "A place may be read off a value only inside an operation whose result is the same set
   at every place it could have been, and it does not leave that operation."
   ("The same set" replaces "the same": the slid surface is the same cylinder or plane, but
   its stored origin is a different point for each choice.) Read it against the row and the
   paragraph under the table as they stand on main ("A place is never a `T`"; "A place is
   an `f64` chosen from values"): does it sit there without contradicting either, and is
   there any word in it you would change?

2. **What it does not hold.** C: neither a place type nor the fused slide closes the door by
   type: "Slide three suitably placed planes at one value and you have rebuilt the chosen
   point as a value", by reading the slid origins' coordinates. Is that right in the tree
   (`anchored_at`'s plane arm), and is it what Ev should be told the sentence leaves
   possible? If you know a way the final state could refuse it (and it is not a contrivance
   worse than the hole), say it in one line; otherwise say Ev is told plainly.

3. **The stated alternative.** C puts "nothing in its place" to Ev as a coherent second
   state (the line of PR 7155 holds with no exception; three bodies build and do not
   certify at ε 1e-12, where with the point they read 1.19e-12 and pass and without it
   1.31e-12 and refuse; the box read may come back through the read door, not yet run).
   Is that a fair statement of what Ev gives up and gets, as you would put it?

Reply in ONE message, ten lines or so. No `For Ev` section is needed unless you would
change what Ev is asked.

---

# Designer A, round 11

## For Ev

**Recommendation (likely): (b), take `chosen_point` out, and put C's form in its place.** The one operation that needs a chosen point is the slide of a stored origin along the axis or plane it may sit anywhere on. That operation picks its own number inside itself, and nothing else can.

I now agree with C. The one sentence you would be deciding, in the re-entry clause's place row:
> "A place may be read off a value only inside an operation whose result is the same at every place it could have been, and it does not leave that operation."

**Terms.**
- *Anchor / slide:* before a curved face is measured, its cylinder's stored axis point is moved to the axis point nearest the face, so no reading multiplies rounding by a far distance. Any axis point gives the same cylinder.
- *Place:* a plain number chosen to evaluate at, never a value.

**What moved me:**
- **The refusals I called right are not.** In the tree, the face point is the mean of its vertices, computed in the scalar (`geom_brep::props::face_anchor`). Without a chosen point, that enclosure's width is what the slid origin carries into the measure. What then refuses is the circle's offset from the axis, a quantity that is the same wherever on the axis the origin sits. At a point the read door does not apply, so interval arithmetic charges the width of a free choice to a quantity that does not depend on it. That is not the build's arithmetic near the band, as I claimed. It is a choice wrapped in an interval.
- **My alternative, an anchor recorded by the verb, is worse.** It stores what should be derived. Every later Boolean or split that trims the face away from where the verb recorded it would leave the anchor stale, so it would be kept in step by hand.

**What each final state leaves possible:**
- **C (recommended):** one number is read off a value, inside one named function, used once, by an operation that is the same set whatever number it gets. No method on every scalar, no type that leaves the function. It crosses your PR 7155 line once and where you can see it. What it comes back as is the slid surface, which is the same cylinder.
- **B (a place type with one consumer):** the same result. It also adds a type, and a hook on every scalar that makes it. A new consumer can be written beside the type, so the line is held by a list of consumers rather than by the function's walls. Narrower than today, wider than C.
- **Nothing in its place:** the rule holds with no exception, and three bodies refuse at ε 1e-12. The refusals come from the choice, not the geometry. The box read at depth ±0.02 may come back through the door; that is not measured.
- **Ratify (a):** a value-to-value escape on every scalar, held by a list of callers.

**Confidence.**
- (b) with C's form: likely.
- The refusals come from the face point's width, not the build's arithmetic: likely. I read the code; I did not trace the vertex widths in the three rows.

## For the orchestrator

- **On point 1:** my objection ("evaluating an identity-like map at the place rebuilds the constant") applies to B's place type only through a *new* consumer, which would be written beside the type. It does not apply to C: no type leaves the slide, and the slide's one output is the slid surface, invariant by its theorem. B's and C's forms are two final states. B's leaves a second consumer possible without touching the slide.
- **On point 2, from the tree:**
  - `face_anchored` → `loops_anchor` → `face_anchor` computes `lever + Σ(p − lever)/n` in `T`. So the face point's width is its vertices' enclosures plus the mean's rounding. That is large at far-off coordinates, which is consistent with M25's 2.7e-9.
  - `anchored_at` then takes `(at − datum)·dir`, and the circle-offset reading does not cancel `d × d` in interval arithmetic.
  - I did not trace whether those rows' vertices are iterated (admitted points are exact at `Interval`, per `solved`'s doc) or computed, so B's "found by iteration" is unverified. Either way, the width is the face point's.
- **The door C needs:** `face_anchored` is `U: Decide`, so the slide's bracket read needs the at-rest-policy door (PR 7835's round-4 shape), with the slide as its one product. One `Bounds` ledger entry. At `Sym`, the station is an atom, and the identity cancels by `d × d = 0`; pin one row for it.
- **What the deciding runs decide:** "arm X with the door on" decides only whether (ii)'s box cost is real. It no longer decides between (ii) and C, because the point rows do.

---

# Designer B, round 11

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

---

# Designer C, round 11

## For Ev

**Decision: (b), `chosen_point` comes out; all three agree. What stands in its place is your call between two honest states, and I recommend the first: the choice is made and used inside the one operation that slides a surface's origin, and no type carrying it exists.** I concede one thing to the reply that puts nothing in its place: I said a type could hold the condition, and that was too strong.

**Terms.** A cylinder's *stored axis point* is whichever point of its axis the kernel keeps; the *anchor* slides it along the axis to the spot nearest the face being measured, so readings are not multiplied by the distance to a far-off point. The slide leaves the cylinder the same set. *At a point* means a study leaf of no width; the *replay* there re-runs the nominal build in intervals to certify it. A *place* is a plain number the code chose to evaluate at.

**1. Does a place hold the condition? Not fully, in either form, and the objection is right.** The condition is "the result is the same whichever point was chosen". The slid surface is the same *set*, but its stored origin is a different point for each choice, and nothing stops later code from reading that origin's coordinates. Slide three suitably placed planes at one value and you have rebuilt the chosen point as a value. So neither the place type nor my fused form closes the door by type. What they change is what misuse takes: with `chosen_point` it is one innocent-looking call on any value; with the slide it is a contrivance (building a surface in order to read back its origin), written against the one function's stated purpose.
- The two forms are one state in two shapes. The place type needs a way for every scalar to produce a place, and lets a second consumer be written anywhere a place can be passed. The fused form has nothing to pass: a second use means editing the one function. I recommend the fused form because it leaves less possible; if a second real consumer appears, it is split then.

**2. Are the three refusals at a point right? I hold they are not, with one fact I could not settle.**
- What the tree shows: the anchor is the mean of the face's vertices, computed at the certifying scalar, and whatever width that mean carries becomes the width of the slid origin. The anchor's own test pins exactly this (a wide anchor gives an origin up to 2.7e-9 wide; the chosen point gives one under 1e-11). I could not settle quickly where the width comes from in the three bodies: vertices that are themselves enclosures, or rounding in computing them at a far-off frame. Both accounts meet at the same place: the anchor has width at a point, and that width is what refuses.
- To "at a point the replay certifies the build's own arithmetic": the nominal build anchors at one number. A replay that anchors at an interval of numbers is not enclosing that computation more faithfully; it is making a different, wider choice than the build made. And the quantity refused is provably the same at every point of the width that refused it. Your rule is that nothing is decided on what does not matter to the answer; this refusal is decided on where along its own axis a cylinder's bookkeeping point sits.
- To "record an axis point near the face in the recipe": it does not replace the slide. One cylinder carries many faces, and later operations cut and move them; a point recorded when the cylinder was made is near one of them at best. It would also store something in the document to serve a reading, which is the kind of recorded value this kernel keeps removing.

**3. The line you held on PR 7155 (no number read off a value), plainly.**
- *Nothing in its place:* the line holds everywhere. You give up three bodies at the tightest tolerance (they still build; they do not certify), and possibly a depth-varying curved volume over a narrow box, which the read door you approved may give back (not yet run). Nothing can be misused because nothing exists.
- *The fused slide (or the place):* one number is read off a value, once, in one function, and never returned as a value. Every body certifies as on main. It leaves possible the contrivance in point 1, and it leaves a precedent: the next reader with a free choice will ask for the same.
- I recommend the second because the refusals are not about the geometry, and because the precedent is the right one: a free choice that provably does not matter should be takeable, in the operation that proves it. But the first is a coherent kernel, and if you weigh the precedent more heavily than three bodies, it is the one to take.

**The sentence you would be deciding (second state):** in the re-entry clause's place row, "A place may be read off a value only inside an operation whose result is the same set at every place it could have been, and it does not leave that operation." ("The same set" is the correction from point 1: the claim is about the surface, not its stored point.) Under the first state no sentence is added.

**Confidence.** (b): sure. Fused over a place type: likely. The refusals are not right: likely. That no type fully holds the condition: sure.

## For the orchestrator

- **Read on main (9e1080cb6e):** `geom_brep::props::loops_anchor` → `face_anchor` over `LoopEdge::traversal_start` (the mean of the loop vertices about a lever, at `T`); `extent.rs`'s test `a_face_anchor_is_read_at_a_point_and_keeps_the_carrier` (a `wide(...)` anchor; asserts `width(after.origin()) < 1e-11`). The laundering in point 1 is by argument from `anchored_at`'s `Forgets::Plane` arm (`at − n·((at − datum)·n)/|n|²`), not run.
- **Not settled:** the source of the mean vertex's width in the two `sweep` rows and the `editor-core` row. One print of `anchor.at()`'s width and of each vertex's width at the refusing face would settle which account is right; it changes the argument's wording, not my answer.
- **Does the door run decide more than the box rows?** No. At a point no value moves, so nothing is read through the expression; the three rows are untouched by it.
- **Under the fused form** the number is obtained as PR 7835's round 4 settled (a door the scalar supplies through the at-rest policy, the bracket read spelled on one constructor, one `Bounds` ledger entry). The ledger entry should state the set-invariance theorem and say that the slid origin's coordinates are not a stand-in for the anchor.
- **If the others hold "nothing in its place":** it goes to Ev as the two states of point 3; I do not think a further round moves it, since the difference is how much the precedent weighs against three bodies.

---

