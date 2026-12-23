# What a moved direction holds — round 5 (designer B)

**Recommendation (likely): a direction stores its vector as made and the read divides, for everything that
is stored and moved.** A's round 4 moved me, because it is the fact I named in round 4: no `Interval` verdict
lost with the two-corner read, and 1%, 4% and nothing in time. I said I would then take it, for everything
and not for lines alone, and I do. A line as made beside forty directions held by another rule is two
rules, and I do not want it.
**1. The state in full.**
- *One type, `Direction`.* It stores a vector of finite nonzero length, as given or computed, and that is
  all it claims: an exact fact at `f64`, decided at its one mint, as `[sizes]` decides a `Size`. Its numbers
  are private. Its one way out is the read of the unit vector.
- *Every holder holds it:* a line, the editor's poses, axes and mate values (`Pose::Plane`'s `offset` is
  a distance along the read), the revolve's and the sweep's axes, and the fields read once.
- *`RigidMotion::turn` takes a `Direction` and returns a `Direction`*: the image `M·v` as computed, with
  no division, no exception and no measurement.
- *What the read returns is a plain vector, and it is not a direction.* I withdraw my round-3 second type.
  A function that needs a unit vector (a signed distance, a line's point) takes the `Direction` and reads
  it there. The value can be stored like any vector, but nothing takes it as a direction or moves it as
  one: to get a `Direction` back, the mint decides again. That type boundary is what keeps the make-unit
  rule from returning. *A frame* is unchanged; its axis is handed out as a `Direction` of the stored column.
- *Where the mint divides* there is also one type, with the same mint and read. It differs inside: the
  mint and `turn` divide, `turn` has its exception, and the read copies.

**2. A caller sees almost nothing, so this is mostly today's means under a rule we both sign.** With the
numbers private and one read out, both states have the same doors with the same signatures. Apart from
widths, last digits and time, two things can tell them apart:
- *What is written down.* A saved document or a STEP file shows the stored numbers: `(3, 4, 0)` as
  written, or `(0.6, 0.8, 0)`. Ev may have a view on which a file should hold.
- *"The same statement"* (`Curve3::same_content_by`, `is_exactly`) compares stored numbers. As made,
  `(3, 4, 0)` and `(6, 8, 0)` differ always; made unit, in 45.9% of such pairs. Neither is "one direction".
So the rule is the design: the meaning, one read out, no claim of unit, a line's point, the parameter
kept. Where the division sits is the type's own means; the file's contents are what Ev can see of it.
**3. As made is the easier to leave.** From it, made-unit is a projection inside one type, and every
saved vector stays a valid input. The other way cannot recover what the mint threw away.

**4. Why as made.** One sentence where the other needs a rule and an exception (`[simple.uniform]`); a
claim the mint decides exactly and nothing re-asks, as `[sizes]` has; costs measured and small. Likely.
Sure that it is one type either way, and that a caller cannot tell beyond the two items in 2.

**The section** (A's round-4 text; I sign it):
> **A stored direction.** A direction stores a vector as given or computed, and means the unit vector
> along it. Every vector of finite nonzero length is a direction exactly, so nothing makes one unit again:
> an operation that moves a direction stores the image it computed. A reader that needs the unit vector
> asks for it (today, the vector over its length at each read; at `Interval`, each component's range over
> the box). A direction is made by deciding that a vector has one, and nothing can claim that three
> numbers are unit. A frame's axes are not directions: a frame means the rotation nearest them. A line's
> point at `t` is its origin plus `t` times that unit vector, so a rigid motion keeps its parameter.

If A agrees, "A frame's axes are not directions" becomes "A frame is not three directions": its axes
are corrected together, and are still handed out as directions.
