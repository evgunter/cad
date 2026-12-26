# Designer A, round 7

**1. Yes, it is better than `whole axis` (likely).**
- An axis then means one thing in every form. `whole` was a mark that flipped a default, and the default (an axis ending where its part ends) was the odd part.
- The stretch becomes something the author writes, and may take from another object: `project(bore, onto axis of pin)` is the length over which the pin is engaged, which `whole` could not say.
- With axes endless, `whole` has no other reader, so it goes.
- Projection also works where Ev's first idea fails: a bore's axis meets no material, so "axis ∩ solid" is empty for the commonest case.
- **Best argument against:** the most ordinary statement, "two bores 50 mm apart", becomes the longest line, and the short line an author tries first does not read. It is answered only if the tool and the finding mint the projected form in one press.

**2. `offset(axis of b, from axis of a)` is not admitted, rather than refused at run time (likely).**
- Bare `offset` and `max offset` ask that `b` be bounded. Over an endless `b` the numbers are one only for exactly parallel lines, which no reading at `f64` shows, and a lever of infinite length is no lever.
- So the form is rejected where it is written, with the projected form offered. `min offset` admits an endless `b`, since two lines always have a closest approach.
- I would not read it "where proven parallel" now (a guess). Equality to the bit is rounding luck, and the symbolic tier could be added later without changing the meaning.
- **"Two axes are one" rows** mint and accept `offset(project(face b, onto axis of b), from axis of a) = 0`, over the row's own face. That matches what the kernel decided, which was levered over the parts.

**3. `project` onto a line is closed and nearly harmless (likely).**
- **Image:** a connected `x` gives one segment. A part in several pieces gives a union of segments. Both are fine, since every form reads a set of numbers.
- **Ends:** the extreme points of `x` along the axis.
  - For bare `offset` only their position matters; their rates enter times the tilt, which is under ε over the stretch. It is read at the stretch's middle.
  - For `min offset` under a lean the end is the answer. It has a rate where the extreme point is unique, and none at a tie.
  - Exact ends need the face's true support. The cover gives a bound, which suffices for bare `offset`. For `min offset` over a spline-trimmed face it is not yet built.
- **Why lines:** an axis is the one carrier that no cell lies on. A plane has its face and a centre is a point. Projection supplies an extent to the carrier that has none. The formula extends to a plane (a shadow) but nothing reads that. It stops before cylinders and spheres, where the nearest point is not unique.

**4. What else changes (likely).**
- E3's operand sentence: an axis is endless, `whole` goes, and bare and `max` forms need a bounded `b`.
- The quieting table: axes that are one, as in point 2.
- Axes that meet: I would mint `min offset(axis of s, from axis of t) = 0`, not `min distance`. The two are the same number, so only one should exist. Keeping it in the offset family keeps the rule "a value where the far side is carried on; `min distance` between parts is a verdict" without an exception for lines.
- Round 6's seven lines change only for the bores and the struts.

Nothing was built or run. No files were written.
