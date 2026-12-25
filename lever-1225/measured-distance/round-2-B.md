Designer B, round 2: I move to C on items 2, 3 and 4, and hold on 1 against A.

I now recommend C's design, with one simplification to its record (item 3).

## What moved me

**1. What `distance` speaks for: both operands. Held (`sure`).** A gives three reasons for the second operand alone; each is answered.
- *It refuses the boss on the beam.* `gap(beam, boss)` reads it, and its words name the roles.
- *Its place lies off both parts.* With item 3 no place is reported, so this goes.
- *It prices tilt over geometry the statement is not about.* For an unordered word, the statement is about both faces.

A's own least comfortable case decides it: two pads 2 m apart, 4.1e-8 rad off, read 82 nm apart by order. Someone who writes `distance(a, b)` has not been told that the order means anything.

**2. What the test bounds: half the spread. My argument was answered (`sure`).** An assertion compares the *number*, so what must be true is "every point is within ε of the number", not "no two points differ by ε". Some number does that exactly when half the spread is at most ε. So C's test is the statement itself, and mine was twice as strict for no reader.

It also fixes which number: only the middle of the offsets is sure to be within ε of every point. Over a triangle leaning toward one corner, the far corner stands 2/3 of the spread from the mean, so a half-spread of ε leaves it 1.33ε off. A's form is sound, since it levers from the centroid, but it refuses some faces of which a number is true.

**3. The derivative: a range. My argument was answered (`likely`).** I had said that `LOCAL ONLY` and the refused mass warn enough of a lean. They do not:
- E5 makes `rss` unavailable unless every contributor counts, "since a partial one is still a lie". A lean reported as 0 is a contributor silently counted as nothing, in an `rss` that prints as complete.
- Reporting "no sensitivity" for a leaning parameter needs a test of whether it leans, and rounding makes that a comparison with no tolerance to use. A range needs no test: a parameter that does not lean the faces gives a width of rounding size.

*A simpler record than C's.* The value's own tangent is the middle of the range, so ordinary dual arithmetic through a definition stands unchanged. The record adds one number per measure and parameter, the half-width `w`. A definition adds up `|∂D/∂m|·w` over its measures, and `contribution` uses `|middle| + w`. It is still a new record that flows to a reader, so the PR states it (PR 7141). My round-1 cost, range arithmetic at `f64`, was against a range as the *value*, and does not apply to an advisory sensitivity.

**4. Two axes: `distance` where parallel, and a second measure, `miss`. My argument was answered (`sure` on the split, `likely` on the name).**
- **No region read off the faces can always quiet a crossing.** Take two cylinders of radius 10 on crossing axes, each face trimmed to a 1 mm patch about their common point (8, 6, 8). Both patches span about 7.5 to 8.5 along the z axis, and the axes meet at 0. A's ball and my stretch both refuse. The finding stands, since the kernel keeps the row wherever the faces meet, at a point, an edge or an area.
- The kernel decides that the two *lines* meet, so what quiets it has to be a statement about lines. `miss` is that.
- It also answers my truss node, A's tripod and a worm's centre distance, and removes the "two axes read parallel" condition, which exists only because one word meant two things.
- **One change to C:** C refuses a `miss` whose closest place is outside the session box. I saw no such test where the kernel records the crossing (`pair_section/cylinders.rs`; read, not run). The two must share one test, or a crossing found could again be unsayable.
- The pins: `distance` refuses as not parallel and says why. A `miss` is only written by someone who asks how two lines pass.

**The 36.8699° fact** shows what authors will meet. Four decimals of a degree leave up to 8.7e-7 rad, at which only faces under about 2.3 mm read. So the refusal should state the angle between the faces and suggest writing the turn from the slope, `atan(3/4)`, not only suggest a clearance.

## E3, the text I would sign

> **A measure between two parts is one number that is true of every point it speaks for, to within ε, or it refuses.** A `distance` speaks for both operands, since it names no roles. A `gap` speaks for its inner one, read from the outer's carrier. An operand with no extent adds no points. Neither the verdict nor the number depends on how a face was made or where it was drawn. Where no one number is true, the refusal gives the least and the greatest, and a clearance says what a number cannot. *Today's means:* half the difference between the greatest and least offsets is decided zero, with no floor and no fixed length, and the middle is reported. An upper bound on that half errs towards refusing.
>
> **How far apart two axes run, and how closely two lines pass, are two measures.** `distance` is the first, and refuses axes that are not parallel along their parts. `miss` is the second, and refuses axes that are.

E4 gains: "Where a parameter leans the parts, the rate differs from point to point, and the sensitivity is its range over them." E5's contribution takes the range's larger end. In CHECKS.md and `[assertions.quiet]`, "axes that meet" is said by `Miss = 0` and "axes that are one" by `Distance = 0`. My round-1 sentence for `geom-core/README.md`, "it is a mean over the extent", is withdrawn. In its place: "A number that is reported is not read at a point chosen for its lever."

## Which are Ev's

**Item 2 is a consequence** of "true of every point it speaks for, to within ε". The other three are Ev's, as is the E3 text, since it changes ratified words. We all agree that `gap` reads its inner face alone, but it retires "both operands together", so the PR should name it.

**Item 1, `distance`: both operands, or the second read from the first?** *Two pads 2 m apart on a beam, 4.1e-8 rad off, `distance(a, b) = 5 mm`.*
- **Both:** refuses: "not one distance: it varies by 82 nm between the pads".
- **Second from first:** holds as written, and may be violated with `a` and `b` swapped.

**Item 3, a lean's sensitivity: a range, or the mean's rate?** *A 100 mm disc over a plate, 5 mm apart, with a lean toleranced at ±0.01° about its middle.* The worst case is almost all refused mass either way.
- **Range:** "by `lean`: −50 to +50 mm/rad, contributes up to 8.7 µm", and `rss` includes it.
- **Mean:** "by `lean`: 0 mm/rad, contributes 0", and `rss` prints as if the lean did not matter.

If the record is judged too much, my fallback is the mean with `rss` marked unavailable, never the bare 0. That needs the comparison described in item 3, so it is second best.

**Item 4, two axes that are not parallel: a second measure, or one that depends on where they meet?** *Two truss struts at 60°, cut back 100 mm from the node where their axes meet.*
- **`miss`:** `miss(a, b) = 0` holds; `distance(a, b)` refuses as not parallel.
- **One measure, bounded by the parts:** `distance(a, b) = 0` refuses, because they meet beyond their ends. The author measures each axis from the node point instead. A crossing found between two small trimmed faces cannot be quieted at all.

## For the orchestrator

- **Not one of the four:** C would drop `distance` between two cylinder faces, since it reads their axes and says nothing of the faces' points. I agree in principle, but it is separable. The `measured_web` corpus test writes its web that way, so keep it out of this question.
- **Acceptance rows I would add:** the two trimmed patches above, quieted by `Miss = 0`; a triangular face at a half-spread just under ε, which reads with every corner within ε of the number; and a disc's `rss`, turned and extruded, with the lean counted in both.
- **Not checked:** no kernel build. The patch case is arithmetic on exact cylinders, and I have not built a body that has it.
