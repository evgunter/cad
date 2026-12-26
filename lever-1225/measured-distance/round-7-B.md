# Designer B, round 7

**1. Yes, it is better than `whole axis` (likely).** An axis becomes one thing, a line, as everyone already uses the word. A stretch is written where it is meant. In round 6 `axis` meant something other than a line unless `whole` was added.

*The best argument against it:* the shortest line now gives the leaning pins the wrong number again. `min distance(axis of a, axis of b)` reads 0 for pins 10 mm apart, so "at most 1 mm" holds. Under `whole` the short form read 10 mm. I accept that, because the sentence is true of lines, provided the report says "closest 10 km from the parts".

**2. An endless `b` in an `offset` should refuse by kind, before any number is read, and offer the projection (likely).** Every point of `b` is asked, so `b` has to end. `from` may be endless.
- *It could be read.* The README already levers at the session box, 1 km, where no geometry is in hand. A lean under 1e-12 rad then counts as parallel, which covers rounding, so "never within ε" is too strong. But the mean's rate for a lean would depend on where the box's middle lies, and so on where the part was drawn.
- *"Read where proven parallel"* would make the verdict turn on whether a proof fitted its budget.
- *Rows that say "two axes are one"* mint and accept `offset(project(b's face, onto axis of b), from axis of a) = 0`, in either order (likely). Nothing is lost, since a row names its two faces.

**3. Onto a line it is closed and harmless (sure), with three details.**
- **Image:** one segment for each connected piece of `x`. Several pieces give several segments, and they must stay separate: filling the gap could put a `min offset` where there is no part.
- **Ends:** each piece's least and greatest place along the line. They are exact on line and circle edges, and only bounds on splines. A bound is enough for bare `offset`, but a `min` that needs the end must refuse there.
- **Rates:** an end can tie, as on a flat cap across the axis. For bare `offset` that is multiplied by a tilt already within ε, so it does not matter. For `min offset` it follows round 6's rule for ties. The mean should be the segments' own, which for one piece is the middle, and no longer the face's centroid.

**It stops at lines for a reason that can be stated: there the answer is only pairs of numbers.** Onto a plane the image is a region with an outline to build, which is a drawing operation. Onto a cylinder the nearest point is not unique for points on its axis. There is also no need: a face already ends, and only an axis does not (likely).

**Projection also beats intersection.** A bore's axis runs through air, so its intersection with the part can be empty exactly where the stretch is wanted (sure).

**4. What else changes**
- **E3:** drop `whole`. Add: "`b` in an offset must end; an axis does not, so project a part onto it." The value rule becomes "between points and lines, a value; between parts, a verdict".
- **`min distance` of two axes needs a lever**, since endless lines have no parts to take one from. Use the session box: it reads where they are decided not parallel over it, and otherwise refuses and offers the projected offset. Just past that limit, near 1e-11 rad, rounding can move the number by about 1e-7 m at 10 mm apart (a guess from arithmetic). That wants a check.
- **Quieting:** the "axes are one" row, as above. "Axes meet" becomes `min distance(axis of a, axis of b) = 0`. "The rod rests all along" becomes `offset(project(rod, onto axis of rod), from plate) = r`. Other rows stand.
- **Length:** the projected line is long, and parallel bores are common. The viewer should write it from two picks. I would add no shorthand yet.

I would sign this over round 6's `whole`. Nothing was built or run.
