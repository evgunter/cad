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
