# What a moved direction holds: round 3, designer A

**Recommendation: hold the agreed state, and take the shape Ev describes for the type.** A direction is an object whose one way out is a read that returns the unit vector. That part of Ev's answer is right, and it holds under both states. They differ in one thing only: *when the division happens*. Agreed: once, when the direction is made or moved. Ev's: at every read, with the vector stored as it was given. I would divide when it is made. *(Likely. Nothing in my reasons depends on what the change costs to make.)*

"Eager" below is the agreed state and "lazy" is Ev's; `u = 2⁻⁵³`. The new probe is `probe/src/bin/unnormalized.rs`, output in `unnormalized-output.txt`.

## 1. The state, one kind of direction at a time

**A correction first.** PR 9965 speaks of a line's direction, a plane's normal and a cylinder's axis as if each were stored alone. In a body only a line's is (`geom::Line`). Planes, cylinders, cones, circles and the rest hold a `Frame`, so their normals and axes are frame columns under PR 9007's rule. *(Sure of the types I read; I did not list every field of every type.)*

| Direction | Under lazy |
|---|---|
| A line's | It works: `o + t·v/|v|`, `t` still arc length. This is lazy's best case. |
| A plane's normal, a cylinder's or cone's axis | It is a frame's axis, so the next row. |
| A frame's three axes | They differ. What makes them a frame is being square to each other, which three separate vectors do not say. Their meaning is the nearest rotation, and a reader takes a column as unit with no division. |
| One derived in passing (a cross product, `cos·a + sin·u`) | The formula returns a plain vector, and the direction made from it divides when read. |

So lazy cannot be the only rule. A frame's axis is a unit vector nobody divides at the read, and code that takes an axis must accept it. There are two ways to land lazy:

- **For lines only.** The unit type stays for everything else, with the agreed rule, and a line gets a second rule.
- **For everything.** There is one type, and an axis taken from a frame is divided again wherever it is read. This is the simplest to state, and question 2 shows what it does to boxes.

## 2. What each scalar gains and loses

- **`f64` gains exactness that no decision reads.** `(3, 4, 0)` stays exact. Of 20,000 pairs of whole-number vectors that are exactly square, the dot product is exactly 0 for all but the one draw that was skipped; held unit, for 7,876. But the kernel decides distances in metres against ε, so it needs the length anyway, and a miss of `1u` is far below any ε. An unmoved chord's far end lands 0.32u of its length from its vertex, against 0.40u held unit.
- **`Interval` loses.** A box around a computed vector cannot tell that its length was 1, so dividing it widens it.
  - A moved line's direction is 1.9 times as wide when the inputs are points, and 1.15 times when they are 1e-6 wide.
  - If each direction derived from another is divided at its read, the widening compounds: 2.3 times after one step, 6.7 after three, 35 after six. Eager keeps the box of a construction that is unit by its arguments.
  - Lazy's exact perpendicular buys no verdict here either: the box for the unit-held pair held zero in every case drawn.
- **`Dual`:** no difference in meaning. Both drop the part of a derivative that lies along the vector, eager when the direction is made and lazy at the read.
- **`Sym`:** each read adds `√(v·v)`. After a turn it must show that the turned vector's length equals the old one before terms cancel. Eager keeps the image and never asks. *(Unsure: reasoned, not run.)*
- **Questions that need no length** (parallel, perpendicular, which side) could be asked of the stored numbers exactly. I found none that wants this: each is put to a band through a length or a lever.
- **STEP** is lazy's one real gain for a user. A file's ratios would be written back as they came. Under eager, normalizing an already normalized vector changes its last bit about 6% of the time, so a re-import can differ in the last bit.

## 3. What it costs

- **At `f64`,** about 7 ns a read, measured alone. A point on a new line goes from 13 to 20 ns, and so does a point's signed distance to a new plane. One line read at many `t` goes from 1.9 to 14 ns, unless the caller reads the unit vector once before the loop. I counted about 290 places (some in tests) that read a line's direction or point, most in `topo` and `geom-brep`. I did not profile the kernel, so I do not claim a slowdown anyone would notice.
- **Holding the unit vector beside the vector** is one fact plus a copy derived from it. It is sound if the type is sealed, but every reader then uses the copy. What is left is the eager state plus three numbers nobody reads.
- **Stored bits are compared** in `Curve3::same_content_by`, for a certificate's support among others. Under both states it asks "is this the same statement?", and a mismatch only costs deriving again. Lazy makes more mismatches: `(3, 4, 0)` and `(6, 8, 0)` are one direction and differ in every stored number, while held unit they are identical.
- **Overflow** is already handled: `Vec3::normalize` scales by a power of two and is right for every finite nonzero vector. A sealed lazy type would refuse zero and non-finite vectors when it is made.

## 4. What it does to PR 9965's two decisions

- **Decision 1.** For lines-only, "makes its result unit again" goes for lines and stays for every other direction. For everything, the sentence and its exception both go. That is lazy's strongest point.
- **Decision 2 holds under both:** no code can say "these three numbers are already unit". Under lazy a door takes any three finite numbers not all zero, and the type decides that exactly at `f64`; at `Interval` it refuses a box that holds zero. Whether a nonzero vector *names* a direction is a different question: a cross product of nearly parallel vectors may be all rounding. The caller still decides that at the band, under both.
- **The table does not move.** Dividing only at the read, the line's worst miss is 511 units after 100 repeats, against 509 eager. With the motion stepped it is 70 against 69. The unit still waits for the motion step.

## 5. The recommendation, and the sentence for Ev

> A direction is made once and read many times, and every reader wants the unit vector. So the kernel should divide when it makes one. Keeping the original vector means dividing at every read, storing a length no reader may use, and widening an `Interval` box each time one direction is built from another. In exchange it keeps exact digits, and no decision in the kernel turns on them.

Ev could disagree with the last sentence: if a direction someone writes as `(3, 4, 0)`, or a STEP file's ratios, should be kept as written, that is a reason to store the vector. I would then keep it where it was written (the document, the import record), not in every line.

**What would change my answer:** a decision that turns on an exact direction, or a rule for `Interval` reads that does not widen. With the numbers private and one read out, switching a line to lazy later changes only that type.

The README section (127 words):

> **A stored direction.** A direction is a unit vector, and reading it is the only way to its numbers. It is made unit when it is made, so no read divides, and nothing measures how far the stored numbers stand from unit length: a reader takes them as the unit vector along them, which `Interval` encloses. An operation whose rounding can shift their length makes its result unit again (today, over its length); one that rounds nothing stores what it computed, and an enclosure scalar keeps the box it computed. A direction is made by normalizing a vector, or by a construction whose arguments make it unit; no door takes a caller's word. A line's point at `t` is its origin plus `t` times that unit vector.

**Not run:** any kernel test, any body, any profile of the kernel, anything at `Dual` or `Sym`.
